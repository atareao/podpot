//! Los trabajos de acción: `ActionJob` en memoria, con progreso.
//!
//! Accionar ya no es una secuencia que la petición HTTP espera
//! entera: nace un trabajo, se sigue en vivo por el canal y su
//! resultado por elemento queda consultable en una ventana
//! acotada de recientes. Sin base de datos ni archivo de estado:
//! reiniciar podpot pierde los trabajos y pedir uno que ya no
//! está lo dice; la constancia durable es el registro en el
//! journal y la verdad, las unidades.
//!
//! El registro no sabe accionar unidades. Quien crea el trabajo
//! entrega el futuro que lo ejecuta y recibe un
//! [`ControlTrabajo`] para contar progreso —elemento en curso,
//! línea de salida, elemento terminado—. Así Down, Build y
//! Update nacen como trabajos en sus PR sin vía síncrona propia.
//!
//! Serialización por claves de exclusión: la tarjeta accionada,
//! la del servicio o —para un recurso— cada tarjeta que lo usa
//! más el propio recurso. Un trabajo por clave a la vez y un
//! máximo global en curso; el resto espera en cola dicho como
//! en cola, y solo lo encolado se cancela.

use std::collections::{HashSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::broadcast;

/// Cuántos trabajos recientes guarda la ventana.
pub const VENTANA_DE_TRABAJOS: usize = 100;
/// Cuántos trabajos corren a la vez como máximo.
pub const MAXIMO_EN_CURSO: usize = 4;
/// Cuántas líneas de salida retiene un trabajo.
pub const LINEAS_DE_SALIDA: usize = 500;
/// La línea de salida más larga que se retiene; el resto se
/// recorta y el recorte se enseña.
pub const TOPE_DE_LINEA: usize = 8 * 1024;
/// Cuántos cambios caben en el canal antes de perder el más
/// viejo. Perder uno no deja hueco: el canal repone instantánea.
const CAPACIDAD_DE_CAMBIOS: usize = 128;

/// El estado de un trabajo, tal y como viaja al panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoTrabajo {
    /// Esperando a que su clave quede libre o haya hueco global.
    Queued,
    /// Ejecutándose.
    Running,
    /// Terminó con todo bien.
    Completed,
    /// Terminó con algún elemento fallido y alguno bien.
    CompletedWithFailures,
    /// Terminó con todo lo intentado fallido.
    Failed,
    /// Se canceló en cola, sin ejecutar nada.
    Cancelled,
}

impl EstadoTrabajo {
    /// ¿Ya terminó, de cualquier manera?
    pub fn terminado(self) -> bool {
        !matches!(self, Self::Queued | Self::Running)
    }

    /// El desenlace conjunto que el panel enseña: `ok`,
    /// `partial`, `failed` o `cancelled`. En cola o en curso aún
    /// no hay desenlace que resumir.
    pub fn desenlace(self) -> Option<&'static str> {
        match self {
            Self::Queued | Self::Running => None,
            Self::Completed => Some("ok"),
            Self::CompletedWithFailures => Some("partial"),
            Self::Failed => Some("failed"),
            Self::Cancelled => Some("cancelled"),
        }
    }
}

/// Un elemento del trabajo: servicio o recurso, con su progreso
/// y su resultado final.
#[derive(Debug, Clone, Serialize)]
pub struct ElementoTrabajo {
    /// Identidad del elemento: su nombre de archivo.
    pub id: String,
    /// Unidad accionada o que se accionará.
    pub unit: String,
    /// `pending`, `running`, `ok`, `error`, `blocked`,
    /// `skipped` o `cancelled`.
    pub status: String,
    /// Estado en el que quedó, si se accionó.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_state: Option<String>,
    /// Código estable del motivo, si no se accionó o falló.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Motivo en lenguaje llano, si no se accionó o falló.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl ElementoTrabajo {
    /// Un elemento pendiente de ejecutar.
    pub fn pendiente(id: impl Into<String>, unit: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            unit: unit.into(),
            status: "pending".to_owned(),
            active_state: None,
            code: None,
            message: None,
        }
    }
}

/// Una línea de salida del trabajo, tal y como viaja al panel.
#[derive(Debug, Clone, Serialize)]
pub struct LineaTrabajo {
    /// La hora en milisegundos desde la época.
    pub timestamp_ms: i64,
    /// El elemento del que habla, si habla de uno.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    /// El texto, recortado al tope si pasó.
    pub line: String,
    /// Si el texto llegó más largo que el tope y se recortó.
    pub truncated: bool,
}

/// El trabajo entero, tal y como viaja al panel.
#[derive(Debug, Clone, Serialize)]
pub struct Trabajo {
    /// Identificador creciente: `job-<n>`.
    pub id: String,
    /// Tipo de acción: `start`, `stop`, `restart` y los que
    /// nazcan en sus PR.
    pub kind: String,
    /// El `sub` de quien lo lanzó, o `sin-sesion` en loopback.
    pub actor: String,
    /// `card` o `entity`.
    pub target_type: String,
    /// Identidad de la tarjeta o del archivo accionado.
    pub target_id: String,
    /// Tarjetas afectadas: la accionada, la del servicio o las
    /// que usan el recurso.
    pub card_ids: Vec<String>,
    /// En cola, en curso o terminado, y cómo.
    pub state: EstadoTrabajo,
    /// `ok`, `partial`, `failed` o `cancelled` al terminar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// Un elemento por servicio o recurso, en orden de ejecución.
    pub elements: Vec<ElementoTrabajo>,
    /// La salida retenida, acotada.
    pub output: Vec<LineaTrabajo>,
    /// Si la salida pasó el tope y soltó líneas antiguas.
    pub output_truncated: bool,
    /// Cuándo nació, en milisegundos desde la época.
    pub created_at_ms: i64,
    /// Cuándo arrancó, si arrancó.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at_ms: Option<i64>,
    /// Cuándo terminó, si terminó.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at_ms: Option<i64>,
}

impl Trabajo {
    /// ¿Se puede cancelar? Solo en cola: lo empezado termina.
    pub fn cancelable(&self) -> bool {
        self.state == EstadoTrabajo::Queued
    }
}

/// Lo que el canal empuja: el trabajo entero en cada cambio.
pub type CambioTrabajo = Trabajo;

/// El futuro que ejecuta un trabajo, ya encajado.
/// Ejecutor entregado al crear: recibe el control y devuelve el
/// futuro que acciona de verdad.
pub type EjecutorTrabajo = Box<dyn FnOnce(ControlTrabajo) -> FuturoTrabajo + Send>;

pub type FuturoTrabajo = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Lo que quien crea un trabajo declara al nacer.
pub struct NuevoTrabajo {
    /// Tipo de acción.
    pub kind: String,
    /// El `sub` de quien lo lanza, o `sin-sesion`.
    pub actor: String,
    /// `card` o `entity`.
    pub target_type: String,
    /// Identidad del objetivo.
    pub target_id: String,
    /// Tarjetas afectadas.
    pub card_ids: Vec<String>,
    /// Claves de exclusión: nadie con una clave compartida corre
    /// a la vez.
    pub claves: Vec<String>,
    /// Elementos en orden de ejecución, pendientes.
    pub elementos: Vec<ElementoTrabajo>,
}

struct Encolado {
    trabajo: Trabajo,
    claves: Vec<String>,
    ejecutar: Option<Box<dyn FnOnce(ControlTrabajo) -> FuturoTrabajo + Send>>,
}

struct Interior {
    siguiente: u64,
    trabajos: VecDeque<Encolado>,
    en_curso: usize,
    claves_en_curso: HashSet<String>,
}

/// El registro de trabajos: ventana acotada, planificador por
/// claves y canal de cambios para el panel.
pub struct RegistroTrabajos {
    interior: Mutex<Interior>,
    cambios: broadcast::Sender<CambioTrabajo>,
    ventana: usize,
    maximo_en_curso: usize,
}

impl std::fmt::Debug for RegistroTrabajos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegistroTrabajos")
            .field(
                "trabajos",
                &self
                    .interior
                    .lock()
                    .map(|i| i.trabajos.len())
                    .unwrap_or_default(),
            )
            .finish_non_exhaustive()
    }
}

impl RegistroTrabajos {
    /// Un registro con la ventana y el límite de la casa.
    pub fn new() -> Self {
        Self::con_limites(VENTANA_DE_TRABAJOS, MAXIMO_EN_CURSO)
    }

    /// Un registro con límites dados: la puerta de las pruebas
    /// de ventana y de límite global, sin crear cien trabajos.
    pub fn con_limites(ventana: usize, maximo_en_curso: usize) -> Self {
        let (cambios, _) = broadcast::channel(CAPACIDAD_DE_CAMBIOS);
        Self {
            interior: Mutex::new(Interior {
                siguiente: 0,
                trabajos: VecDeque::new(),
                en_curso: 0,
                claves_en_curso: HashSet::new(),
            }),
            cambios,
            ventana,
            maximo_en_curso,
        }
    }

    /// Crea el trabajo y lo encola; si su clave está libre y hay
    /// hueco, arranca en el acto. Devuelve el trabajo tal y como
    /// nació —en cola o ya en curso— para contestar `202`.
    pub fn crear(
        self: &Arc<Self>,
        nuevo: NuevoTrabajo,
        ejecutar: impl FnOnce(ControlTrabajo) -> FuturoTrabajo + Send + 'static,
    ) -> Trabajo {
        let nacido = {
            let mut interior = self.interior.lock().expect("registro de trabajos");
            interior.siguiente += 1;
            let trabajo = Trabajo {
                id: format!("job-{}", interior.siguiente),
                kind: nuevo.kind,
                actor: nuevo.actor,
                target_type: nuevo.target_type,
                target_id: nuevo.target_id,
                card_ids: nuevo.card_ids,
                state: EstadoTrabajo::Queued,
                outcome: None,
                elements: nuevo.elementos,
                output: Vec::new(),
                output_truncated: false,
                created_at_ms: ahora_ms(),
                started_at_ms: None,
                finished_at_ms: None,
            };
            interior.trabajos.push_back(Encolado {
                trabajo: trabajo.clone(),
                claves: nuevo.claves,
                ejecutar: Some(Box::new(ejecutar)),
            });
            self.recortar(&mut interior);
            trabajo
        };
        self.publicar(nacido.clone());
        self.planificar();
        // El estado al contestar puede ya ser en curso si arrancó
        // en el acto: se devuelve el de ahora, no el de nacer.
        self.obtener(&nacido.id).unwrap_or(nacido)
    }

    /// El trabajo por identificador, si sigue en la ventana.
    pub fn obtener(&self, id: &str) -> Option<Trabajo> {
        self.interior
            .lock()
            .expect("registro de trabajos")
            .trabajos
            .iter()
            .find(|encolado| encolado.trabajo.id == id)
            .map(|encolado| encolado.trabajo.clone())
    }

    /// La instantánea: activos y recientes, del más viejo al más
    /// nuevo, tal y como el canal la empuja al conectar.
    pub fn instantanea(&self) -> Vec<Trabajo> {
        self.interior
            .lock()
            .expect("registro de trabajos")
            .trabajos
            .iter()
            .map(|encolado| encolado.trabajo.clone())
            .collect()
    }

    /// Se suscribe a los cambios: el trabajo entero en cada uno.
    pub fn observar(&self) -> broadcast::Receiver<CambioTrabajo> {
        self.cambios.subscribe()
    }

    /// Cancela un trabajo en cola. Devuelve el trabajo cancelado,
    /// `None` si no está en la ventana y el estado si ya no se
    /// puede cancelar porque empezó o terminó.
    pub fn cancelar(&self, id: &str) -> Result<Trabajo, Option<EstadoTrabajo>> {
        let cancelado = {
            let mut interior = self.interior.lock().expect("registro de trabajos");
            let Some(encolado) = interior
                .trabajos
                .iter_mut()
                .find(|encolado| encolado.trabajo.id == id)
            else {
                return Err(None);
            };
            if encolado.trabajo.state != EstadoTrabajo::Queued {
                return Err(Some(encolado.trabajo.state));
            }
            encolado.ejecutar = None;
            encolado.trabajo.state = EstadoTrabajo::Cancelled;
            encolado.trabajo.outcome = Some("cancelled".to_owned());
            encolado.trabajo.finished_at_ms = Some(ahora_ms());
            for elemento in &mut encolado.trabajo.elements {
                if elemento.status == "pending" {
                    elemento.status = "cancelled".to_owned();
                    elemento.message =
                        Some("no se ejecutó: el trabajo se canceló en cola".to_owned());
                }
            }
            encolado.trabajo.clone()
        };
        self.publicar(cancelado.clone());
        Ok(cancelado)
    }

    /// Suelta terminados antiguos hasta caber en la ventana. Un
    /// trabajo en cola o en curso nunca sale por ventana.
    fn recortar(&self, interior: &mut Interior) {
        while interior.trabajos.len() > self.ventana {
            let Some(posicion) = interior
                .trabajos
                .iter()
                .position(|encolado| encolado.trabajo.state.terminado())
            else {
                break;
            };
            interior.trabajos.remove(posicion);
        }
    }

    fn publicar(&self, trabajo: Trabajo) {
        let _ = self.cambios.send(trabajo);
    }

    /// Arranca los trabajos en cola que puedan: clave libre y
    /// hueco global, en orden de llegada.
    fn planificar(self: &Arc<Self>) {
        let mut arranques: Vec<(String, EjecutorTrabajo)> = Vec::new();
        {
            let mut interior = self.interior.lock().expect("registro de trabajos");
            let Interior {
                trabajos,
                en_curso,
                claves_en_curso,
                ..
            } = &mut *interior;
            for encolado in trabajos.iter_mut() {
                if *en_curso >= self.maximo_en_curso {
                    break;
                }
                if encolado.trabajo.state != EstadoTrabajo::Queued {
                    continue;
                }
                if encolado
                    .claves
                    .iter()
                    .any(|clave| claves_en_curso.contains(clave))
                {
                    continue;
                }
                let Some(ejecutar) = encolado.ejecutar.take() else {
                    continue;
                };
                encolado.trabajo.state = EstadoTrabajo::Running;
                encolado.trabajo.started_at_ms = Some(ahora_ms());
                *en_curso += 1;
                for clave in &encolado.claves {
                    claves_en_curso.insert(clave.clone());
                }
                arranques.push((encolado.trabajo.id.clone(), ejecutar));
            }
        }
        for (id, ejecutar) in arranques {
            if let Some(trabajo) = self.obtener(&id) {
                self.publicar(trabajo);
            }
            let registro = Arc::clone(self);
            tokio::spawn(async move {
                let control = ControlTrabajo {
                    registro: Arc::clone(&registro),
                    id: id.clone(),
                };
                // Un pánico del ejecutor no tumba el proceso ni deja
                // la clave ocupada: el trabajo se cierra fallido.
                let resultado = futures_util::FutureExt::catch_unwind(
                    std::panic::AssertUnwindSafe(ejecutar(control)),
                )
                .await;
                if resultado.is_err() {
                    registro.linea(
                        &id,
                        None,
                        "el trabajo se interrumpió por un fallo interno de podpot",
                    );
                }
                registro.terminar(&id);
            });
        }
    }

    /// Cierra el trabajo con el desenlace que digan sus
    /// elementos, libera sus claves y planifica lo siguiente.
    fn terminar(self: &Arc<Self>, id: &str) {
        let terminado = {
            let mut interior = self.interior.lock().expect("registro de trabajos");
            let Some(encolado) = interior
                .trabajos
                .iter_mut()
                .find(|encolado| encolado.trabajo.id == id)
            else {
                return;
            };
            if encolado.trabajo.state != EstadoTrabajo::Running {
                return;
            }
            for elemento in &mut encolado.trabajo.elements {
                if elemento.status == "pending" || elemento.status == "running" {
                    elemento.status = "error".to_owned();
                    elemento.code = Some("job_interrupted".to_owned());
                    elemento.message =
                        Some("el trabajo terminó sin completar este elemento".to_owned());
                }
            }
            let ok = encolado
                .trabajo
                .elements
                .iter()
                .filter(|elemento| elemento.status == "ok")
                .count();
            let error = encolado
                .trabajo
                .elements
                .iter()
                .filter(|elemento| elemento.status == "error")
                .count();
            encolado.trabajo.state = if error == 0 {
                EstadoTrabajo::Completed
            } else if ok > 0 {
                EstadoTrabajo::CompletedWithFailures
            } else {
                EstadoTrabajo::Failed
            };
            encolado.trabajo.outcome = encolado.trabajo.state.desenlace().map(str::to_owned);
            encolado.trabajo.finished_at_ms = Some(ahora_ms());
            let claves = encolado.claves.clone();
            let trabajo = encolado.trabajo.clone();
            interior.en_curso = interior.en_curso.saturating_sub(1);
            for clave in claves {
                interior.claves_en_curso.remove(&clave);
            }
            self.recortar(&mut interior);
            trabajo
        };
        self.publicar(terminado);
        self.planificar();
    }

    fn linea(&self, id: &str, element_id: Option<&str>, texto: &str) {
        let (line, truncated) = recortar(texto);
        let actualizado = {
            let mut interior = self.interior.lock().expect("registro de trabajos");
            let Some(encolado) = interior
                .trabajos
                .iter_mut()
                .find(|encolado| encolado.trabajo.id == id)
            else {
                return;
            };
            encolado.trabajo.output.push(LineaTrabajo {
                timestamp_ms: ahora_ms(),
                element_id: element_id.map(str::to_owned),
                line,
                truncated,
            });
            while encolado.trabajo.output.len() > LINEAS_DE_SALIDA {
                encolado.trabajo.output.remove(0);
                encolado.trabajo.output_truncated = true;
            }
            encolado.trabajo.clone()
        };
        self.publicar(actualizado);
    }

    fn elemento(&self, id: &str, elemento: ElementoTrabajo) {
        let actualizado = {
            let mut interior = self.interior.lock().expect("registro de trabajos");
            let Some(encolado) = interior
                .trabajos
                .iter_mut()
                .find(|encolado| encolado.trabajo.id == id)
            else {
                return;
            };
            if let Some(destino) = encolado
                .trabajo
                .elements
                .iter_mut()
                .find(|candidato| candidato.id == elemento.id)
            {
                *destino = elemento;
            }
            encolado.trabajo.clone()
        };
        self.publicar(actualizado);
    }
}

impl Default for RegistroTrabajos {
    fn default() -> Self {
        Self::new()
    }
}

/// La mano que el ejecutor tiene sobre su trabajo: contar
/// progreso sin tocar el registro entero.
#[derive(Clone)]
pub struct ControlTrabajo {
    registro: Arc<RegistroTrabajos>,
    id: String,
}

impl ControlTrabajo {
    /// El identificador del trabajo en curso.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Marca un elemento en curso.
    pub fn elemento_en_curso(&self, elemento: &ElementoTrabajo) {
        let mut en_curso = elemento.clone();
        en_curso.status = "running".to_owned();
        self.registro.elemento(&self.id, en_curso);
    }

    /// Deja un elemento con su resultado final.
    pub fn elemento_terminado(&self, elemento: ElementoTrabajo) {
        self.registro.elemento(&self.id, elemento);
    }

    /// Añade una línea a la salida retenida del trabajo.
    pub fn linea(&self, element_id: Option<&str>, texto: &str) {
        self.registro.linea(&self.id, element_id, texto);
    }
}

/// Recorta un texto al tope de línea enseñando el recorte.
fn recortar(texto: &str) -> (String, bool) {
    if texto.len() <= TOPE_DE_LINEA {
        return (texto.to_owned(), false);
    }
    let mut corte = TOPE_DE_LINEA;
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    (texto[..corte].to_owned(), true)
}

fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::sync::{Notify, oneshot};

    use super::{
        ControlTrabajo, ElementoTrabajo, EstadoTrabajo, FuturoTrabajo, NuevoTrabajo,
        RegistroTrabajos,
    };

    const ESPERA: Duration = Duration::from_secs(5);

    fn nuevo(clave: &str, elemento: &str) -> NuevoTrabajo {
        NuevoTrabajo {
            kind: "restart".to_owned(),
            actor: "sin-sesion".to_owned(),
            target_type: "card".to_owned(),
            target_id: clave.to_owned(),
            card_ids: vec![clave.to_owned()],
            claves: vec![clave.to_owned()],
            elementos: vec![ElementoTrabajo::pendiente(
                elemento,
                format!("{}.service", elemento.trim_end_matches(".container")),
            )],
        }
    }

    fn bien(elemento: &str) -> impl FnOnce(ControlTrabajo) -> FuturoTrabajo + Send {
        let elemento = elemento.to_owned();
        move |control| {
            Box::pin(async move {
                let mut resultado = ElementoTrabajo::pendiente(&elemento, "web.service");
                control.elemento_en_curso(&resultado);
                control.linea(Some(&elemento), "hecho");
                resultado.status = "ok".to_owned();
                control.elemento_terminado(resultado);
            })
        }
    }

    async fn esperar_estado(
        registro: &RegistroTrabajos,
        id: &str,
        estado: EstadoTrabajo,
    ) -> super::Trabajo {
        tokio::time::timeout(ESPERA, async {
            loop {
                let trabajo = registro.obtener(id).expect("el trabajo está");
                if trabajo.state == estado {
                    return trabajo;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("el estado tiene que llegar")
    }

    /// Un trabajo nace, corre, cuenta progreso y termina con su
    /// desenlace y su salida retenida.
    #[tokio::test]
    async fn trabajo_completa_con_progreso_y_salida() {
        let registro = Arc::new(RegistroTrabajos::new());
        let nacido = registro.crear(nuevo("label:web", "web.container"), bien("web.container"));
        assert_eq!(nacido.id, "job-1");
        let terminado = esperar_estado(&registro, &nacido.id, EstadoTrabajo::Completed).await;
        assert_eq!(terminado.outcome.as_deref(), Some("ok"));
        assert_eq!(terminado.elements[0].status, "ok");
        assert_eq!(terminado.output.len(), 1);
        assert!(terminado.started_at_ms.is_some());
        assert!(terminado.finished_at_ms.is_some());
    }

    /// La misma clave serializa: el segundo espera en cola dicho
    /// como en cola, y cancelarlo en cola no ejecuta nada.
    #[tokio::test]
    async fn misma_clave_serializa_y_cancelar_en_cola_no_ejecuta() {
        let registro = Arc::new(RegistroTrabajos::new());
        let puerta = Arc::new(Notify::new());
        let (aviso, espera) = oneshot::channel::<()>();
        let puerta_clon = Arc::clone(&puerta);
        let primero = registro.crear(nuevo("label:web", "web.container"), move |control| {
            Box::pin(async move {
                let _ = aviso.send(());
                puerta_clon.notified().await;
                let mut resultado = ElementoTrabajo::pendiente("web.container", "web.service");
                resultado.status = "ok".to_owned();
                control.elemento_terminado(resultado);
            })
        });
        espera.await.expect("el primero arrancó");
        let segundo = registro.crear(nuevo("label:web", "db.container"), bien("db.container"));
        assert_eq!(segundo.state, EstadoTrabajo::Queued);
        // En curso no se cancela; en cola sí, sin ejecutar.
        assert_eq!(
            registro.cancelar(&primero.id).unwrap_err(),
            Some(EstadoTrabajo::Running)
        );
        let cancelado = registro.cancelar(&segundo.id).expect("en cola se cancela");
        assert_eq!(cancelado.state, EstadoTrabajo::Cancelled);
        assert_eq!(cancelado.elements[0].status, "cancelled");
        puerta.notify_one();
        esperar_estado(&registro, &primero.id, EstadoTrabajo::Completed).await;
        assert_eq!(
            registro.obtener(&segundo.id).expect("sigue").state,
            EstadoTrabajo::Cancelled,
            "lo cancelado no resucita al liberarse la clave"
        );
        assert_eq!(registro.cancelar("job-99").unwrap_err(), None);
    }

    /// Claves distintas corren en paralelo hasta el límite
    /// global; pasado el límite, el siguiente espera en cola.
    #[tokio::test]
    async fn limite_global_deja_el_resto_en_cola() {
        let registro = Arc::new(RegistroTrabajos::con_limites(100, 2));
        let (abrir, puerta) = tokio::sync::watch::channel(false);
        let mut ids = Vec::new();
        for indice in 0..3 {
            let mut puerta = puerta.clone();
            let clave = format!("label:tarjeta-{indice}");
            let trabajo = registro.crear(nuevo(&clave, "web.container"), move |control| {
                Box::pin(async move {
                    let _ = puerta.wait_for(|abierta| *abierta).await;
                    let mut resultado = ElementoTrabajo::pendiente("web.container", "web.service");
                    resultado.status = "ok".to_owned();
                    control.elemento_terminado(resultado);
                })
            });
            ids.push(trabajo.id);
        }
        assert_eq!(
            registro.obtener(&ids[2]).expect("está").state,
            EstadoTrabajo::Queued,
            "con dos en curso, el tercero espera"
        );
        abrir.send(true).expect("hay trabajos esperando");
        for id in &ids {
            esperar_estado(&registro, id, EstadoTrabajo::Completed).await;
        }
    }

    /// La ventana suelta terminados antiguos y nunca activos.
    #[tokio::test]
    async fn ventana_acotada_suelta_terminados_antiguos() {
        let registro = Arc::new(RegistroTrabajos::con_limites(2, 4));
        for indice in 0..3 {
            let clave = format!("label:tarjeta-{indice}");
            let trabajo = registro.crear(nuevo(&clave, "web.container"), bien("web.container"));
            esperar_estado(&registro, &trabajo.id, EstadoTrabajo::Completed).await;
        }
        assert!(registro.obtener("job-1").is_none(), "el antiguo salió");
        assert!(registro.obtener("job-3").is_some());
        assert_eq!(registro.instantanea().len(), 2);
    }

    /// Un elemento fallido y otro bien: completado con fallos y
    /// desenlace parcial, sin resumir éxito.
    #[tokio::test]
    async fn fallo_parcial_se_dice_parcial() {
        let registro = Arc::new(RegistroTrabajos::new());
        let mut declaracion = nuevo("label:web", "web.container");
        declaracion
            .elementos
            .push(ElementoTrabajo::pendiente("db.container", "db.service"));
        let trabajo = registro.crear(declaracion, |control| {
            Box::pin(async move {
                let mut bien = ElementoTrabajo::pendiente("web.container", "web.service");
                bien.status = "ok".to_owned();
                control.elemento_terminado(bien);
                let mut mal = ElementoTrabajo::pendiente("db.container", "db.service");
                mal.status = "error".to_owned();
                mal.code = Some("systemd_operation_failed".to_owned());
                control.elemento_terminado(mal);
            })
        });
        let terminado =
            esperar_estado(&registro, &trabajo.id, EstadoTrabajo::CompletedWithFailures).await;
        assert_eq!(terminado.outcome.as_deref(), Some("partial"));
    }
}

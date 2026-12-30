//! Los logs de una tarjeta: journald por unidad, mezclados con la
//! salida de acciones, en un solo flujo.
//!
//! La fuente es journald, leído con la CLI canónica
//! (`journalctl --output=json --follow`) detrás del puerto
//! [`FuenteJournal`]: sin enlazar `libsystemd`, sin shell y sin
//! vuelta a la API de Podman si el journal no se alcanza —eso se
//! enseña degradado y dicho, con el montaje que falta—. Un
//! [`HubDeRegistros`] comparte un lector por tarjeta entre sus
//! suscriptores, guarda un anillo acotado para la cola y la
//! reanudación sin duplicar, y apaga el lector cuando nadie mira.
//!
//! Las líneas de acción entran en el mismo anillo con origen
//! propio, sin fingir que son del journal ni escribirse en él.
//! Quien las produce son los trabajos de acción; el hub ya sabe
//! recibirlas.

pub mod fake;
pub mod journal;

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::Serialize;
use tokio::sync::mpsc;

/// La cola inicial que se pide a journald al arrancar un lector.
pub const COLA_INICIAL: usize = 200;
/// El anillo por tarjeta: líneas que caben.
pub const ANILLO_LINEAS: usize = 2_000;
/// El anillo por tarjeta: bytes que caben, lo que antes se alcance.
pub const ANILLO_BYTES: usize = 8 * 1024 * 1024;
/// La línea individual más larga que se guarda; el resto se recorta
/// y el recorte se enseña.
pub const TOPE_DE_LINEA: usize = 8 * 1024;
/// La gracia sin suscriptores antes de apagar el lector y soltar el
/// anillo.
pub const GRACIA_SIN_SUSCRIPTORES: Duration = Duration::from_secs(30);
/// La capacidad del canal de cada suscriptor. Si se llena, ese
/// suscriptor se cierra y reconecta reanudando por secuencia.
pub const CAPACIDAD_DE_SUSCRIPTOR: usize = 512;

/// Una unidad de servicio de la tarjeta, tal y como el modelo la
/// resuelve: archivo y unidad esperada.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnidadDeTarjeta {
    /// El nombre de archivo del servicio (`web.container`).
    pub file: String,
    /// La unidad systemd esperada (`web.service`).
    pub unit: String,
}

/// De dónde sale una línea del flujo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OrigenDeLinea {
    /// Del journal de la unidad.
    Journal,
    /// De la salida de una acción de podpot sobre la tarjeta.
    Action,
}

/// Una línea del flujo de una tarjeta, tal y como viaja al panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LineaDeRegistro {
    /// La secuencia creciente del hub; viaja también como `id` del
    /// evento SSE y es la llave de la reanudación.
    pub sequence: u64,
    /// La hora en milisegundos desde la época, si la fuente la da.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp_ms: Option<i64>,
    /// El archivo del servicio, si su unidad casa con uno de la
    /// tarjeta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_file: Option<String>,
    /// La unidad de la que salió, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Journal o acción, distinguibles siempre.
    pub origin: OrigenDeLinea,
    /// La prioridad de journald (0 emergente … 7 depuración).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<u8>,
    /// El texto de la línea, recortado al tope si pasó.
    pub line: String,
    /// Si el texto llegó más largo que el tope y se recortó.
    pub truncated: bool,
    /// El cursor de journald, solo para deduplicar al reanudar el
    /// lector. Nunca viaja al cliente.
    #[serde(skip)]
    pub cursor: Option<String>,
}

impl LineaDeRegistro {
    fn peso(&self) -> usize {
        self.line.len() + 128
    }
}

/// El estado del journal de una tarjeta, tal y como viaja al panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoDeJournal {
    /// `ok` si el lector lee journald; `degraded` si no se alcanza.
    pub state: String,
    /// El motivo en lenguaje llano, si está degradado.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// El montaje exacto que falta, si falta uno.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_mount: Option<String>,
}

impl EstadoDeJournal {
    /// El journal se lee.
    pub fn ok() -> Self {
        Self {
            state: "ok".to_owned(),
            reason: None,
            missing_mount: None,
        }
    }

    /// El journal no se alcanza, con motivo y montaje que falta.
    pub fn degradado(reason: impl Into<String>, missing_mount: Option<String>) -> Self {
        Self {
            state: "degraded".to_owned(),
            reason: Some(reason.into()),
            missing_mount,
        }
    }

    /// ¿Está degradado?
    pub fn degradado_es(&self) -> bool {
        self.state == "degraded"
    }
}

/// Lo que el hub entrega a cada suscriptor del flujo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDeRegistros {
    /// Una línea, de la cola o del vivo.
    Linea(LineaDeRegistro),
    /// El estado del journal, al conectar y cuando cambia.
    Estado(EstadoDeJournal),
    /// Lo que sigue es la cola fresca entera: lo acumulado ya no
    /// enlaza sin hueco y hay que vaciarlo antes de pintar.
    Reinicio,
}

/// Una línea cruda del journal, antes de entrar en el anillo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineaCruda {
    /// El cursor de journald, para deduplicar y reanudar.
    pub cursor: Option<String>,
    /// La hora en milisegundos desde la época, si viene legible.
    pub timestamp_ms: Option<i64>,
    /// La unidad de la que salió, si el journal la nombra.
    pub unit: Option<String>,
    /// La prioridad de journald, si viene.
    pub priority: Option<u8>,
    /// El texto, ya recortado al tope por la fuente.
    pub line: String,
    /// Si el texto se recortó al tope.
    pub truncated: bool,
}

impl LineaCruda {
    /// Una línea cruda mínima, para el doble y las pruebas.
    pub fn nueva(unit: impl Into<String>, line: impl Into<String>) -> Self {
        Self {
            cursor: None,
            timestamp_ms: None,
            unit: Some(unit.into()),
            priority: None,
            line: line.into(),
            truncated: false,
        }
    }

    /// La misma línea con cursor de journald.
    pub fn con_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }
}

/// Lo que un lector de journal entrega al hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDeLector {
    /// Una línea del journal.
    Linea(LineaCruda),
    /// El journal no se alcanza: motivo y montaje que falta. El
    /// lector se da por terminado; no se relanza en bucle.
    Degradado {
        /// El motivo en lenguaje llano.
        reason: String,
        /// El montaje exacto que falta, si falta uno.
        missing_mount: Option<String>,
    },
    /// El lector terminó sin más que decir.
    Fin,
}

/// El puerto de journald: seguir las unidades de una tarjeta.
///
/// La implementación real lanza `journalctl` sin shell; el doble
/// entrega líneas fabricadas. Al soltarse el receptor —apagado tras
/// la gracia—, la implementación real mata su proceso hijo.
#[async_trait]
pub trait FuenteJournal: Send + Sync {
    /// Arranca un lector para las unidades dadas, con la cola
    /// inicial pedida y reanudando tras el cursor si se da.
    async fn seguir(
        &self,
        unidades: &[UnidadDeTarjeta],
        cola: usize,
        cursor: Option<&str>,
    ) -> mpsc::Receiver<EventoDeLector>;

    /// Lee la cola de una unidad sin seguirla, en orden
    /// cronológico: es la lectura del journal propio para
    /// últimas acciones. Sin journal alcanzable contesta el
    /// degradado con motivo y montaje, como el flujo.
    async fn cola_de_unidad(
        &self,
        unidad: &str,
        lineas: usize,
    ) -> Result<Vec<LineaCruda>, EstadoDeJournal>;
}

/// Recorta un texto al tope de línea enseñando el recorte.
pub fn recortar(texto: &str) -> (String, bool) {
    if texto.len() <= TOPE_DE_LINEA {
        return (texto.to_owned(), false);
    }
    let mut corte = TOPE_DE_LINEA;
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    (texto[..corte].to_owned(), true)
}

struct Interior {
    anillo: VecDeque<LineaDeRegistro>,
    bytes: usize,
    secuencia: u64,
    cursor: Option<String>,
    estado: EstadoDeJournal,
    suscriptores: Vec<mpsc::Sender<EventoDeRegistros>>,
    lector_vivo: bool,
    sin_suscriptores_desde: Option<tokio::time::Instant>,
}

impl Interior {
    fn nuevo() -> Self {
        Self {
            anillo: VecDeque::new(),
            bytes: 0,
            secuencia: 0,
            cursor: None,
            estado: EstadoDeJournal::ok(),
            suscriptores: Vec::new(),
            lector_vivo: false,
            sin_suscriptores_desde: None,
        }
    }

    fn publicar(&mut self, mut linea: LineaDeRegistro) {
        self.secuencia += 1;
        linea.sequence = self.secuencia;
        if let Some(cursor) = &linea.cursor {
            self.cursor = Some(cursor.clone());
        }
        self.bytes += linea.peso();
        self.anillo.push_back(linea.clone());
        while self.anillo.len() > ANILLO_LINEAS || self.bytes > ANILLO_BYTES {
            match self.anillo.pop_front() {
                Some(fuera) => self.bytes = self.bytes.saturating_sub(fuera.peso()),
                None => break,
            }
        }
        self.repartir(EventoDeRegistros::Linea(linea));
    }

    fn repartir(&mut self, evento: EventoDeRegistros) {
        self.suscriptores
            .retain(|suscriptor| suscriptor.try_send(evento.clone()).is_ok());
    }

    fn fijar_estado(&mut self, estado: EstadoDeJournal) {
        if self.estado != estado {
            self.estado = estado.clone();
            self.repartir(EventoDeRegistros::Estado(estado));
        }
    }

    fn ya_visto(&self, cursor: &str) -> bool {
        self.anillo
            .iter()
            .any(|linea| linea.cursor.as_deref() == Some(cursor))
    }
}

struct TarjetaHub {
    id: String,
    unidades: Vec<UnidadDeTarjeta>,
    interior: Mutex<Interior>,
}

/// El registro de hubs por tarjeta: un lector compartido, anillo
/// acotado, reanudación por secuencia y apagado tras la gracia sin
/// suscriptores. Si la membresía cambia entre suscripciones, el hub
/// nuevo sustituye al viejo para quien acaba de abrir.
pub struct HubDeRegistros {
    fuente: Arc<dyn FuenteJournal>,
    tarjetas: Mutex<HashMap<String, Arc<TarjetaHub>>>,
    gracia: Duration,
}

impl std::fmt::Debug for HubDeRegistros {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HubDeRegistros")
            .field(
                "tarjetas",
                &self.tarjetas.lock().map(|t| t.len()).unwrap_or_default(),
            )
            .finish_non_exhaustive()
    }
}

impl HubDeRegistros {
    /// Un hub sobre la fuente dada, con la gracia de la casa.
    pub fn new(fuente: Arc<dyn FuenteJournal>) -> Self {
        Self::con_gracia(fuente, GRACIA_SIN_SUSCRIPTORES)
    }

    /// Un hub con la gracia dada: la puerta de las pruebas del
    /// apagado, sin reloj de pared.
    pub fn con_gracia(fuente: Arc<dyn FuenteJournal>, gracia: Duration) -> Self {
        Self {
            fuente,
            tarjetas: Mutex::new(HashMap::new()),
            gracia,
        }
    }

    fn hub_de(&self, id: &str, unidades: &[UnidadDeTarjeta]) -> (Arc<TarjetaHub>, bool) {
        let mut tarjetas = self.tarjetas.lock().expect("registro de hubs");
        if let Some(hub) = tarjetas.get(id)
            && hub.unidades == unidades
        {
            return (Arc::clone(hub), false);
        }
        let hub = Arc::new(TarjetaHub {
            id: id.to_owned(),
            unidades: unidades.to_vec(),
            interior: Mutex::new(Interior::nuevo()),
        });
        tarjetas.insert(id.to_owned(), Arc::clone(&hub));
        (hub, true)
    }

    /// Suscribe un cliente al flujo de la tarjeta: estado, cola —o
    /// solo lo posterior a `ultima_secuencia`, o reinicio dicho y
    /// cola entera— y después el vivo.
    pub fn suscribir(
        self: &Arc<Self>,
        id: &str,
        unidades: &[UnidadDeTarjeta],
        ultima_secuencia: Option<u64>,
    ) -> mpsc::Receiver<EventoDeRegistros> {
        let (hub, nuevo) = self.hub_de(id, unidades);
        let (emisor, receptor) = mpsc::channel(CAPACIDAD_DE_SUSCRIPTOR);
        {
            let mut interior = hub.interior.lock().expect("interior del hub");
            let _ = emisor.try_send(EventoDeRegistros::Estado(interior.estado.clone()));
            let enlaza = match ultima_secuencia {
                None => true,
                Some(ultima) => {
                    ultima == interior.secuencia
                        || (ultima < interior.secuencia
                            && interior
                                .anillo
                                .front()
                                .is_some_and(|primera| primera.sequence <= ultima + 1))
                }
            };
            if !enlaza {
                let _ = emisor.try_send(EventoDeRegistros::Reinicio);
            }
            for linea in &interior.anillo {
                if enlaza && ultima_secuencia.is_some_and(|ultima| linea.sequence <= ultima) {
                    continue;
                }
                let _ = emisor.try_send(EventoDeRegistros::Linea(linea.clone()));
            }
            interior.suscriptores.push(emisor);
            interior.sin_suscriptores_desde = None;
        }
        if nuevo {
            self.supervisar(&hub);
        }
        receptor
    }

    /// Publica una línea de acción en el flujo de la tarjeta,
    /// creando el hub si no existe. Nunca se escribe en el journal
    /// del sistema.
    pub fn publicar_accion(
        self: &Arc<Self>,
        id: &str,
        unidades: &[UnidadDeTarjeta],
        service_file: Option<&str>,
        texto: &str,
    ) {
        let (hub, nuevo) = self.hub_de(id, unidades);
        let (line, truncated) = recortar(texto);
        let unit = service_file.and_then(|file| {
            unidades
                .iter()
                .find(|unidad| unidad.file == file)
                .map(|unidad| unidad.unit.clone())
        });
        {
            let mut interior = hub.interior.lock().expect("interior del hub");
            interior.publicar(LineaDeRegistro {
                sequence: 0,
                timestamp_ms: Some(ahora_ms()),
                service_file: service_file.map(str::to_owned),
                unit,
                origin: OrigenDeLinea::Action,
                priority: None,
                line,
                truncated,
                cursor: None,
            });
        }
        if nuevo {
            self.supervisar(&hub);
        }
    }

    /// Lee la cola de una unidad por la misma fuente que los
    /// flujos: el journal propio para últimas acciones, sin un
    /// segundo puerto ni una segunda configuración.
    pub async fn cola_de_unidad(
        &self,
        unidad: &str,
        lineas: usize,
    ) -> Result<Vec<LineaCruda>, EstadoDeJournal> {
        self.fuente.cola_de_unidad(unidad, lineas).await
    }

    fn supervisar(self: &Arc<Self>, hub: &Arc<TarjetaHub>) {
        let registro: Weak<Self> = Arc::downgrade(self);
        let fuente = Arc::clone(&self.fuente);
        let hub = Arc::clone(hub);
        let gracia = self.gracia;
        tokio::spawn(async move {
            supervisar_hub(registro, fuente, hub, gracia).await;
        });
    }
}

fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_millis() as i64)
        .unwrap_or_default()
}

async fn supervisar_hub(
    registro: Weak<HubDeRegistros>,
    fuente: Arc<dyn FuenteJournal>,
    hub: Arc<TarjetaHub>,
    gracia: Duration,
) {
    let mut lector: Option<mpsc::Receiver<EventoDeLector>> = None;
    if hub.unidades.is_empty() {
        let mut interior = hub.interior.lock().expect("interior del hub");
        interior.fijar_estado(EstadoDeJournal::degradado(
            "ningún servicio de la tarjeta tiene unidad gobernada que leer",
            None,
        ));
    } else {
        let cursor = hub
            .interior
            .lock()
            .expect("interior del hub")
            .cursor
            .clone();
        lector = Some(
            fuente
                .seguir(&hub.unidades, COLA_INICIAL, cursor.as_deref())
                .await,
        );
        hub.interior.lock().expect("interior del hub").lector_vivo = true;
    }

    let tick = (gracia / 4).clamp(Duration::from_millis(5), Duration::from_secs(1));
    loop {
        tokio::select! {
            evento = async {
                match &mut lector {
                    Some(receptor) => receptor.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                match evento {
                    Some(EventoDeLector::Linea(cruda)) => {
                        let mut interior = hub.interior.lock().expect("interior del hub");
                        if cruda.cursor.as_deref()
                            .is_some_and(|cursor| interior.ya_visto(cursor))
                        {
                            continue;
                        }
                        interior.fijar_estado(EstadoDeJournal::ok());
                        let service_file = cruda.unit.as_deref().and_then(|unit| {
                            hub.unidades.iter()
                                .find(|unidad| unidad.unit == unit)
                                .map(|unidad| unidad.file.clone())
                        });
                        let (line, recortada) = recortar(&cruda.line);
                        interior.publicar(LineaDeRegistro {
                            sequence: 0,
                            timestamp_ms: cruda.timestamp_ms,
                            service_file,
                            unit: cruda.unit,
                            origin: OrigenDeLinea::Journal,
                            priority: cruda.priority,
                            line,
                            truncated: cruda.truncated || recortada,
                            cursor: cruda.cursor,
                        });
                    }
                    Some(EventoDeLector::Degradado { reason, missing_mount }) => {
                        let mut interior = hub.interior.lock().expect("interior del hub");
                        interior.lector_vivo = false;
                        interior.fijar_estado(EstadoDeJournal::degradado(reason, missing_mount));
                        lector = None;
                    }
                    Some(EventoDeLector::Fin) | None => {
                        let mut interior = hub.interior.lock().expect("interior del hub");
                        interior.lector_vivo = false;
                        if !interior.estado.degradado_es() {
                            interior.fijar_estado(EstadoDeJournal::degradado(
                                "el lector de journal terminó",
                                None,
                            ));
                        }
                        lector = None;
                    }
                }
            }
            () = tokio::time::sleep(tick) => {
                let apagar = {
                    let mut interior = hub.interior.lock().expect("interior del hub");
                    interior.suscriptores.retain(|s| !s.is_closed());
                    if interior.suscriptores.is_empty() {
                        let desde = *interior.sin_suscriptores_desde
                            .get_or_insert_with(tokio::time::Instant::now);
                        desde.elapsed() >= gracia
                    } else {
                        interior.sin_suscriptores_desde = None;
                        false
                    }
                };
                if apagar {
                    drop(lector);
                    if let Some(registro) = registro.upgrade() {
                        let mut tarjetas = registro.tarjetas.lock().expect("registro de hubs");
                        if tarjetas.get(&hub.id)
                            .is_some_and(|actual| Arc::ptr_eq(actual, &hub))
                        {
                            tarjetas.remove(&hub.id);
                        }
                    }
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::FakeJournal;
    use super::*;

    fn unidades() -> Vec<UnidadDeTarjeta> {
        vec![
            UnidadDeTarjeta {
                file: "web.container".to_owned(),
                unit: "web.service".to_owned(),
            },
            UnidadDeTarjeta {
                file: "db.container".to_owned(),
                unit: "db.service".to_owned(),
            },
        ]
    }

    async fn lineas(
        receptor: &mut mpsc::Receiver<EventoDeRegistros>,
        cuantas: usize,
    ) -> Vec<LineaDeRegistro> {
        let mut reunidas = Vec::new();
        while reunidas.len() < cuantas {
            let evento = tokio::time::timeout(Duration::from_secs(2), receptor.recv())
                .await
                .expect("el evento tiene que llegar antes del plazo")
                .expect("el canal sigue vivo");
            if let EventoDeRegistros::Linea(linea) = evento {
                reunidas.push(linea);
            }
        }
        reunidas
    }

    /// Escenario «Lector compartido»: dos suscriptores, un lector, y
    /// cada línea con su servicio resuelto desde la unidad.
    #[tokio::test]
    async fn dos_suscriptores_comparten_un_lector() {
        let doble = Arc::new(FakeJournal::con([
            LineaCruda::nueva("web.service", "arranca web").con_cursor("c1"),
            LineaCruda::nueva("db.service", "arranca db").con_cursor("c2"),
        ]));
        let hub = Arc::new(HubDeRegistros::new(doble.clone()));
        let mut uno = hub.suscribir("label:atareao", &unidades(), None);
        let mut otro = hub.suscribir("label:atareao", &unidades(), None);
        let del_uno = lineas(&mut uno, 2).await;
        let del_otro = lineas(&mut otro, 2).await;
        assert_eq!(del_uno, del_otro);
        assert_eq!(del_uno[0].service_file.as_deref(), Some("web.container"));
        assert_eq!(del_uno[1].service_file.as_deref(), Some("db.container"));
        assert_eq!(del_uno[0].origin, OrigenDeLinea::Journal);
        assert_eq!(doble.lectores_abiertos(), 1, "un lector por tarjeta");
        doble.emitir(LineaCruda::nueva("web.service", "en vivo").con_cursor("c3"));
        let vivo = lineas(&mut uno, 1).await;
        assert_eq!(vivo[0].line, "en vivo");
        assert_eq!(vivo[0].sequence, 3);
    }

    /// Escenario «Reanudación sin duplicar».
    #[tokio::test]
    async fn reconectar_repite_solo_lo_posterior() {
        let doble = Arc::new(FakeJournal::con([
            LineaCruda::nueva("web.service", "una").con_cursor("c1"),
            LineaCruda::nueva("web.service", "dos").con_cursor("c2"),
            LineaCruda::nueva("web.service", "tres").con_cursor("c3"),
        ]));
        let hub = Arc::new(HubDeRegistros::new(doble));
        let mut primero = hub.suscribir("label:atareao", &unidades(), None);
        let cola = lineas(&mut primero, 3).await;
        drop(primero);
        let mut segundo = hub.suscribir("label:atareao", &unidades(), Some(cola[1].sequence));
        let repetidas = lineas(&mut segundo, 1).await;
        assert_eq!(repetidas[0].line, "tres");
    }

    /// Escenario «Reinicio dicho».
    #[tokio::test]
    async fn una_secuencia_vieja_recibe_reinicio_y_cola() {
        let doble = Arc::new(FakeJournal::con([
            LineaCruda::nueva("web.service", "una").con_cursor("c1")
        ]));
        let hub = Arc::new(HubDeRegistros::new(doble));
        let mut receptor = hub.suscribir("label:atareao", &unidades(), Some(999));
        let mut eventos = Vec::new();
        while eventos.len() < 3 {
            eventos.push(
                tokio::time::timeout(Duration::from_secs(2), receptor.recv())
                    .await
                    .expect("el evento tiene que llegar")
                    .expect("el canal sigue vivo"),
            );
        }
        assert!(matches!(eventos[0], EventoDeRegistros::Estado(_)));
        assert!(matches!(eventos[1], EventoDeRegistros::Reinicio));
        assert!(matches!(&eventos[2], EventoDeRegistros::Linea(linea) if linea.line == "una"));
    }

    /// Escenario «Lectores dormidos»: sin suscriptores durante la
    /// gracia el lector se cierra; al volver, cola fresca.
    #[tokio::test]
    async fn sin_suscriptores_el_lector_se_apaga() {
        let doble = Arc::new(FakeJournal::con([
            LineaCruda::nueva("web.service", "una").con_cursor("c1")
        ]));
        let hub = Arc::new(HubDeRegistros::con_gracia(
            doble.clone(),
            Duration::from_millis(60),
        ));
        let mut receptor = hub.suscribir("label:atareao", &unidades(), None);
        let _ = lineas(&mut receptor, 1).await;
        drop(receptor);
        let plazo = tokio::time::Instant::now() + Duration::from_secs(2);
        while doble.lectores_cerrados() == 0 {
            assert!(tokio::time::Instant::now() < plazo, "el lector no se apagó");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let mut de_vuelta = hub.suscribir("label:atareao", &unidades(), Some(1));
        let cola = lineas(&mut de_vuelta, 1).await;
        assert_eq!(cola[0].line, "una", "cola fresca al volver");
        assert_eq!(doble.lectores_abiertos(), 2, "un lector nuevo al volver");
    }

    /// Escenario «Línea de acción distinguible».
    #[tokio::test]
    async fn la_linea_de_accion_entra_en_el_anillo() {
        let doble = Arc::new(FakeJournal::new());
        let hub = Arc::new(HubDeRegistros::new(doble));
        hub.publicar_accion(
            "label:atareao",
            &unidades(),
            Some("web.container"),
            "Pulling image",
        );
        let mut receptor = hub.suscribir("label:atareao", &unidades(), None);
        let cola = lineas(&mut receptor, 1).await;
        assert_eq!(cola[0].origin, OrigenDeLinea::Action);
        assert_eq!(cola[0].service_file.as_deref(), Some("web.container"));
        assert_eq!(cola[0].unit.as_deref(), Some("web.service"));
    }

    /// Escenario «Sin journal alcanzable»: degradado dicho con
    /// montaje y la acción sigue llegando.
    #[tokio::test]
    async fn el_degradado_se_dice_y_la_accion_sigue() {
        let doble = Arc::new(FakeJournal::degradado(
            "no se encontró ningún directorio de journal",
            Some("Volume=/run/log/journal:/run/log/journal:ro".to_owned()),
        ));
        let hub = Arc::new(HubDeRegistros::new(doble));
        let mut receptor = hub.suscribir("label:atareao", &unidades(), None);
        let mut estado = None;
        while estado.is_none() {
            let evento = tokio::time::timeout(Duration::from_secs(2), receptor.recv())
                .await
                .expect("el evento tiene que llegar")
                .expect("el canal sigue vivo");
            if let EventoDeRegistros::Estado(recibido) = evento
                && recibido.degradado_es()
            {
                estado = Some(recibido);
            }
        }
        let estado = estado.expect("estado degradado");
        assert!(
            estado
                .missing_mount
                .as_deref()
                .is_some_and(|montaje| montaje.contains("/run/log/journal")),
            "{estado:?}"
        );
        hub.publicar_accion("label:atareao", &unidades(), None, "salida de acción");
        let cola = lineas(&mut receptor, 1).await;
        assert_eq!(cola[0].origin, OrigenDeLinea::Action);
    }

    /// El anillo se acota y la línea larga se recorta con marca.
    #[test]
    fn el_anillo_y_la_linea_se_acotan() {
        let mut interior = Interior::nuevo();
        for numero in 0..(ANILLO_LINEAS + 5) {
            interior.publicar(LineaDeRegistro {
                sequence: 0,
                timestamp_ms: None,
                service_file: None,
                unit: None,
                origin: OrigenDeLinea::Journal,
                priority: None,
                line: format!("línea {numero}"),
                truncated: false,
                cursor: None,
            });
        }
        assert_eq!(interior.anillo.len(), ANILLO_LINEAS);
        assert_eq!(
            interior.anillo.front().map(|linea| linea.line.as_str()),
            Some("línea 5")
        );
        let larga = "x".repeat(TOPE_DE_LINEA + 100);
        let (recortada, marca) = recortar(&larga);
        assert_eq!(recortada.len(), TOPE_DE_LINEA);
        assert!(marca);
    }
}

//! El consumo de CPU y memoria, muestreado solo si se mira.
//!
//! Un solo colector para todo el panel: con al menos un
//! suscriptor del canal muestrea cada 2 segundos los
//! contenedores en marcha del modelo —servicios y externos—,
//! guarda 60 muestras por contenedor y por tarjeta y publica la
//! instantánea entera en cada ciclo. Sin suscriptores durante
//! 15 segundos duerme y suelta la ventana: ni peticiones a
//! Podman ni gráficas que nadie verá, y al volver la primera
//! lectura es inmediata sin datos viejos como actuales.
//!
//! La agregación es honesta o no es: la tarjeta suma solo sus
//! servicios con muestra y dice cuántos faltan, parado o
//! fallido es ausencia con hueco y nunca cero, y la primera
//! muestra enseña memoria con CPU pendiente hasta la segunda.
//! La identidad de cada muestra es la del modelo; el nombre
//! crudo del contenedor nunca es llave del panel.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::Serialize;
use tokio::sync::{Notify, Semaphore, broadcast, watch};

use crate::config::Config;
use crate::modelo::{self, InstantaneaModelo};
use crate::podman::{FuenteInventario, MedidorPodman, MuestraCruda};
use crate::systemd::SystemdClient;

/// Cada cuánto se muestrea con el panel abierto.
pub const INTERVALO_DE_MUESTREO: Duration = Duration::from_secs(2);
/// La gracia sin suscriptores antes de dormir y soltar la
/// ventana: la de dockrs, más corta que la de los logs porque
/// aquí no hay proceso hijo que relanzar.
pub const GRACIA_SIN_SUSCRIPTORES: Duration = Duration::from_secs(15);
/// Muestras por contenedor y tarjeta: 60 a 2 segundos son los
/// 2 minutos de la gráfica.
pub const VENTANA_DE_MUESTRAS: usize = 60;
/// Mediciones a la vez como mucho, como los trabajos en curso.
pub const CONCURRENCIA_DE_MEDICION: usize = 4;
/// Instantáneas que caben en el canal antes de que un suscriptor
/// lento pierda alguna y se le cierre para reconectar fresco.
const CAPACIDAD_DE_CANAL: usize = 4;

/// Un punto de la ventana de un contenedor.
///
/// Los huecos viajan como `null`: parado, fallido o degradado
/// no pinta cero como si fuera medición.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PuntoConsumo {
    /// Cuándo se muestreó, en milisegundos desde la época.
    pub timestamp_ms: u64,
    /// CPU en porcentaje de un núcleo —100 es un núcleo entero—,
    /// si se pudo calcular en este ciclo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<f64>,
    /// Memoria en uso en bytes, si se midió en este ciclo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
}

/// El consumo de un servicio o un externo contenedor.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConsumoContenedor {
    /// Identidad del modelo: archivo del servicio o identidad
    /// del externo.
    pub id: String,
    /// Tarjeta del servicio; los externos no tienen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    /// `valid`, `pending_cpu`, `absent` o `degraded`.
    pub state: String,
    /// Motivo en lenguaje llano cuando no hay muestra válida.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// CPU actual en porcentaje de un núcleo, si se calculó.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<f64>,
    /// Memoria actual en bytes, si se midió.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    /// Límite de memoria en bytes, si la API lo dio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_limit_bytes: Option<u64>,
    /// La ventana de los últimos 2 minutos, con huecos.
    pub history: Vec<PuntoConsumo>,
}

/// Un punto de la ventana agregada de una tarjeta.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PuntoTarjeta {
    /// Cuándo se muestreó, en milisegundos desde la época.
    pub timestamp_ms: u64,
    /// CPU sumada de los servicios con CPU calculada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<f64>,
    /// Memoria sumada de los servicios con muestra.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    /// Si el agregado no cubre a todos los que corren.
    pub partial: bool,
}

/// El consumo agregado de una tarjeta.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConsumoTarjeta {
    /// Identidad de la tarjeta en el modelo.
    pub id: String,
    /// Nombre visible de la tarjeta.
    pub name: String,
    /// CPU sumada de sus servicios con CPU calculada; ausencia
    /// si ninguno corre o ninguno la tiene aún.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<f64>,
    /// Memoria sumada de sus servicios con muestra.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    /// Límite sumado de los servicios muestreados con límite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_limit_bytes: Option<u64>,
    /// Servicios de la tarjeta en marcha según Podman.
    pub services_running: usize,
    /// De esos, con muestra válida en este ciclo.
    pub services_with_sample: usize,
    /// De esos, con CPU calculada en este ciclo.
    pub services_with_cpu: usize,
    /// Si el agregado no cubre a todos los que corren.
    pub partial: bool,
    /// La ventana agregada de los últimos 2 minutos.
    pub history: Vec<PuntoTarjeta>,
}

/// La instantánea entera de consumo de un ciclo.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InstantaneaConsumo {
    /// Cuándo se muestreó, en milisegundos desde la época.
    pub generated_at_ms: u64,
    /// `ok` o `degraded` cuando la capa Podman no responde.
    pub status: String,
    /// Motivo llano del degradado, sin ruta del socket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Cada cuánto se muestrea, para que el panel no lo suponga.
    pub interval_ms: u64,
    /// Muestras que guarda la ventana por contenedor y tarjeta.
    pub window_samples: usize,
    /// Agregado por tarjeta.
    pub cards: Vec<ConsumoTarjeta>,
    /// Consumo por servicio.
    pub services: Vec<ConsumoContenedor>,
    /// Consumo por externo contenedor, en solo lectura.
    pub externals: Vec<ConsumoContenedor>,
}

/// En qué estado está un objetivo de medición este ciclo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EstadoObjetivo {
    /// Corre según Podman: se mide.
    EnMarcha,
    /// No corre: ausencia dicha, sin petición.
    Ausente(String),
    /// No se sabe o no se puede: degradado dicho.
    Degradado(String),
}

/// Un contenedor que el colector conoce por el modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Objetivo {
    /// Identidad del modelo.
    id: String,
    /// Tarjeta, si es un servicio.
    card_id: Option<String>,
    /// Identificador o nombre real que se mide, si se conoce.
    contenedor: Option<String>,
    /// Si corre, no corre o no se sabe.
    estado: EstadoObjetivo,
}

/// Una tarjeta y los servicios que la componen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TarjetaObjetivo {
    /// Identidad de la tarjeta.
    id: String,
    /// Nombre visible.
    name: String,
    /// Servicios que la componen, por identidad.
    service_ids: Vec<String>,
}

/// Lo que hay que medir en un ciclo, derivado del modelo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Objetivos {
    /// Tarjetas con su membresía.
    tarjetas: Vec<TarjetaObjetivo>,
    /// Servicios gobernados.
    servicios: Vec<Objetivo>,
    /// Externos contenedor.
    externos: Vec<Objetivo>,
    /// Motivo llano si la capa Podman está degradada: entonces
    /// no se mide nada y todo se enseña degradado.
    degradado: Option<String>,
}

/// De dónde salen los objetivos de cada ciclo.
///
/// Trait y no tipo concreto por la misma razón que los puertos
/// de Podman: las pruebas inyectan objetivos fabricados y el
/// colector se mide sin archivos, bus ni socket.
#[async_trait]
pub(crate) trait FuenteObjetivos: Send + Sync + fmt::Debug {
    /// Los objetivos de este ciclo.
    async fn objetivos(&self) -> Objetivos;
}

/// Los objetivos de verdad: la instantánea del modelo
/// reconstruida en cada ciclo, la misma que enseña el panel.
#[derive(Debug)]
pub(crate) struct ObjetivosDelModelo {
    /// La configuración ya resuelta.
    config: Arc<Config>,
    /// El cliente de systemd del estado.
    systemd: Arc<dyn SystemdClient>,
    /// El inventario de Podman del estado.
    inventario: Arc<dyn FuenteInventario>,
}

impl ObjetivosDelModelo {
    /// Compone la fuente con las piezas del estado.
    pub(crate) fn new(
        config: Arc<Config>,
        systemd: Arc<dyn SystemdClient>,
        inventario: Arc<dyn FuenteInventario>,
    ) -> Self {
        Self {
            config,
            systemd,
            inventario,
        }
    }
}

#[async_trait]
impl FuenteObjetivos for ObjetivosDelModelo {
    async fn objetivos(&self) -> Objetivos {
        let instantanea = modelo::construir(
            &self.config,
            self.systemd.as_ref(),
            self.inventario.as_ref(),
        )
        .await;
        objetivos_desde(&instantanea)
    }
}

/// Deriva los objetivos de una instantánea del modelo.
///
/// Solo se mide lo que Podman dice que corre. Con la capa
/// Podman degradada no se sabe si corre nada: todo degradado
/// con el motivo del modelo y ninguna petición.
fn objetivos_desde(instantanea: &InstantaneaModelo) -> Objetivos {
    let degradado = (instantanea.layers.podman.status != "ok").then(|| {
        instantanea
            .layers
            .podman
            .message
            .clone()
            .unwrap_or_else(|| "la capa de Podman no responde".to_owned())
    });

    let servicios = instantanea
        .services
        .iter()
        .map(|servicio| {
            let contenedor = servicio
                .podman
                .id
                .clone()
                .or_else(|| servicio.podman.name.clone());
            let estado = if let Some(motivo) = &degradado {
                EstadoObjetivo::Degradado(motivo.clone())
            } else if servicio.podman.state.as_deref() == Some("running") {
                EstadoObjetivo::EnMarcha
            } else if servicio.podman.present == Some(false) {
                EstadoObjetivo::Ausente(
                    "sin contenedor creado: no hay consumo que medir".to_owned(),
                )
            } else if let Some(estado) = &servicio.podman.state {
                EstadoObjetivo::Ausente(format!(
                    "contenedor en estado {estado}: sin muestra, no cero"
                ))
            } else {
                EstadoObjetivo::Degradado("no se conoce el estado del contenedor".to_owned())
            };
            Objetivo {
                id: servicio.id.clone(),
                card_id: Some(servicio.card_id.clone()),
                contenedor,
                estado,
            }
        })
        .collect();

    let externos = instantanea
        .externals
        .iter()
        .filter(|externo| externo.kind == "container")
        .map(|externo| {
            let contenedor = externo
                .object_id
                .clone()
                .or_else(|| (!externo.name.is_empty()).then(|| externo.name.clone()));
            let estado = if let Some(motivo) = &degradado {
                EstadoObjetivo::Degradado(motivo.clone())
            } else if externo.state.as_deref() == Some("running") {
                EstadoObjetivo::EnMarcha
            } else if let Some(estado) = &externo.state {
                EstadoObjetivo::Ausente(format!(
                    "contenedor en estado {estado}: sin muestra, no cero"
                ))
            } else {
                EstadoObjetivo::Degradado("no se conoce el estado del contenedor".to_owned())
            };
            Objetivo {
                id: externo.id.clone(),
                card_id: None,
                contenedor,
                estado,
            }
        })
        .collect();

    Objetivos {
        tarjetas: instantanea
            .cards
            .iter()
            .map(|tarjeta| TarjetaObjetivo {
                id: tarjeta.id.clone(),
                name: tarjeta.name.clone(),
                service_ids: tarjeta.service_ids.clone(),
            })
            .collect(),
        servicios,
        externos,
        degradado,
    }
}

/// Los ritmos del colector, con los de producción por defecto.
///
/// Entran por parámetro para que las pruebas midan dormir,
/// gracia y ventana sin esperar los tiempos de verdad.
#[derive(Debug, Clone, Copy)]
struct ConfigColector {
    /// Cada cuánto se muestrea con suscriptores.
    intervalo: Duration,
    /// Gracia sin suscriptores antes de dormir.
    gracia: Duration,
    /// Muestras que guarda la ventana.
    ventana: usize,
    /// Mediciones a la vez como mucho.
    concurrencia: usize,
}

impl Default for ConfigColector {
    fn default() -> Self {
        Self {
            intervalo: INTERVALO_DE_MUESTREO,
            gracia: GRACIA_SIN_SUSCRIPTORES,
            ventana: VENTANA_DE_MUESTRAS,
            concurrencia: CONCURRENCIA_DE_MEDICION,
        }
    }
}

/// La muestra anterior de un contenedor, para el delta de CPU.
#[derive(Debug, Clone, Copy)]
struct Previo {
    /// CPU total del contenedor en la muestra anterior.
    cpu_total_ns: u64,
    /// CPU del sistema en la muestra anterior, si vino.
    cpu_sistema_ns: Option<u64>,
    /// Cuándo se tomó, para el delta de reloj de respaldo.
    instante: Instant,
}

/// El estado mutable del colector, bajo un solo candado.
#[derive(Debug, Default)]
struct Estado {
    /// Suscriptores vivos del canal.
    suscriptores: usize,
    /// Si la tarea de muestreo está en pie.
    tarea_activa: bool,
    /// Ventana por identidad de contenedor, con su clase en la
    /// llave para que un servicio y un externo no se pisen.
    ventana: BTreeMap<String, VecDeque<PuntoConsumo>>,
    /// Ventana agregada por tarjeta.
    ventana_tarjetas: BTreeMap<String, VecDeque<PuntoTarjeta>>,
    /// Muestra anterior por contenedor real medido.
    previos: BTreeMap<String, Previo>,
    /// La última instantánea publicada, para quien se suscribe
    /// entre ciclos. Se suelta al dormir.
    ultima: Option<InstantaneaConsumo>,
}

/// Una suscripción viva al canal de consumo.
///
/// Al soltarse, el colector cuenta un suscriptor menos y, si
/// era el último, empieza la gracia tras la que duerme.
pub struct Suscripcion {
    /// Instantánea ya disponible al suscribirse, si el colector
    /// estaba despierto; si dormía, la primera llega por el
    /// receptor sin esperar el ciclo.
    pub inicial: Option<InstantaneaConsumo>,
    /// Las instantáneas de cada ciclo. Atrasarse y perder
    /// alguna es señal de cerrar y reconectar fresco.
    pub receptor: broadcast::Receiver<InstantaneaConsumo>,
    /// La cuenta de suscriptor, soltada al caer la suscripción.
    _guarda: GuardaSuscriptor,
}

/// La cuenta de un suscriptor, restada al soltarse.
#[derive(Debug)]
struct GuardaSuscriptor {
    /// El colector al que restar, sin mantenerlo vivo.
    colector: Weak<ColectorConsumo>,
}

impl Drop for GuardaSuscriptor {
    fn drop(&mut self) {
        if let Some(colector) = self.colector.upgrade() {
            {
                let mut estado = colector.estado.lock().expect("candado del colector");
                estado.suscriptores = estado.suscriptores.saturating_sub(1);
            }
            colector.despertar.notify_waiters();
        }
    }
}

/// El colector de consumo: duerme sin suscriptores y muestrea
/// cada 2 segundos con al menos uno.
#[derive(Debug)]
pub struct ColectorConsumo {
    /// El puerto de medición.
    medidor: Arc<dyn MedidorPodman>,
    /// De dónde salen los objetivos de cada ciclo.
    fuente: Arc<dyn FuenteObjetivos>,
    /// Ritmos y topes.
    config: ConfigColector,
    /// El cierre del proceso: la tarea muere con él.
    apagado: watch::Receiver<bool>,
    /// El canal de instantáneas publicadas.
    canal: broadcast::Sender<InstantaneaConsumo>,
    /// Despierta a la tarea cuando cambia la cuenta de
    /// suscriptores.
    despertar: Notify,
    /// El estado mutable, bajo un solo candado.
    estado: Mutex<Estado>,
}

impl ColectorConsumo {
    /// Un colector con los ritmos de producción.
    pub(crate) fn new(
        medidor: Arc<dyn MedidorPodman>,
        fuente: Arc<dyn FuenteObjetivos>,
        apagado: watch::Receiver<bool>,
    ) -> Self {
        Self::con_config(medidor, fuente, apagado, ConfigColector::default())
    }

    /// El constructor con ritmos explícitos, para las pruebas.
    fn con_config(
        medidor: Arc<dyn MedidorPodman>,
        fuente: Arc<dyn FuenteObjetivos>,
        apagado: watch::Receiver<bool>,
        config: ConfigColector,
    ) -> Self {
        let (canal, _) = broadcast::channel(CAPACIDAD_DE_CANAL);
        Self {
            medidor,
            fuente,
            config,
            apagado,
            canal,
            despertar: Notify::new(),
            estado: Mutex::new(Estado::default()),
        }
    }

    /// Se suscribe al canal y despierta el colector si dormía.
    ///
    /// La suscripción al canal y la cuenta van bajo el mismo
    /// candado que guarda la última instantánea: quien llega
    /// entre ciclos recibe la última y luego cada ciclo nuevo,
    /// sin hueco que reconciliar porque cada evento es la
    /// instantánea entera.
    pub fn suscribir(self: &Arc<Self>) -> Suscripcion {
        let (inicial, receptor, arrancar) = {
            let mut estado = self.estado.lock().expect("candado del colector");
            estado.suscriptores += 1;
            let receptor = self.canal.subscribe();
            let inicial = estado.ultima.clone();
            let arrancar = !estado.tarea_activa;
            if arrancar {
                estado.tarea_activa = true;
            }
            (inicial, receptor, arrancar)
        };
        // Si la tarea estaba en la gracia, que muestree ya: al
        // volver, la primera lectura es inmediata.
        self.despertar.notify_waiters();
        if arrancar {
            let colector = self.clone();
            tokio::spawn(async move { colector.tarea().await });
        }
        Suscripcion {
            inicial,
            receptor,
            _guarda: GuardaSuscriptor {
                colector: Arc::downgrade(self),
            },
        }
    }

    /// Si el colector está dormido: sin tarea ni ventana.
    #[cfg(test)]
    fn dormido(&self) -> bool {
        let estado = self.estado.lock().expect("candado del colector");
        !estado.tarea_activa && estado.ultima.is_none()
    }

    /// La tarea de muestreo: ciclo inmediato, ritmo, gracia y
    /// sueño. Muere con el apagado o tras la gracia sin nadie.
    async fn tarea(self: Arc<Self>) {
        let mut apagado = self.apagado.clone();
        let mut gracia_desde: Option<Instant> = None;
        loop {
            if *apagado.borrow() {
                self.dormir();
                return;
            }
            let suscriptores = self
                .estado
                .lock()
                .expect("candado del colector")
                .suscriptores;
            if suscriptores == 0 {
                let desde = *gracia_desde.get_or_insert_with(Instant::now);
                let restante = self.config.gracia.saturating_sub(desde.elapsed());
                if restante.is_zero() {
                    // Bajo el mismo candado que la cuenta: si un
                    // suscriptor llegó justo ahora, no se duerme
                    // debajo de él.
                    let mut estado = self.estado.lock().expect("candado del colector");
                    if estado.suscriptores > 0 {
                        gracia_desde = None;
                        continue;
                    }
                    estado.ventana.clear();
                    estado.ventana_tarjetas.clear();
                    estado.previos.clear();
                    estado.ultima = None;
                    estado.tarea_activa = false;
                    return;
                }
                tokio::select! {
                    biased;
                    _ = apagado.wait_for(|apagado| *apagado) => {}
                    _ = self.despertar.notified() => {}
                    _ = tokio::time::sleep(restante) => {}
                }
                continue;
            }

            gracia_desde = None;
            self.ciclo().await;

            // Ritmo desde el fin del ciclo, sin solapar ciclos.
            // Un cambio de suscriptores despierta antes: si ya no
            // queda nadie, la gracia empieza sin esperar el
            // intervalo; si llegó alguien, se sigue durmiendo lo
            // que quedaba, que la instantánea última ya le llegó.
            let limite = Instant::now() + self.config.intervalo;
            loop {
                let restante = limite.saturating_duration_since(Instant::now());
                if restante.is_zero() || *apagado.borrow() {
                    break;
                }
                tokio::select! {
                    biased;
                    _ = apagado.wait_for(|apagado| *apagado) => break,
                    _ = self.despertar.notified() => {
                        let quedan = self
                            .estado
                            .lock()
                            .expect("candado del colector")
                            .suscriptores;
                        if quedan == 0 {
                            break;
                        }
                    }
                    _ = tokio::time::sleep(restante) => break,
                }
            }
        }
    }

    /// Suelta ventana, previos y última instantánea, y marca la
    /// tarea como apagada.
    fn dormir(&self) {
        let mut estado = self.estado.lock().expect("candado del colector");
        estado.ventana.clear();
        estado.ventana_tarjetas.clear();
        estado.previos.clear();
        estado.ultima = None;
        estado.tarea_activa = false;
    }

    /// Un ciclo: objetivos, medición acotada, agregación y
    /// publicación de la instantánea entera.
    async fn ciclo(&self) {
        let objetivos = self.fuente.objetivos().await;
        let ahora = Instant::now();
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duracion| duracion.as_millis() as u64)
            .unwrap_or_default();

        // Solo se mide lo que corre y con identidad real que
        // medir. Con la capa degradada no sale ninguna petición:
        // los objetivos ya vienen degradados.
        let mut a_medir: Vec<(String, String)> = Vec::new();
        for (clase, objetivo) in objetivos
            .servicios
            .iter()
            .map(|objetivo| ("service", objetivo))
            .chain(
                objetivos
                    .externos
                    .iter()
                    .map(|objetivo| ("external", objetivo)),
            )
        {
            if objetivo.estado == EstadoObjetivo::EnMarcha
                && let Some(contenedor) = &objetivo.contenedor
            {
                a_medir.push((format!("{clase}:{}", objetivo.id), contenedor.clone()));
            }
        }

        let semaforo = Arc::new(Semaphore::new(self.config.concurrencia.max(1)));
        let mut tareas = tokio::task::JoinSet::new();
        for (clave, contenedor) in a_medir {
            let medidor = self.medidor.clone();
            let semaforo = semaforo.clone();
            tareas.spawn(async move {
                let _permiso = semaforo.acquire().await;
                let resultado = medidor.medir(&contenedor).await;
                (clave, contenedor, resultado)
            });
        }
        let mut mediciones: BTreeMap<String, (String, Result<MuestraCruda, ()>)> = BTreeMap::new();
        while let Some(unida) = tareas.join_next().await {
            if let Ok((clave, contenedor, resultado)) = unida {
                mediciones.insert(clave, (contenedor, resultado.map_err(|_| ())));
            }
        }

        let instantanea = {
            let mut estado = self.estado.lock().expect("candado del colector");

            // Lo que ya no está en el modelo sale de la ventana y
            // de los previos: si vuelve, su primera CPU estará
            // pendiente salvo previa en la respuesta.
            let claves: BTreeSet<String> = objetivos
                .servicios
                .iter()
                .map(|objetivo| format!("service:{}", objetivo.id))
                .chain(
                    objetivos
                        .externos
                        .iter()
                        .map(|objetivo| format!("external:{}", objetivo.id)),
                )
                .collect();
            estado.ventana.retain(|clave, _| claves.contains(clave));
            let tarjetas: BTreeSet<&str> = objetivos
                .tarjetas
                .iter()
                .map(|tarjeta| tarjeta.id.as_str())
                .collect();
            estado
                .ventana_tarjetas
                .retain(|id, _| tarjetas.contains(id.as_str()));
            let contenedores: BTreeSet<&str> = objetivos
                .servicios
                .iter()
                .chain(objetivos.externos.iter())
                .filter(|objetivo| objetivo.estado == EstadoObjetivo::EnMarcha)
                .filter_map(|objetivo| objetivo.contenedor.as_deref())
                .collect();
            estado
                .previos
                .retain(|contenedor, _| contenedores.contains(contenedor.as_str()));

            let mut servicios = Vec::new();
            for objetivo in &objetivos.servicios {
                servicios.push(self.consumo_de(
                    &mut estado,
                    "service",
                    objetivo,
                    &mediciones,
                    ahora,
                    timestamp_ms,
                ));
            }
            let mut externos = Vec::new();
            for objetivo in &objetivos.externos {
                externos.push(self.consumo_de(
                    &mut estado,
                    "external",
                    objetivo,
                    &mediciones,
                    ahora,
                    timestamp_ms,
                ));
            }

            let por_servicio: BTreeMap<&str, &ConsumoContenedor> = servicios
                .iter()
                .map(|servicio| (servicio.id.as_str(), servicio))
                .collect();
            let en_marcha: BTreeSet<&str> = objetivos
                .servicios
                .iter()
                .filter(|objetivo| objetivo.estado == EstadoObjetivo::EnMarcha)
                .map(|objetivo| objetivo.id.as_str())
                .collect();

            let mut tarjetas_consumo = Vec::new();
            for tarjeta in &objetivos.tarjetas {
                let mut corriendo = 0usize;
                let mut con_muestra = 0usize;
                let mut con_cpu = 0usize;
                let mut con_memoria = 0usize;
                let mut cpu = 0.0f64;
                let mut memoria = 0u64;
                let mut limite = 0u64;
                let mut hay_limite = false;
                for id in &tarjeta.service_ids {
                    if !en_marcha.contains(id.as_str()) {
                        continue;
                    }
                    corriendo += 1;
                    let Some(servicio) = por_servicio.get(id.as_str()) else {
                        continue;
                    };
                    if servicio.state == "valid" || servicio.state == "pending_cpu" {
                        con_muestra += 1;
                    }
                    if let Some(valor) = servicio.cpu_percent {
                        con_cpu += 1;
                        cpu += valor;
                    }
                    if let Some(valor) = servicio.memory_bytes {
                        con_memoria += 1;
                        memoria += valor;
                    }
                    if let Some(valor) = servicio.memory_limit_bytes {
                        hay_limite = true;
                        limite += valor;
                    }
                }
                let parcial = corriendo > 0
                    && (con_muestra < corriendo || con_cpu < corriendo || con_memoria < corriendo);
                let cpu_percent = (con_cpu > 0).then(|| redondear(cpu));
                let memory_bytes = (con_memoria > 0).then_some(memoria);
                let ventana = estado
                    .ventana_tarjetas
                    .entry(tarjeta.id.clone())
                    .or_default();
                ventana.push_back(PuntoTarjeta {
                    timestamp_ms,
                    cpu_percent,
                    memory_bytes,
                    partial: parcial,
                });
                while ventana.len() > self.config.ventana.max(1) {
                    ventana.pop_front();
                }
                tarjetas_consumo.push(ConsumoTarjeta {
                    id: tarjeta.id.clone(),
                    name: tarjeta.name.clone(),
                    cpu_percent,
                    memory_bytes,
                    memory_limit_bytes: hay_limite.then_some(limite),
                    services_running: corriendo,
                    services_with_sample: con_muestra,
                    services_with_cpu: con_cpu,
                    partial: parcial,
                    history: ventana.iter().copied().collect(),
                });
            }

            let instantanea = InstantaneaConsumo {
                generated_at_ms: timestamp_ms,
                status: if objetivos.degradado.is_some() {
                    "degraded".to_owned()
                } else {
                    "ok".to_owned()
                },
                message: objetivos.degradado.clone(),
                interval_ms: self.config.intervalo.as_millis() as u64,
                window_samples: self.config.ventana,
                cards: tarjetas_consumo,
                services: servicios,
                externals: externos,
            };
            estado.ultima = Some(instantanea.clone());
            instantanea
        };

        // Sin receptores no es error: el último pudo irse a mitad
        // de ciclo y la gracia ya cuenta.
        let _ = self.canal.send(instantanea);
    }

    /// El consumo de un objetivo en este ciclo, con su punto
    /// añadido a la ventana.
    #[allow(clippy::too_many_arguments)]
    fn consumo_de(
        &self,
        estado: &mut Estado,
        clase: &str,
        objetivo: &Objetivo,
        mediciones: &BTreeMap<String, (String, Result<MuestraCruda, ()>)>,
        ahora: Instant,
        timestamp_ms: u64,
    ) -> ConsumoContenedor {
        let clave = format!("{clase}:{}", objetivo.id);
        let (estado_muestra, motivo, cpu_percent, memory_bytes, memory_limit_bytes) =
            match &objetivo.estado {
                EstadoObjetivo::Ausente(motivo) => {
                    ("absent", Some(motivo.clone()), None, None, None)
                }
                EstadoObjetivo::Degradado(motivo) => {
                    ("degraded", Some(motivo.clone()), None, None, None)
                }
                EstadoObjetivo::EnMarcha => match mediciones.get(&clave) {
                    Some((contenedor, Ok(muestra))) => {
                        let previo = estado.previos.get(contenedor).copied();
                        let cpu = calcular_cpu(muestra, previo, ahora);
                        estado.previos.insert(
                            contenedor.clone(),
                            Previo {
                                cpu_total_ns: muestra.cpu_total_ns,
                                cpu_sistema_ns: muestra.cpu_sistema_ns,
                                instante: ahora,
                            },
                        );
                        match cpu {
                            Some(cpu) => (
                                "valid",
                                None,
                                Some(cpu),
                                muestra.memoria_bytes,
                                muestra.memoria_limite_bytes,
                            ),
                            None => (
                                "pending_cpu",
                                Some("primera muestra: la CPU llega con la siguiente".to_owned()),
                                None,
                                muestra.memoria_bytes,
                                muestra.memoria_limite_bytes,
                            ),
                        }
                    }
                    Some((_, Err(()))) => (
                        "degraded",
                        Some("no se pudo medir este contenedor en este ciclo".to_owned()),
                        None,
                        None,
                        None,
                    ),
                    None => (
                        "degraded",
                        Some("corre según Podman pero sin identificador que medir".to_owned()),
                        None,
                        None,
                        None,
                    ),
                },
            };

        let ventana = estado.ventana.entry(clave).or_default();
        ventana.push_back(PuntoConsumo {
            timestamp_ms,
            cpu_percent,
            memory_bytes,
        });
        while ventana.len() > self.config.ventana.max(1) {
            ventana.pop_front();
        }

        ConsumoContenedor {
            id: objetivo.id.clone(),
            card_id: objetivo.card_id.clone(),
            state: estado_muestra.to_owned(),
            reason: motivo,
            cpu_percent,
            memory_bytes,
            memory_limit_bytes,
            history: ventana.iter().copied().collect(),
        }
    }
}

/// El porcentaje de CPU de una muestra, en base de un núcleo.
///
/// Delta del contenedor entre delta del sistema por núcleos
/// cuando la API da ambos; si no, delta del contenedor entre
/// delta de reloj entre muestras del colector. Sin anterior ni
/// previa utilizable en la respuesta, pendiente: no cero.
fn calcular_cpu(muestra: &MuestraCruda, previo: Option<Previo>, ahora: Instant) -> Option<f64> {
    if let Some(previo) = previo {
        let delta = muestra.cpu_total_ns.checked_sub(previo.cpu_total_ns)?;
        if let (Some(sistema), Some(sistema_previo), Some(nucleos)) = (
            muestra.cpu_sistema_ns,
            previo.cpu_sistema_ns,
            muestra.nucleos,
        ) && let Some(delta_sistema) = sistema.checked_sub(sistema_previo)
            && delta_sistema > 0
        {
            return Some(redondear(
                delta as f64 / delta_sistema as f64 * f64::from(nucleos) * 100.0,
            ));
        }
        let transcurrido = ahora.saturating_duration_since(previo.instante);
        if !transcurrido.is_zero() {
            return Some(redondear(
                delta as f64 / transcurrido.as_nanos() as f64 * 100.0,
            ));
        }
        return None;
    }

    let previa = muestra.cpu_previa_ns?;
    let delta = muestra.cpu_total_ns.checked_sub(previa)?;
    let sistema = muestra.cpu_sistema_ns?;
    let sistema_previa = muestra.cpu_sistema_previa_ns?;
    let nucleos = muestra.nucleos?;
    let delta_sistema = sistema.checked_sub(sistema_previa)?;
    if delta_sistema == 0 {
        return None;
    }
    Some(redondear(
        delta as f64 / delta_sistema as f64 * f64::from(nucleos) * 100.0,
    ))
}

/// Dos decimales: precisión de sobra para una gráfica y un JSON
/// estable entre ciclos.
fn redondear(valor: f64) -> f64 {
    (valor * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Duration;

    use super::*;
    use crate::podman::fake::FakeMedicion;

    /// Objetivos fabricados, sustituibles a mitad de prueba.
    #[derive(Debug)]
    struct FuenteFalsa {
        objetivos: Mutex<Objetivos>,
    }

    impl FuenteFalsa {
        fn con(objetivos: Objetivos) -> Self {
            Self {
                objetivos: Mutex::new(objetivos),
            }
        }
    }

    #[async_trait]
    impl FuenteObjetivos for FuenteFalsa {
        async fn objetivos(&self) -> Objetivos {
            self.objetivos.lock().expect("candado").clone()
        }
    }

    fn objetivo(id: &str, tarjeta: Option<&str>, estado: EstadoObjetivo) -> Objetivo {
        Objetivo {
            id: id.to_owned(),
            card_id: tarjeta.map(str::to_owned),
            contenedor: Some(format!("contenedor-{id}")),
            estado,
        }
    }

    fn muestra(cpu_total_ns: u64, cpu_sistema_ns: u64, memoria: u64) -> MuestraCruda {
        MuestraCruda {
            cpu_total_ns,
            cpu_sistema_ns: Some(cpu_sistema_ns),
            nucleos: Some(4),
            cpu_previa_ns: None,
            cpu_sistema_previa_ns: None,
            memoria_bytes: Some(memoria),
            memoria_limite_bytes: Some(1_000_000),
        }
    }

    fn colector(
        medidor: Arc<FakeMedicion>,
        objetivos: Objetivos,
    ) -> (Arc<ColectorConsumo>, watch::Sender<bool>) {
        let (cierre, apagado) = watch::channel(false);
        let colector = Arc::new(ColectorConsumo::con_config(
            medidor,
            Arc::new(FuenteFalsa::con(objetivos)),
            apagado,
            ConfigColector {
                intervalo: Duration::from_millis(20),
                gracia: Duration::from_millis(60),
                ventana: 3,
                concurrencia: 4,
            },
        ));
        (colector, cierre)
    }

    /// Espera por condición con plazo: nada de fiar el resultado
    /// a un sueño fijo.
    async fn esperar(condicion: impl Fn() -> bool, que: &str) {
        tokio::time::timeout(Duration::from_secs(5), async {
            while !condicion() {
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no llegó: {que}"));
    }

    async fn siguiente(suscripcion: &mut Suscripcion) -> InstantaneaConsumo {
        tokio::time::timeout(Duration::from_secs(5), suscripcion.receptor.recv())
            .await
            .expect("la instantánea llega antes del plazo")
            .expect("el canal sigue vivo")
    }

    /// La base del porcentaje: delta del sistema por núcleos,
    /// reloj de respaldo y previa de la respuesta.
    #[test]
    fn el_porcentaje_de_cpu_tiene_base_dicha() {
        let ahora = Instant::now();
        let previo = Previo {
            cpu_total_ns: 1_000_000_000,
            cpu_sistema_ns: Some(20_000_000_000),
            instante: ahora - Duration::from_secs(2),
        };
        // 2 s de contenedor en 2 s de reloj: el sistema suma
        // 8 s entre sus 4 núcleos y el resultado es un núcleo
        // entero.
        assert_eq!(
            calcular_cpu(
                &muestra(3_000_000_000, 28_000_000_000, 1),
                Some(previo),
                ahora
            ),
            Some(100.0)
        );
        // Sin delta del sistema, el reloj entre muestras da la
        // misma base: 1 s de CPU en 2 s es medio núcleo.
        let mut sin_sistema = muestra(2_000_000_000, 0, 1);
        sin_sistema.cpu_sistema_ns = None;
        assert_eq!(calcular_cpu(&sin_sistema, Some(previo), ahora), Some(50.0));
        // Sin anterior ni previa utilizable: pendiente, no cero.
        assert_eq!(
            calcular_cpu(&muestra(3_000_000_000, 28_000_000_000, 1), None, ahora),
            None
        );
        // Con previa en la respuesta, la primera sale entera.
        let mut con_previa = muestra(3_000_000_000, 28_000_000_000, 1);
        con_previa.cpu_previa_ns = Some(1_000_000_000);
        con_previa.cpu_sistema_previa_ns = Some(20_000_000_000);
        assert_eq!(calcular_cpu(&con_previa, None, ahora), Some(100.0));
    }

    /// Agregación honesta: primera CPU pendiente, parcial con
    /// conteo, parado ausente sin cero y externo con su cifra.
    #[tokio::test]
    async fn la_agregacion_dice_el_parcial_y_la_ausencia() {
        let medidor = Arc::new(FakeMedicion::new());
        medidor.poner(
            "contenedor-web.container",
            vec![
                muestra(1_000_000_000, 20_000_000_000, 100),
                muestra(3_000_000_000, 28_000_000_000, 120),
            ],
        );
        medidor.poner(
            "contenedor-suelto",
            vec![
                muestra(500_000_000, 20_000_000_000, 50),
                muestra(1_500_000_000, 28_000_000_000, 60),
            ],
        );
        let objetivos = Objetivos {
            tarjetas: vec![TarjetaObjetivo {
                id: "label:web".to_owned(),
                name: "web".to_owned(),
                service_ids: vec!["web.container".to_owned(), "db.container".to_owned()],
            }],
            servicios: vec![
                objetivo("web.container", Some("label:web"), EstadoObjetivo::EnMarcha),
                objetivo(
                    "db.container",
                    Some("label:web"),
                    EstadoObjetivo::Ausente(
                        "contenedor en estado exited: sin muestra, no cero".to_owned(),
                    ),
                ),
            ],
            externos: vec![objetivo("container:suelto", None, EstadoObjetivo::EnMarcha)],
            degradado: None,
        };
        // El externo se mide por su contenedor real, no por su
        // identidad del modelo.
        let mut objetivos = objetivos;
        objetivos.externos[0].contenedor = Some("contenedor-suelto".to_owned());
        let (colector, _cierre) = colector(medidor.clone(), objetivos);

        let mut suscripcion = colector.suscribir();
        assert!(
            suscripcion.inicial.is_none(),
            "dormido: sin instantánea vieja"
        );
        let primera = siguiente(&mut suscripcion).await;

        assert_eq!(primera.status, "ok");
        assert_eq!(primera.interval_ms, 20);
        assert_eq!(primera.window_samples, 3);
        let web = &primera.services[0];
        assert_eq!(web.state, "pending_cpu");
        assert_eq!(web.cpu_percent, None);
        assert_eq!(web.memory_bytes, Some(100));
        let db = &primera.services[1];
        assert_eq!(db.state, "absent");
        assert_eq!(db.cpu_percent, None);
        assert_eq!(db.memory_bytes, None);
        assert_eq!(db.history.len(), 1);
        assert_eq!(db.history[0].cpu_percent, None);
        let tarjeta = &primera.cards[0];
        assert_eq!(tarjeta.services_running, 1);
        assert_eq!(tarjeta.services_with_sample, 1);
        assert_eq!(tarjeta.services_with_cpu, 0);
        assert!(tarjeta.partial, "sin CPU aún, el agregado es parcial");
        assert_eq!(tarjeta.memory_bytes, Some(100));
        assert_eq!(primera.externals[0].memory_bytes, Some(50));
        // Lo parado no se mide.
        assert!(!medidor.pedidos().iter().any(|pedido| pedido.contains("db")));

        let segunda = siguiente(&mut suscripcion).await;
        let web = &segunda.services[0];
        assert_eq!(web.state, "valid");
        assert_eq!(web.cpu_percent, Some(100.0));
        assert_eq!(web.history.len(), 2);
        let tarjeta = &segunda.cards[0];
        assert!(!tarjeta.partial);
        assert_eq!(tarjeta.cpu_percent, Some(100.0));
        assert_eq!(tarjeta.memory_bytes, Some(120));
        assert_eq!(segunda.externals[0].cpu_percent, Some(50.0));
    }

    /// Sin suscriptores duerme y suelta la ventana; al volver,
    /// primera lectura inmediata con ventana vacía.
    #[tokio::test]
    async fn sin_suscriptores_duerme_y_al_volver_nace_vacio() {
        let medidor = Arc::new(FakeMedicion::new());
        medidor.poner(
            "contenedor-web.container",
            vec![muestra(1_000_000_000, 20_000_000_000, 100)],
        );
        let objetivos = Objetivos {
            tarjetas: vec![TarjetaObjetivo {
                id: "label:web".to_owned(),
                name: "web".to_owned(),
                service_ids: vec!["web.container".to_owned()],
            }],
            servicios: vec![objetivo(
                "web.container",
                Some("label:web"),
                EstadoObjetivo::EnMarcha,
            )],
            externos: Vec::new(),
            degradado: None,
        };
        let (colector, _cierre) = colector(medidor.clone(), objetivos);

        // Dormido de nacimiento: ninguna petición.
        assert!(medidor.pedidos().is_empty());

        let mut suscripcion = colector.suscribir();
        let primera = siguiente(&mut suscripcion).await;
        assert_eq!(primera.services[0].history.len(), 1);
        drop(suscripcion);

        esperar(|| colector.dormido(), "el colector duerme tras la gracia").await;
        let pedidos_al_dormir = medidor.pedidos().len();
        tokio::time::sleep(Duration::from_millis(80)).await;
        assert_eq!(
            medidor.pedidos().len(),
            pedidos_al_dormir,
            "dormido no salen peticiones"
        );

        let mut suscripcion = colector.suscribir();
        assert!(
            suscripcion.inicial.is_none(),
            "sin datos viejos como actuales"
        );
        let al_volver = siguiente(&mut suscripcion).await;
        assert_eq!(
            al_volver.services[0].history.len(),
            1,
            "la ventana nace vacía"
        );
        assert_eq!(al_volver.services[0].state, "pending_cpu");
    }

    /// La concurrencia de medición tiene tope demostrado con la
    /// puerta del doble, sin fiarlo al reloj.
    #[tokio::test]
    async fn la_concurrencia_de_medicion_tiene_tope() {
        let medidor = Arc::new(FakeMedicion::con_puerta());
        let mut servicios = Vec::new();
        for numero in 0..6 {
            let id = format!("s{numero}.container");
            medidor.poner(
                &format!("contenedor-{id}"),
                vec![muestra(1_000_000_000, 20_000_000_000, 100)],
            );
            servicios.push(objetivo(&id, Some("label:web"), EstadoObjetivo::EnMarcha));
        }
        let objetivos = Objetivos {
            tarjetas: vec![TarjetaObjetivo {
                id: "label:web".to_owned(),
                name: "web".to_owned(),
                service_ids: servicios
                    .iter()
                    .map(|servicio| servicio.id.clone())
                    .collect(),
            }],
            servicios,
            externos: Vec::new(),
            degradado: None,
        };
        let (colector, _cierre) = colector(medidor.clone(), objetivos);

        let mut suscripcion = colector.suscribir();
        esperar(
            || medidor.pedidos().len() == 4,
            "cuatro mediciones en curso",
        )
        .await;
        assert_eq!(medidor.max_en_curso(), 4);
        assert_eq!(medidor.en_curso(), 4);

        medidor.abrir_puerta(16);
        let instantanea = siguiente(&mut suscripcion).await;
        assert_eq!(instantanea.services.len(), 6);
        assert!(medidor.max_en_curso() <= 4);
    }

    /// Capa caída: degradado dicho, sin cifras y sin peticiones.
    /// Una medición que falla degrada su elemento y hace parcial
    /// su tarjeta sin tumbar a los demás.
    #[tokio::test]
    async fn el_degradado_se_dice_sin_cifras_inventadas() {
        let medidor = Arc::new(FakeMedicion::new());
        medidor.caer();
        let objetivos = Objetivos {
            tarjetas: vec![TarjetaObjetivo {
                id: "label:web".to_owned(),
                name: "web".to_owned(),
                service_ids: vec!["web.container".to_owned()],
            }],
            servicios: vec![objetivo(
                "web.container",
                Some("label:web"),
                EstadoObjetivo::Degradado("la capa de Podman no responde".to_owned()),
            )],
            externos: Vec::new(),
            degradado: Some("la capa de Podman no responde".to_owned()),
        };
        let (colector, _cierre) = colector(medidor.clone(), objetivos);

        let mut suscripcion = colector.suscribir();
        let instantanea = siguiente(&mut suscripcion).await;

        assert_eq!(instantanea.status, "degraded");
        assert_eq!(
            instantanea.message.as_deref(),
            Some("la capa de Podman no responde")
        );
        assert_eq!(instantanea.services[0].state, "degraded");
        assert_eq!(instantanea.services[0].memory_bytes, None);
        assert!(medidor.pedidos().is_empty(), "sin capa no se mide nada");
    }

    /// Una medición fallida no tumba el ciclo de los demás.
    #[tokio::test]
    async fn una_medicion_fallida_hace_parcial_su_tarjeta() {
        let medidor = Arc::new(FakeMedicion::new());
        medidor.poner(
            "contenedor-web.container",
            vec![muestra(1_000_000_000, 20_000_000_000, 100)],
        );
        medidor.fallar("contenedor-db.container");
        let objetivos = Objetivos {
            tarjetas: vec![TarjetaObjetivo {
                id: "label:web".to_owned(),
                name: "web".to_owned(),
                service_ids: vec!["web.container".to_owned(), "db.container".to_owned()],
            }],
            servicios: vec![
                objetivo("web.container", Some("label:web"), EstadoObjetivo::EnMarcha),
                objetivo("db.container", Some("label:web"), EstadoObjetivo::EnMarcha),
            ],
            externos: Vec::new(),
            degradado: None,
        };
        let (colector, _cierre) = colector(medidor, objetivos);

        let mut suscripcion = colector.suscribir();
        let instantanea = siguiente(&mut suscripcion).await;

        assert_eq!(instantanea.services[0].state, "pending_cpu");
        assert_eq!(instantanea.services[1].state, "degraded");
        let tarjeta = &instantanea.cards[0];
        assert_eq!(tarjeta.services_running, 2);
        assert_eq!(tarjeta.services_with_sample, 1);
        assert!(tarjeta.partial);
        assert_eq!(tarjeta.memory_bytes, Some(100));
    }

    /// La ventana se recorta a su tamaño y no crece sin fin.
    #[tokio::test]
    async fn la_ventana_se_recorta_a_su_tamano() {
        let medidor = Arc::new(FakeMedicion::new());
        medidor.poner(
            "contenedor-web.container",
            vec![muestra(1_000_000_000, 20_000_000_000, 100)],
        );
        let objetivos = Objetivos {
            tarjetas: vec![TarjetaObjetivo {
                id: "label:web".to_owned(),
                name: "web".to_owned(),
                service_ids: vec!["web.container".to_owned()],
            }],
            servicios: vec![objetivo(
                "web.container",
                Some("label:web"),
                EstadoObjetivo::EnMarcha,
            )],
            externos: Vec::new(),
            degradado: None,
        };
        let (colector, _cierre) = colector(medidor, objetivos);

        let mut suscripcion = colector.suscribir();
        let mut ultima = siguiente(&mut suscripcion).await;
        for _ in 0..4 {
            ultima = siguiente(&mut suscripcion).await;
        }
        assert_eq!(ultima.services[0].history.len(), 3);
        assert_eq!(ultima.cards[0].history.len(), 3);
    }
}

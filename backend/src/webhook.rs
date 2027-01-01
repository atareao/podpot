//! El webhook de fallida, recuperación, disponible y vuelta atrás.
//!
//! Sin URL efectiva no hay avisador y no sale ninguna
//! llamada: cero telemetría. La URL manda desde Ajustes,
//! con la variable del Quadlet como semilla heredada, y
//! guardar la reconstruye en caliente sin reiniciar. Con
//! URL, el fan-out compara la
//! instantánea del modelo entre avisos del vigilante y este
//! módulo decide qué transiciones avisan —a fallida y de
//! recuperación desde fallida, una vez cada una, nunca del
//! estado inicial— y las envía con plazo corto y un
//! reintento como mucho. El payload lleva tarjeta, servicio,
//! unidad, estados y hora; nunca logs, contenido, secretos
//! ni la URL, que puede llevar credencial.
//!
//! La foto anterior vive en memoria: reiniciar resiembra sin
//! avisar, que es el precio de no alertar del estado
//! inicial. El desenlace de cada aviso queda en el registro
//! de acciones, visible en últimas acciones.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::Serialize;

use crate::modelo::InstantaneaModelo;

/// El plazo de cada intento de envío.
const PLAZO: Duration = Duration::from_secs(5);

/// La pausa antes del único reintento.
const PAUSA_DE_REINTENTO: Duration = Duration::from_millis(500);

/// El estado conocido de un servicio gobernado.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EstadoConocido {
    card_id: String,
    card_name: String,
    unit: String,
    active_state: String,
}

/// La foto anterior contra la que se comparan transiciones.
///
/// Es un mapa por archivo de servicio —la identidad estable
/// del modelo— con el último estado activo conocido. Un
/// estado desconocido no lo mueve: la capa caída no fabrica
/// transiciones.
#[derive(Debug, Default)]
pub struct FotoAnterior {
    servicios: BTreeMap<String, EstadoConocido>,
}

/// Un aviso, tal y como viaja al receptor.
///
/// Las claves son exactamente las de su evento: un test
/// las fija para que ningún campo nuevo —logs, contenido,
/// la URL— entre en el payload sin decisión expresa.
/// Transición lleva estados; disponible lleva imagen
/// declarada y digest, y nunca los estados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EventoWebhook {
    /// `unit_failed`, `unit_recovered`,
    /// `update_available` o `update_rolled_back`.
    pub event: String,
    /// Identidad de la tarjeta del servicio.
    pub card_id: String,
    /// Nombre visible de la tarjeta.
    pub card_name: String,
    /// Archivo del servicio gobernado.
    pub service: String,
    /// Unidad systemd del servicio.
    pub unit: String,
    /// Estado activo anterior, en transiciones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_state: Option<String>,
    /// Estado activo nuevo, en transiciones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_state: Option<String>,
    /// Imagen declarada, en disponible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_image: Option<String>,
    /// Digest nuevo, en disponible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_digest: Option<String>,
    /// Señal que disparó la vuelta atrás automática.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    /// Digest de la candidata revertida, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_digest: Option<String>,
    /// La hora del aviso, en milisegundos.
    pub timestamp_ms: i64,
}

impl EventoWebhook {
    /// El aviso de actualización disponible de un servicio.
    pub fn disponible(
        card_id: String,
        card_name: String,
        service: String,
        unit: String,
        declared_image: Option<String>,
        remote_digest: String,
        timestamp_ms: i64,
    ) -> Self {
        Self {
            event: "update_available".to_owned(),
            card_id,
            card_name,
            service,
            unit,
            previous_state: None,
            new_state: None,
            declared_image,
            remote_digest: Some(remote_digest),
            signal: None,
            candidate_digest: None,
            timestamp_ms,
        }
    }
    /// El aviso de vuelta atrás automática de un servicio.
    #[allow(clippy::too_many_arguments)]
    pub fn vuelta_atras(
        card_id: String,
        card_name: String,
        service: String,
        unit: String,
        signal: String,
        declared_image: Option<String>,
        candidate_digest: Option<String>,
        timestamp_ms: i64,
    ) -> Self {
        Self {
            event: "update_rolled_back".to_owned(),
            card_id,
            card_name,
            service,
            unit,
            previous_state: None,
            new_state: None,
            declared_image,
            remote_digest: None,
            signal: Some(signal),
            candidate_digest,
            timestamp_ms,
        }
    }
}

impl FotoAnterior {
    /// Siembra la foto desde una instantánea sin avisar.
    ///
    /// Es el arranque con webhook: lo que ya estaba fallido
    /// no avisa, y su recuperación sí lo hará porque la foto
    /// lo conoce fallido.
    pub fn sembrar(instantanea: &InstantaneaModelo) -> Self {
        let mut foto = Self::default();
        foto.comparar(instantanea, 0);
        foto
    }

    /// Compara una instantánea con la foto y devuelve los
    /// avisos de las transiciones observadas.
    ///
    /// La foto se actualiza antes de devolver: aunque el
    /// envío falle después, la transición no se repite en la
    /// siguiente comparación. Un servicio nuevo se siembra
    /// en silencio, uno desaparecido sale de la foto y un
    /// estado desconocido conserva el anterior.
    pub fn comparar(
        &mut self,
        instantanea: &InstantaneaModelo,
        timestamp_ms: i64,
    ) -> Vec<EventoWebhook> {
        let mut eventos = Vec::new();
        let mut vistos = Vec::new();

        for servicio in &instantanea.services {
            vistos.push(servicio.id.clone());
            let Some(nuevo) = servicio.systemd.active_state.as_deref() else {
                continue;
            };
            let conocido = EstadoConocido {
                card_id: servicio.card_id.clone(),
                card_name: servicio.card_name.clone(),
                unit: servicio.systemd.expected_unit.clone(),
                active_state: nuevo.to_owned(),
            };
            if let Some(anterior) = self.servicios.get(&servicio.id) {
                let evento = if anterior.active_state != "failed" && nuevo == "failed" {
                    Some("unit_failed")
                } else if anterior.active_state == "failed" && nuevo != "failed" {
                    Some("unit_recovered")
                } else {
                    None
                };
                if let Some(evento) = evento {
                    eventos.push(EventoWebhook {
                        event: evento.to_owned(),
                        card_id: conocido.card_id.clone(),
                        card_name: conocido.card_name.clone(),
                        service: servicio.id.clone(),
                        unit: conocido.unit.clone(),
                        previous_state: Some(anterior.active_state.clone()),
                        new_state: Some(nuevo.to_owned()),
                        declared_image: None,
                        remote_digest: None,
                        signal: None,
                        candidate_digest: None,
                        timestamp_ms,
                    });
                }
            }
            self.servicios.insert(servicio.id.clone(), conocido);
        }

        self.servicios.retain(|id, _| vistos.contains(id));
        eventos
    }
}

/// El puerto de envío del webhook.
///
/// Es un trait para que las pruebas midan detección y
/// reintento con un doble sin red, y para que sin URL no
/// exista avisador que llamar: el estado lleva `None` y el
/// fan-out ni compara.
#[async_trait]
pub trait AvisadorWebhook: Send + Sync + fmt::Debug {
    /// Envía un aviso. El error es un motivo corto sin la
    /// URL: puede acabar en el registro.
    async fn enviar(&self, evento: &EventoWebhook) -> Result<(), String>;
}

/// El avisador vigente, reconstruible en caliente.
///
/// Ajustes manda sobre la URL y guardar no reinicia: el
/// avisador se sustituye aquí y el fan-out se entera por
/// el canal de actividad para sembrar la foto cuando
/// nace y soltarla cuando muere. Apagado es `None`: sin
/// avisador no se compara ni se llama, coste cero.
pub struct WebhookVivo {
    actual: RwLock<Option<Arc<dyn AvisadorWebhook>>>,
    activo: tokio::sync::watch::Sender<bool>,
}

impl fmt::Debug for WebhookVivo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookVivo")
            .field("activo", &self.activo())
            .finish()
    }
}

impl WebhookVivo {
    /// Nace con el avisador efectivo al arrancar, si hay.
    pub fn new(avisador: Option<Arc<dyn AvisadorWebhook>>) -> Self {
        let (activo, _) = tokio::sync::watch::channel(avisador.is_some());
        Self {
            actual: RwLock::new(avisador),
            activo,
        }
    }

    /// El avisador vigente, si el webhook está encendido.
    pub fn actual(&self) -> Option<Arc<dyn AvisadorWebhook>> {
        self.actual.read().expect("webhook vivo").clone()
    }

    /// Si hay avisador vigente.
    pub fn activo(&self) -> bool {
        self.actual.read().expect("webhook vivo").is_some()
    }

    /// Sustituye el avisador y avisa al fan-out.
    pub fn fijar(&self, avisador: Option<Arc<dyn AvisadorWebhook>>) {
        let encendido = avisador.is_some();
        *self.actual.write().expect("webhook vivo") = avisador;
        let _ = self.activo.send(encendido);
    }

    /// Suscripción a encendido y apagado, para el fan-out.
    pub fn suscribir(&self) -> tokio::sync::watch::Receiver<bool> {
        self.activo.subscribe()
    }
}

/// Envía con un reintento como mucho y registra el
/// desenlace.
///
/// El segundo fallo se registra y se acabó: sin bucle y sin
/// bloquear nada. La entrada en el registro de acciones
/// lleva actor `podpot` y objetivo el servicio; la URL
/// nunca entra.
pub async fn enviar_con_reintento(avisador: &dyn AvisadorWebhook, evento: &EventoWebhook) -> bool {
    let resultado = match avisador.enviar(evento).await {
        Ok(()) => Ok(()),
        Err(_) => {
            tokio::time::sleep(PAUSA_DE_REINTENTO).await;
            avisador.enviar(evento).await
        }
    };

    match resultado {
        Ok(()) => {
            crate::acciones::registrar("podpot", "webhook", &evento.service, "ok");
            true
        }
        Err(motivo) => {
            tracing::warn!(
                servicio = evento.service.as_str(),
                evento = evento.event.as_str(),
                motivo = motivo.as_str(),
                "el aviso de webhook no se pudo entregar tras el reintento"
            );
            crate::acciones::registrar("podpot", "webhook", &evento.service, "error");
            false
        }
    }
}

/// El avisador real: POST JSON a la URL configurada.
///
/// Reutiliza el cliente HTTP que ya trae OIDC; sin
/// dependencias nuevas. El plazo por intento es corto y la
/// respuesta de error del receptor cuenta como fallo, para
/// que el reintento la cubra igual que un fallo de red.
#[derive(Debug)]
pub struct WebhookHttp {
    url: String,
    cliente: reqwest::Client,
}

impl WebhookHttp {
    /// Construye el avisador para una URL ya validada por la
    /// configuración.
    pub fn new(url: String) -> Self {
        Self {
            url,
            cliente: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AvisadorWebhook for WebhookHttp {
    async fn enviar(&self, evento: &EventoWebhook) -> Result<(), String> {
        let respuesta = self
            .cliente
            .post(&self.url)
            .timeout(PLAZO)
            .json(evento)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    "el receptor no respondió en el plazo".to_owned()
                } else {
                    "no se pudo hablar con el receptor".to_owned()
                }
            })?;

        if respuesta.status().is_success() {
            Ok(())
        } else {
            Err(format!(
                "el receptor respondió {}",
                respuesta.status().as_u16()
            ))
        }
    }
}

/// La hora actual en milisegundos, para sellar el aviso.
pub fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|desde| desde.as_millis() as i64)
        .unwrap_or(0)
}

/// El doble de envío para pruebas: anota y falla a pedido.
///
/// Solo en tests y desarrollo debug, como el doble de
/// systemd: en release no compila.
#[cfg(any(test, debug_assertions))]
pub mod fake {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{AvisadorWebhook, EventoWebhook, async_trait};

    /// Un avisador que anota cada intento y puede fallar
    /// las primeras veces que se le pida.
    #[derive(Debug, Default)]
    pub struct FakeWebhook {
        intentos: Mutex<Vec<EventoWebhook>>,
        fallos_restantes: AtomicUsize,
    }

    impl FakeWebhook {
        /// Un doble que entrega siempre.
        pub fn new() -> Self {
            Self::default()
        }

        /// Un doble que falla los primeros `veces` intentos.
        pub fn que_falla(veces: usize) -> Self {
            Self {
                intentos: Mutex::new(Vec::new()),
                fallos_restantes: AtomicUsize::new(veces),
            }
        }

        /// Los intentos anotados, en orden.
        pub fn intentos(&self) -> Vec<EventoWebhook> {
            self.intentos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .clone()
        }
    }

    #[async_trait]
    impl AvisadorWebhook for FakeWebhook {
        async fn enviar(&self, evento: &EventoWebhook) -> Result<(), String> {
            self.intentos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .push(evento.clone());
            if self
                .fallos_restantes
                .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |restantes| {
                    restantes.checked_sub(1)
                })
                .is_ok()
            {
                Err("receptor de prueba caído".to_owned())
            } else {
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::FakeWebhook;
    use super::{EventoWebhook, FotoAnterior, enviar_con_reintento};
    use crate::modelo::InstantaneaModelo;

    /// Una instantánea mínima con un servicio en el estado
    /// dado: solo lo que el detector mira lleva valor.
    fn instantanea(estado: Option<&str>) -> InstantaneaModelo {
        use crate::modelo::{
            CambioPendiente, CapaArchivo, CapaPodman, CapaSystemd, Capas, SaludCapa, Servicio,
        };

        let capa_ok = || SaludCapa {
            status: "ok".to_owned(),
            message: None,
        };
        InstantaneaModelo {
            generated_at: 0,
            root: "/raiz".to_owned(),
            layers: Capas {
                files: capa_ok(),
                systemd: capa_ok(),
                podman: capa_ok(),
            },
            cards: Vec::new(),
            services: vec![Servicio {
                id: "web.container".to_owned(),
                name: "web".to_owned(),
                card_id: "label:web".to_owned(),
                card_name: "web".to_owned(),
                protected: false,
                state: "active".to_owned(),
                blocked: false,
                image: None,
                auto_update: None,
                auto_update_policy: Default::default(),
                update_available: false,
                update_reverted: false,
                rollback: crate::modelo::EstadoVueltaAtras::default(),
                observation: crate::modelo::EstadoObservacion::default(),
                log_driver: None,
                file: CapaArchivo {
                    file_name: "web.container".to_owned(),
                    path: "/raiz/web.container".to_owned(),
                    kind: "container".to_owned(),
                    valid: true,
                    errors: Vec::new(),
                    size: None,
                    modified_at: None,
                },
                systemd: CapaSystemd {
                    expected_unit: "web.service".to_owned(),
                    loaded: estado.map(|_| true),
                    active_state: estado.map(str::to_owned),
                    sub_state: None,
                    unit_file_state: None,
                    load_state: None,
                    origin_matches: estado.map(|_| true),
                    started_at: None,
                },
                podman: CapaPodman {
                    expected_name: None,
                    present: Some(true),
                    id: None,
                    name: None,
                    state: None,
                    image: None,
                    image_digest: None,
                },
                references: Vec::new(),
                dependencies: Vec::new(),
                pending_change: CambioPendiente {
                    status: "none".to_owned(),
                    affected_cards: Vec::new(),
                    affected_services: Vec::new(),
                },
                discrepancies: Vec::new(),
            }],
            resources: Vec::new(),
            externals: Vec::new(),
            unsupported_files: Vec::new(),
            discrepancies: Vec::new(),
            self_identity: crate::despliegue::IdentidadResuelta::solo_declarada(None),
        }
    }

    #[test]
    fn fallida_y_recuperacion_avisan_una_vez() {
        let mut foto = FotoAnterior::sembrar(&instantanea(Some("active")));

        let eventos = foto.comparar(&instantanea(Some("failed")), 1000);
        assert_eq!(eventos.len(), 1);
        assert_eq!(eventos[0].event, "unit_failed");
        assert_eq!(eventos[0].card_id, "label:web");
        assert_eq!(eventos[0].service, "web.container");
        assert_eq!(eventos[0].unit, "web.service");
        assert_eq!(eventos[0].previous_state.as_deref(), Some("active"));
        assert_eq!(eventos[0].new_state.as_deref(), Some("failed"));
        assert_eq!(eventos[0].timestamp_ms, 1000);

        // Seguir fallida no repite el aviso.
        assert!(foto.comparar(&instantanea(Some("failed")), 2000).is_empty());

        let eventos = foto.comparar(&instantanea(Some("active")), 3000);
        assert_eq!(eventos.len(), 1);
        assert_eq!(eventos[0].event, "unit_recovered");
        assert_eq!(eventos[0].previous_state.as_deref(), Some("failed"));
    }

    #[test]
    fn el_estado_inicial_fallido_no_avisa_y_su_recuperacion_si() {
        let mut foto = FotoAnterior::sembrar(&instantanea(Some("failed")));

        assert!(foto.comparar(&instantanea(Some("failed")), 1000).is_empty());
        let eventos = foto.comparar(&instantanea(Some("inactive")), 2000);
        assert_eq!(eventos.len(), 1);
        assert_eq!(eventos[0].event, "unit_recovered");
    }

    #[test]
    fn un_reinicio_rutinario_no_avisa() {
        let mut foto = FotoAnterior::sembrar(&instantanea(Some("active")));

        assert!(
            foto.comparar(&instantanea(Some("deactivating")), 1000)
                .is_empty()
        );
        assert!(
            foto.comparar(&instantanea(Some("activating")), 2000)
                .is_empty()
        );
        assert!(foto.comparar(&instantanea(Some("active")), 3000).is_empty());
    }

    #[test]
    fn el_estado_desconocido_no_fabrica_transiciones() {
        let mut foto = FotoAnterior::sembrar(&instantanea(Some("failed")));

        assert!(foto.comparar(&instantanea(None), 1000).is_empty());
        let eventos = foto.comparar(&instantanea(Some("active")), 2000);
        assert_eq!(eventos.len(), 1);
        assert_eq!(eventos[0].event, "unit_recovered");
    }

    #[test]
    fn el_payload_lleva_exactamente_sus_claves() {
        let evento = EventoWebhook {
            event: "unit_failed".to_owned(),
            card_id: "label:web".to_owned(),
            card_name: "web".to_owned(),
            service: "web.container".to_owned(),
            unit: "web.service".to_owned(),
            previous_state: Some("active".to_owned()),
            new_state: Some("failed".to_owned()),
            declared_image: None,
            remote_digest: None,
            signal: None,
            candidate_digest: None,
            timestamp_ms: 1000,
        };
        let valor = serde_json::to_value(&evento).expect("el evento serializa");
        let claves: Vec<&str> = valor
            .as_object()
            .expect("el payload es un objeto")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            claves,
            [
                "card_id",
                "card_name",
                "event",
                "new_state",
                "previous_state",
                "service",
                "timestamp_ms",
                "unit"
            ]
        );
    }

    #[test]
    fn el_payload_de_disponible_lleva_exactamente_sus_claves() {
        let evento = EventoWebhook::disponible(
            "label:web".to_owned(),
            "web".to_owned(),
            "web.container".to_owned(),
            "web.service".to_owned(),
            Some("docker.io/library/nginx:latest".to_owned()),
            "sha256:nuevo".to_owned(),
            1000,
        );
        let valor = serde_json::to_value(&evento).expect("serializa");
        let claves: Vec<&str> = valor
            .as_object()
            .expect("objeto")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            claves,
            [
                "card_id",
                "card_name",
                "declared_image",
                "event",
                "remote_digest",
                "service",
                "timestamp_ms",
                "unit"
            ]
        );
        assert_eq!(valor["event"], "update_available");
    }

    #[test]
    fn el_payload_de_vuelta_lleva_exactamente_sus_claves() {
        let evento = EventoWebhook::vuelta_atras(
            "label:web".to_owned(),
            "web".to_owned(),
            "web.container".to_owned(),
            "web.service".to_owned(),
            "unit_failed".to_owned(),
            Some("docker.io/library/nginx:latest".to_owned()),
            Some("sha256:candidata".to_owned()),
            1000,
        );
        let valor = serde_json::to_value(&evento).expect("serializa");
        let claves: Vec<&str> = valor
            .as_object()
            .expect("objeto")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            claves,
            [
                "candidate_digest",
                "card_id",
                "card_name",
                "declared_image",
                "event",
                "service",
                "signal",
                "timestamp_ms",
                "unit"
            ]
        );
        assert_eq!(valor["event"], "update_rolled_back");
    }

    #[tokio::test]
    async fn un_fallo_se_reintenta_una_vez_y_el_segundo_se_registra() {
        let evento = EventoWebhook {
            event: "unit_failed".to_owned(),
            card_id: "label:web".to_owned(),
            card_name: "web".to_owned(),
            service: "web-reintento.container".to_owned(),
            unit: "web-reintento.service".to_owned(),
            previous_state: Some("active".to_owned()),
            new_state: Some("failed".to_owned()),
            declared_image: None,
            remote_digest: None,
            signal: None,
            candidate_digest: None,
            timestamp_ms: 1000,
        };

        // Falla una vez y el reintento entrega: dos intentos.
        let doble = FakeWebhook::que_falla(1);
        enviar_con_reintento(&doble, &evento).await;
        assert_eq!(doble.intentos().len(), 2);

        // Caído del todo: dos intentos y ni uno más, sin bucle.
        let doble = FakeWebhook::que_falla(10);
        enviar_con_reintento(&doble, &evento).await;
        assert_eq!(doble.intentos().len(), 2);

        // El desenlace queda en la ventana de últimas acciones.
        let ventana = crate::acciones::ventana();
        assert!(
            ventana.iter().any(|entrada| {
                entrada.action == "webhook"
                    && entrada.target == "web-reintento.container"
                    && entrada.result == "error"
            }),
            "el fallo del aviso tiene que quedar registrado"
        );
    }
}

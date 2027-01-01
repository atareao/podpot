//! El estado compartido que se inyecta en los manejadores.
//!
//! Seis piezas y todas se clonan en cada petición —es lo que hace axum con el
//! estado—, así que ninguna copia nada gordo: la configuración va detrás de un
//! `Arc` porque no cambia desde el arranque, el cliente de systemd, el progreso
//! de los trabajos y la
//! fuente de registros van detrás de un `Arc<dyn …>` porque son objetos que guardan
//! su propia conexión —o su propio canal—, y los canales son clones de
//! manejadores de tokio, que por dentro son un `Arc`.

use std::net::SocketAddr;
use std::sync::Arc;

use tokio::sync::{Notify, broadcast, watch};

use crate::ajustes::{AjustesEnCasa, EstadoActualizaciones};
use crate::api::terminal::RegistroSesionesTerminal;
use crate::auth::AuthState;
use crate::comprobacion::{ClienteRegistro, ComprobadorRegistro};
use crate::config::Config;
use crate::consumo::{ColectorConsumo, ObjetivosDelModelo};
use crate::despliegue::IdentidadResuelta;
use crate::editor::generador::ValidadorQuadlet;
use crate::periodica::Planificador;
use crate::podman::{
    BorradorPodman, DescargadorPodman, FuenteInventario, InspectorPodman, MedidorPodman,
    ReetiquetadorPodman, TerminalPodman,
};
use crate::registros::HubDeRegistros;
use crate::systemd::SystemdClient;
use crate::trabajos::RegistroTrabajos;
use crate::webhook::{AvisadorWebhook, WebhookHttp, WebhookVivo};

/// Cuántos avisos caben en el canal del modelo antes de perder el más viejo.
///
/// Perder uno no rompe nada —cada aviso reconstruye la instantánea
/// **completa**, así que el siguiente la pone al día—, pero la
/// capacidad no puede ser cero: con cero no habría avisos y el panel
/// se quedaría congelado sin que nada lo delatara.
pub const CAPACIDAD_DE_EVENTOS: usize = 32;

/// Lo que cada manejador recibe del servidor.
#[derive(Debug, Clone)]
pub struct AppState {
    /// La configuración ya resuelta al arrancar.
    ///
    /// No se vuelve a leer del entorno en ninguna petición: lo que el proceso
    /// decidió al arrancar es lo que vale, y la ruta de salud publica justo eso.
    pub config: Arc<Config>,
    /// El cliente de systemd: el real, o el doble si la configuración lo pidió.
    pub systemd: Arc<dyn SystemdClient>,
    /// El registro de trabajos de acción, en memoria acotada.
    ///
    /// Concreto y compartido: la ventana de recientes, la
    /// serialización por claves y el canal de cambios viven en
    /// él; reiniciar el proceso lo pierde entero, dicho en la API.
    pub trabajos: Arc<RegistroTrabajos>,
    /// El hub de logs por tarjeta sobre journald.
    ///
    /// Concreto y compartido: un lector por tarjeta, anillo acotado y
    /// apagado sin suscriptores viven en él; la fuente de journal
    /// —real o doble— entra al construirlo.
    pub registros: Arc<HubDeRegistros>,
    /// El inventario de Podman: la capa de realidad del modelo.
    ///
    /// Detrás de un `Arc<dyn …>` como los registros: en producción el
    /// cliente por socket y en pruebas el doble, para que el modelo
    /// se construya entero sin un Podman en pie.
    pub inventario: Arc<dyn FuenteInventario>,
    /// El borrador de objeto real de Podman, puerto separado del
    /// inventario: la foto no muta nada y borrar un volumen, una red
    /// o una imagen pasa solo por aquí, sin forzado.
    pub borrado_podman: Arc<dyn BorradorPodman>,
    /// El descargador de imágenes de registro de Podman, puerto
    /// separado del inventario y del borrador: Update descarga por
    /// aquí, sin credenciales del Quadlet y con progreso acotado.
    pub descarga_podman: Arc<dyn DescargadorPodman>,
    /// El reetiquetador de imágenes de Podman, puerto separado:
    /// la vuelta atrás manual y el descarte ponen la referencia
    /// declarada sobre la anterior o la candidata por aquí, sin
    /// editar el Quadlet ni descargar nada.
    pub reetiquetado_podman: Arc<dyn ReetiquetadorPodman>,
    /// El inspector acotado del contenedor observado, puerto
    /// separado: solo la vigilancia de vuelta automática lo
    /// llama, y solo dentro de ventana.
    pub inspector_podman: Arc<dyn InspectorPodman>,
    /// Despertador de la vigilancia: avisos del vigilante
    /// systemd y armados la despiertan; sin ventana duerme.
    pub despertar_vigilancia: Arc<Notify>,
    /// El puerto de validación con el generador Quadlet.
    ///
    /// Detrás de un `Arc<dyn …>` como los demás puertos: en
    /// producción el binario generador por CLI y en pruebas el doble,
    /// para que guardar se mida sin un Podman en la máquina que
    /// compila. Sin generador alcanzable es un estado declarado del
    /// puerto, no un arranque imposible.
    pub generador: Arc<dyn ValidadorQuadlet>,
    /// Avisos de que el modelo debe reconstruirse.
    ///
    /// Lo disparan el fan-out al oír a systemd y las mutaciones
    /// conocidas de podpot tras actuar o escribir. No lleva datos:
    /// quien escucha reconstruye la instantánea entera, así ningún
    /// estado incremental puede divergir de las tres capas.
    pub avisos_modelo: broadcast::Sender<()>,
    /// El cierre del proceso: cuando vale `true`, el servidor se está apagando.
    ///
    /// Es un `watch` —un valor que se puede leer muchas veces y del que se
    /// suscriben tantos receptores como haga falta— porque el cierre no es un
    /// mensaje que se consume: es un estado que hay que poder mirar en cualquier
    /// momento. Los flujos SSE lo esperan para terminar y no dejar colgado el
    /// apagado ordenado, que espera a las conexiones en curso.
    pub apagado: watch::Receiver<bool>,
    /// El estado de la autenticación: `None` cuando no se monta ninguna capa.
    ///
    /// Es `Some` **sólo** en modo `Oidc`, y por eso es un `Option` y no un campo
    /// vacío: el modo se lee en el tipo, y quien tenga un [`AuthState`] en la
    /// mano sabe que hay autenticación sin consultar la configuración. Lo deriva
    /// [`AppState::new`] de la configuración ya resuelta.
    pub auth: Option<AuthState>,
    /// El colector de consumo que duerme si nadie mira.
    ///
    /// Concreto y compartido: suscribirse a su canal es lo que
    /// despierta el muestreo y soltar la suscripción lo que,
    /// tras la gracia, lo duerme y suelta la ventana. Nace
    /// dormido en cada arranque, sin ventana que enseñar.
    pub consumo: Arc<ColectorConsumo>,
    /// El puerto de terminal dentro del contenedor.
    ///
    /// Detrás de un `Arc<dyn …>` como los demás puertos:
    /// en producción el cliente exec por el socket y en
    /// pruebas el doble con eco. El registro de sesiones
    /// vivas vive en la API, no aquí: el puerto solo sabe
    /// abrir.
    pub terminal_podman: Arc<dyn TerminalPodman>,
    /// Las terminales vivas: una por servicio y cuatro en
    /// total, con el hueco reservado antes de crear el
    /// exec. Nace vacío en cada arranque, con las
    /// sesiones que lo llenarían muertas con el proceso
    /// anterior.
    pub sesiones_terminal: RegistroSesionesTerminal,
    /// Ajustes vivos guardados en HOME.
    ///
    /// La foto se aplica en caliente al guardar; la
    /// configuración de arranque no se relee.
    pub ajustes: Arc<AjustesEnCasa>,
    /// Estado persistente de actualizaciones, sin base
    /// de datos y separado de las preferencias.
    pub estado_actualizaciones: Arc<EstadoActualizaciones>,
    /// El avisador del webhook vigente.
    ///
    /// Reconstruible en caliente desde Ajustes: sin URL
    /// efectiva no hay avisador y el fan-out ni compara.
    pub webhook: Arc<WebhookVivo>,
    /// El comprobador de registro sin descargar.
    ///
    /// Puerto separado: en producción el cliente v2
    /// directo y en pruebas el doble, para que ninguna
    /// prueba salga a la red.
    pub comprobador: Arc<dyn ComprobadorRegistro>,
    /// El planificador de la comprobación periódica:
    /// próxima debida y zona; la tarea la arranca el
    /// binario, no esta composición.
    pub periodica: Arc<Planificador>,
    /// La última identidad propia resuelta contra una foto.
    ///
    /// Cada construcción del modelo la recuerda para las
    /// guardas que no construyen foto —abrir el editor,
    /// últimas acciones—. Nace solo con lo declarado: sin
    /// foto todavía no hay detección que valga.
    pub identidad_resuelta: Arc<std::sync::RwLock<IdentidadResuelta>>,
}

impl AppState {
    /// Compone el estado con las piezas ya construidas.
    ///
    /// No construye ninguna: quien arranca decide de dónde sale cada una —el
    /// `DbusSystemdClient` contra el bus de usuario, o el doble de desarrollo; la
    /// fuente de registros contra el socket de Podman, o el doble de las pruebas—
    /// y el estado se queda con la que le den. Así no hay dos sitios que sepan
    /// leer el entorno, ni una decisión que sólo se pueda tomar con el proceso
    /// entero.
    ///
    /// Los canales entran hechos por la misma razón: sus extremos «de escritura»
    /// —el emisor de avisos y el disparador del cierre— tienen que quedarse fuera
    /// del estado, en quien arranca, y un canal se construye con sus dos mitades a
    /// la vez.
    ///
    /// La autenticación **no** entra por parámetro: se deriva de la configuración
    /// —es lo que hace que el modo se lea en un solo sitio— y sólo existe en modo
    /// `Oidc`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        config: Config,
        systemd: Arc<dyn SystemdClient>,
        trabajos: Arc<RegistroTrabajos>,
        registros: Arc<HubDeRegistros>,
        inventario: Arc<dyn FuenteInventario>,
        borrado_podman: Arc<dyn BorradorPodman>,
        descarga_podman: Arc<dyn DescargadorPodman>,
        reetiquetado_podman: Arc<dyn ReetiquetadorPodman>,
        inspector_podman: Arc<dyn InspectorPodman>,
        medidor_podman: Arc<dyn MedidorPodman>,
        terminal_podman: Arc<dyn TerminalPodman>,
        generador: Arc<dyn ValidadorQuadlet>,
        avisos_modelo: broadcast::Sender<()>,
        apagado: watch::Receiver<bool>,
    ) -> Self {
        let identidad_resuelta = Arc::new(std::sync::RwLock::new(
            IdentidadResuelta::solo_declarada(config.identidad_propia.as_ref()),
        ));
        let config = Arc::new(config);
        // El colector deriva sus objetivos de la misma
        // instantánea que enseña el panel, con las piezas del
        // estado: no nace un segundo modelo para medir.
        let consumo = Arc::new(ColectorConsumo::new(
            medidor_podman,
            Arc::new(ObjetivosDelModelo::new(
                config.clone(),
                systemd.clone(),
                inventario.clone(),
            )),
            apagado.clone(),
        ));
        let auth = AuthState::from_config(&config);
        let ajustes = Arc::new(AjustesEnCasa::cargar(
            config.settings_path.clone(),
            config.webhook_url.clone(),
            config.settings_path_warnings.clone(),
        ));
        let estado_actualizaciones = Arc::new(EstadoActualizaciones::cargar(
            config.update_state_path.clone(),
        ));
        let webhook =
            Arc::new(WebhookVivo::new(ajustes.webhook_efectivo().map(|url| {
                Arc::new(WebhookHttp::new(url)) as Arc<dyn AvisadorWebhook>
            })));

        Self {
            config,
            systemd,
            trabajos,
            registros,
            inventario,
            borrado_podman,
            descarga_podman,
            reetiquetado_podman,
            inspector_podman,
            despertar_vigilancia: Arc::new(Notify::new()),
            generador,
            terminal_podman,
            sesiones_terminal: RegistroSesionesTerminal::new(),
            avisos_modelo,
            apagado,
            auth,
            consumo,
            ajustes,
            estado_actualizaciones,
            webhook,
            comprobador: Arc::new(ClienteRegistro::new()),
            periodica: Arc::new(Planificador::new()),
            identidad_resuelta,
        }
    }

    /// Reconstruye el avisador desde Ajustes, sin reiniciar.
    pub fn reconstruir_webhook(&self) {
        self.webhook.fijar(
            self.ajustes
                .webhook_efectivo()
                .map(|url| Arc::new(WebhookHttp::new(url)) as Arc<dyn AvisadorWebhook>),
        );
    }

    /// Recuerda la identidad resuelta por la última foto.
    pub fn recordar_identidad(&self, identidad: IdentidadResuelta) {
        *self
            .identidad_resuelta
            .write()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = identidad;
    }

    /// La última identidad resuelta, o solo la declarada si
    /// aún no se construyó ninguna foto.
    pub fn identidad_actual(&self) -> IdentidadResuelta {
        self.identidad_resuelta
            .read()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }

    /// La dirección en la que escucha el proceso.
    pub fn bind_address(&self) -> SocketAddr {
        self.config.bind_address
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::test_support::entorno;
    use crate::trabajos::{ElementoTrabajo, NuevoTrabajo};

    /// El estado lleva el registro de trabajos: quien se suscribe
    /// a él recibe el trabajo que nazca, con su estado entero.
    #[tokio::test]
    async fn el_estado_lleva_el_registro_de_trabajos() {
        let entorno = entorno().await;
        let mut suscriptor = entorno.state().trabajos.observar();

        let nacido = entorno.state().trabajos.crear(
            NuevoTrabajo {
                kind: "restart".to_owned(),
                actor: "sin-sesion".to_owned(),
                target_type: "card".to_owned(),
                target_id: "label:web".to_owned(),
                card_ids: vec!["label:web".to_owned()],
                claves: vec!["label:web".to_owned()],
                elementos: vec![ElementoTrabajo::pendiente("web.container", "web.service")],
            },
            |control| {
                Box::pin(async move {
                    let mut resultado = ElementoTrabajo::pendiente("web.container", "web.service");
                    resultado.status = "ok".to_owned();
                    control.elemento_terminado(resultado);
                })
            },
        );

        let recibido = tokio::time::timeout(Duration::from_secs(1), suscriptor.recv())
            .await
            .expect("el cambio tiene que llegar antes del plazo")
            .expect("el canal sigue vivo mientras el estado exista");
        assert_eq!(recibido.id, nacido.id);
    }
}

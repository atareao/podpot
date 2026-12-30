//! La terminal de un servicio: WebSocket tras la cerradura.
//!
//! `GET /api/v1/model/entities/{file}/terminal/stream` abre
//! una shell dentro del contenedor en marcha que el modelo
//! resuelve, nunca en el anfitrión y nunca en un externo.
//! Gate, Host, Origin y reautenticación reciente se juzgan
//! antes de aceptar el upgrade y antes de crear exec
//! alguno; la sesión se abre entera —sondas de shell y exec
//! arrancado— antes de aceptar, así el sin shell y el
//! parado contestan en la envoltura habitual donde el panel
//! puede enseñarlos, y el diagnóstico
//! `POST …/terminal/check` repite las comprobaciones sin
//! abrir ni registrar para que el navegador, que no ve
//! el cuerpo del rechazo del upgrade, enseñe el motivo
//! exacto. Si el upgrade no se completa, la
//! sesión abierta se suelta y su cierre la mata: no queda
//! shell huérfana esperando a nadie.
//!
//! Protocolo: binario es la tty tal cual en ambas
//! direcciones; texto JSON es control —redimensionado del
//! cliente y eventos `ready` y `closed` del servidor—.
//! Nada de lo tecleado ni de la salida se registra: la
//! apertura y los rechazos van al registro de acciones con
//! actor, servicio y resultado, y ahí se acaba.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Extension, Path, Query, State};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};

use crate::api::modelo::construir;
use crate::api::registrar_accion;
use crate::api::response::ApiResponse;
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::error::AppError;
use crate::podman::{ErrorTerminal, SesionTerminal, TamanoTerminal};
use crate::state::AppState;
use crate::systemd::SystemdError;

/// Cuántas terminales pueden estar abiertas a la vez.
const MAXIMO_DE_SESIONES: usize = 4;

/// El mensaje más grande que el cliente puede mandar:
/// entrada de tty o control, 64 KiB sobran para teclear y
/// acotan lo que una pestaña puede hacer leer al proceso.
const MENSAJE_MAXIMO: usize = 64 * 1024;

/// El registro de sesiones vivas: una por servicio y
/// cuatro en total.
///
/// El hueco se reserva antes de crear el exec —dos
/// aperturas simultáneas se resuelven en la reserva, no
/// tras crear dos sesiones— y la guarda lo libera al caer,
/// también cuando la apertura falla o el upgrade no se
/// completa. Vive en el estado: cada proceso tiene el suyo
/// y reiniciar lo vacía con las sesiones que lo llenaban.
#[derive(Debug, Clone, Default)]
pub struct RegistroSesionesTerminal {
    /// Archivos de servicio con terminal reservada o viva.
    interior: Arc<Mutex<HashSet<String>>>,
}

/// Por qué no se pudo reservar el hueco.
enum ErrorReserva {
    /// Ese servicio ya tiene terminal.
    YaAbierta,
    /// Ya hay cuatro terminales.
    Limite,
}

/// La guarda del hueco: al caer, el servicio queda libre.
struct ReservaTerminal {
    /// El registro dueño.
    registro: RegistroSesionesTerminal,
    /// El archivo de servicio reservado.
    archivo: String,
}

impl RegistroSesionesTerminal {
    /// Un registro vacío, como al arrancar el proceso.
    pub fn new() -> Self {
        Self::default()
    }

    /// Mira si habría hueco, sin reservarlo: el
    /// diagnóstico dice el límite sin tocar el registro.
    fn comprobar(&self, archivo: &str) -> Result<(), ErrorReserva> {
        let vivas = self
            .interior
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        if vivas.contains(archivo) {
            return Err(ErrorReserva::YaAbierta);
        }
        if vivas.len() >= MAXIMO_DE_SESIONES {
            return Err(ErrorReserva::Limite);
        }
        Ok(())
    }

    /// Reserva el hueco de un servicio o dice por qué no.
    fn reservar(&self, archivo: &str) -> Result<ReservaTerminal, ErrorReserva> {
        let mut vivas = self
            .interior
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        if vivas.contains(archivo) {
            return Err(ErrorReserva::YaAbierta);
        }
        if vivas.len() >= MAXIMO_DE_SESIONES {
            return Err(ErrorReserva::Limite);
        }
        vivas.insert(archivo.to_owned());
        Ok(ReservaTerminal {
            registro: self.clone(),
            archivo: archivo.to_owned(),
        })
    }
}

impl Drop for ReservaTerminal {
    fn drop(&mut self) {
        self.registro
            .interior
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .remove(&self.archivo);
    }
}

/// El tamaño inicial que el cliente declara al abrir.
///
/// Sin declarar, el defecto dicho de 80 por 24; fuera de
/// cota, `400` antes de resolver nada. El redimensionado
/// corrige después con el tamaño real del panel.
#[derive(Debug, Deserialize)]
pub struct TamanoQuery {
    /// Columnas iniciales.
    cols: Option<u16>,
    /// Filas iniciales.
    rows: Option<u16>,
}

impl TamanoQuery {
    /// El tamaño válido o el rechazo dicho.
    fn tamano(&self) -> Result<TamanoTerminal, AppError> {
        let defecto = TamanoTerminal::default();
        TamanoTerminal::nuevo(
            self.cols.unwrap_or(defecto.columnas),
            self.rows.unwrap_or(defecto.filas),
        )
        .ok_or_else(|| {
            AppError::BadRequest(format!(
                "el tamaño de terminal tiene que estar entre {} y {} columnas y {} y {} filas",
                TamanoTerminal::COLUMNAS.start(),
                TamanoTerminal::COLUMNAS.end(),
                TamanoTerminal::FILAS.start(),
                TamanoTerminal::FILAS.end()
            ))
        })
    }
}

/// El contenedor al que entraría la terminal de un
/// servicio, resuelto contra el modelo, o el rechazo
/// dicho. Compartido por la apertura y el diagnóstico:
/// mismas comprobaciones, mismo orden y mismos códigos.
/// `registrar` distingue el intento de apertura —que
/// queda en el registro— del diagnóstico, que no deja
/// rastro porque el intento ya se registró.
async fn resolver_contenedor(
    state: &AppState,
    archivo: &str,
    identidad: Option<&SessionIdentity>,
    registrar: bool,
) -> Result<String, AppError> {
    let instantanea = construir(state).await;
    let Some(servicio) = instantanea
        .services
        .iter()
        .find(|servicio| servicio.id == archivo)
    else {
        // Desconocido o no servicio —recurso, externo o
        // archivo no gobernado—: no hay terminal que abrir
        // y no se registra el sondeo.
        return Err(SystemdError::UnitNotFound {
            unit: archivo.to_owned(),
        }
        .into());
    };

    if servicio.protected {
        // La propia: esa shell correría junto al socket, el
        // bus y los secretos.
        if registrar {
            registrar_accion(identidad, "terminal", archivo, "protected");
        }
        return Err(AppError::ProtectedUnit(
            "la terminal de la tarjeta propia está bloqueada: esa shell correría junto al socket, el bus y los secretos"
                .to_owned(),
        ));
    }

    if instantanea.layers.podman.status != "ok" {
        return Err(AppError::TerminalUnavailable(
            "la capa de Podman está degradada y no se sabe si el contenedor corre".to_owned(),
        ));
    }

    // Manda el contenedor real resuelto por el modelo: en
    // marcha, con identificador, archivo válido y sin
    // bloqueo por discrepancia. La unidad puede estar
    // inactiva si el contenedor corre; la realidad manda.
    match (
        servicio.file.valid,
        servicio.blocked,
        servicio.podman.present,
        servicio.podman.state.as_deref(),
        servicio.podman.id.as_deref(),
    ) {
        (true, false, Some(true), Some("running"), Some(id)) => Ok(id.to_owned()),
        _ => {
            if registrar {
                registrar_accion(identidad, "terminal", archivo, "not_running");
            }
            Err(AppError::TerminalNotRunning(format!(
                "el servicio {} no tiene un contenedor en marcha al que entrar",
                servicio.name
            )))
        }
    }
}

/// El rechazo de límites, dicho igual al reservar y al
/// diagnosticar; registrarlo es cosa de la apertura.
fn error_de_reserva(error: ErrorReserva) -> AppError {
    match error {
        ErrorReserva::YaAbierta => {
            AppError::TerminalAlreadyOpen("ese servicio ya tiene una terminal abierta".to_owned())
        }
        ErrorReserva::Limite => AppError::TerminalLimit(format!(
            "ya hay {MAXIMO_DE_SESIONES} terminales abiertas: cierra una antes de abrir otra"
        )),
    }
}

/// El resultado que el registro guarda de un rechazo de
/// límites.
fn resultado_de_reserva(error: &ErrorReserva) -> &'static str {
    match error {
        ErrorReserva::YaAbierta => "already_open",
        ErrorReserva::Limite => "limit",
    }
}

/// El rechazo de la sonda o la apertura, dicho igual en
/// ambas; registrarlo es cosa de la apertura.
fn error_de_apertura(error: ErrorTerminal) -> AppError {
    match error {
        ErrorTerminal::SinShell => AppError::TerminalNoShell(
            "el contenedor no tiene ninguna shell de la lista (/bin/bash, /bin/sh, /bin/ash): no se inventa una"
                .to_owned(),
        ),
        ErrorTerminal::ContenedorParado => AppError::TerminalNotRunning(
            "el contenedor dejó de estar en marcha antes de abrir la terminal".to_owned(),
        ),
        ErrorTerminal::NoDisponible(causa) => {
            tracing::warn!(causa = %causa, "la terminal no se pudo abrir");
            AppError::TerminalUnavailable(
                "la terminal no está disponible: Podman no contestó como se esperaba".to_owned(),
            )
        }
    }
}

/// El resultado que el registro guarda de un rechazo de
/// sonda o apertura, si se registra: el no disponible no
/// se registra, como antes.
fn resultado_de_apertura(error: &ErrorTerminal) -> Option<&'static str> {
    match error {
        ErrorTerminal::SinShell => Some("no_shell"),
        ErrorTerminal::ContenedorParado => Some("not_running"),
        ErrorTerminal::NoDisponible(_) => None,
    }
}

/// Lo que el diagnóstico contesta cuando abriría: la
/// shell que la sonda encontró, sin sesión abierta.
#[derive(Debug, Serialize)]
pub struct DiagnosticoTerminal {
    /// La primera shell de la lista que existe.
    pub shell: String,
}

/// `POST /api/v1/model/entities/{file}/terminal/check`.
///
/// El diagnóstico legible de un rechazo: un WebSocket de
/// navegador no expone el cuerpo de la respuesta previa
/// al upgrade, así que el panel pregunta aquí por qué no
/// se pudo abrir y enseña el motivo exacto. Repite las
/// comprobaciones de la apertura en el mismo orden
/// —reautenticación, modelo, límites mirados sin
/// reservar y shell probada— sin reservar hueco, sin
/// abrir sesión y sin registrar: el intento de apertura
/// ya quedó registrado una sola vez.
pub async fn check(
    State(state): State<AppState>,
    Path(archivo): Path<String>,
    identidad: Option<Extension<SessionIdentity>>,
) -> Result<ApiResponse<DiagnosticoTerminal>, AppError> {
    let identidad = identidad.map(|Extension(identidad)| identidad);
    exigir_autenticacion_reciente(identidad.as_ref())?;
    let contenedor = resolver_contenedor(&state, &archivo, identidad.as_ref(), false).await?;
    state
        .sesiones_terminal
        .comprobar(&archivo)
        .map_err(error_de_reserva)?;
    let shell = state
        .terminal_podman
        .comprobar_shell(&contenedor)
        .await
        .map_err(error_de_apertura)?;
    Ok(ApiResponse::new(DiagnosticoTerminal { shell }))
}

/// `GET /api/v1/model/entities/{file}/terminal/stream`.
///
/// El orden de las guardas es el contrato: tamaño,
/// reautenticación, modelo, reserva y apertura, y solo
/// entonces el upgrade. Cada rechazo anterior contesta en
/// la envoltura habitual sin crear exec, y los que son de
/// la casa —propia, parado, sin shell, límites— quedan en
/// el registro de acciones sin contenido.
pub async fn stream(
    State(state): State<AppState>,
    Path(archivo): Path<String>,
    Query(consulta): Query<TamanoQuery>,
    identidad: Option<Extension<SessionIdentity>>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, AppError> {
    let tamano = consulta.tamano()?;
    let identidad = identidad.map(|Extension(identidad)| identidad);

    // Reautenticación antes de resolver el modelo y antes
    // de crear exec alguno. Sin sesión en loopback pasa,
    // como en el resto de acciones delicadas.
    exigir_autenticacion_reciente(identidad.as_ref())?;

    let contenedor = resolver_contenedor(&state, &archivo, identidad.as_ref(), true).await?;

    let reserva = match state.sesiones_terminal.reservar(&archivo) {
        Ok(reserva) => reserva,
        Err(error) => {
            registrar_accion(
                identidad.as_ref(),
                "terminal",
                &archivo,
                resultado_de_reserva(&error),
            );
            return Err(error_de_reserva(error));
        }
    };

    // La sesión se abre entera antes de aceptar: sondas de
    // shell y exec arrancado. El rechazo viaja en la
    // envoltura y la reserva se libera al caer.
    let sesion = match state.terminal_podman.abrir(&contenedor, tamano).await {
        Ok(sesion) => sesion,
        Err(error) => {
            if let Some(resultado) = resultado_de_apertura(&error) {
                registrar_accion(identidad.as_ref(), "terminal", &archivo, resultado);
            }
            return Err(error_de_apertura(error));
        }
    };

    registrar_accion(identidad.as_ref(), "terminal", &archivo, "ok");

    let apagado = state.apagado.clone();
    Ok(upgrade
        .max_message_size(MENSAJE_MAXIMO)
        .max_frame_size(MENSAJE_MAXIMO)
        .on_upgrade(move |socket| async move {
            // La reserva y la sesión viven lo que viva el
            // puente: al caer, el hueco se libera y la
            // sesión se cierra en el propio puente.
            let _reserva = reserva;
            puente(socket, sesion, state, archivo, apagado).await;
        }))
}

/// El puente entre el WebSocket y la tty.
///
/// Un solo bucle con selección y sin colas propias: si el
/// cliente no lee, la salida espera en el socket y la tty
/// aplica su contrapresión, como en cualquier terminal.
/// Cerrar el WebSocket —pestaña, cierre limpio o error de
/// transporte— cierra la sesión; si la tty termina a
/// mitad, el cierre se dice con su motivo y no se
/// reconecta solo a la instancia nueva.
async fn puente(
    socket: WebSocket,
    mut sesion: Box<dyn SesionTerminal>,
    state: AppState,
    archivo: String,
    mut apagado: tokio::sync::watch::Receiver<bool>,
) {
    let (mut emisor, mut receptor) = socket.split();

    let listo = serde_json::json!({ "type": "ready", "shell": sesion.shell() }).to_string();
    if emisor.send(Message::Text(listo.into())).await.is_err() {
        sesion.cerrar().await;
        return;
    }

    loop {
        tokio::select! {
            // Apagado ordenado: la sesión muere con el
            // proceso, dicha si el cliente aún escucha.
            cierre = async {
                apagado
                    .wait_for(|apagado| *apagado)
                    .await
                    .map(|_| ())
                    .map_err(|_| ())
            } => {
                let _ = cierre;
                decir_cierre(&mut emisor, "error", "podpot se está apagando").await;
                break;
            }
            mensaje = receptor.next() => {
                match mensaje {
                    Some(Ok(Message::Binary(datos))) => {
                        if sesion.enviar(&datos).await.is_err() {
                            decir_cierre(
                                &mut emisor,
                                "container_stopped",
                                "el contenedor dejó de aceptar entrada",
                            )
                            .await;
                            break;
                        }
                    }
                    Some(Ok(Message::Text(texto))) => {
                        // Control ilegible, desconocido o fuera
                        // de cota se ignora sin matar la
                        // sesión: un bug de redimensionado del
                        // panel no tumba la shell de nadie.
                        if let Some(tamano) = redimensionado(&texto) {
                            let _ = sesion.redimensionar(tamano).await;
                        }
                    }
                    Some(Ok(Message::Ping(datos))) => {
                        if emisor.send(Message::Pong(datos)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Pong(_))) => {}
                    // Cierre del cliente o transporte caído:
                    // la sesión muere con la pestaña.
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                }
            }
            salida = sesion.recibir() => {
                match salida {
                    Some(trozo) => {
                        if emisor.send(Message::Binary(trozo.into())).await.is_err() {
                            break;
                        }
                    }
                    None => {
                        // La tty terminó: o la shell salió o
                        // el contenedor se paró. El modelo lo
                        // dice sin adivinar.
                        let (motivo, mensaje) = motivo_de_fin(&state, &archivo).await;
                        decir_cierre(&mut emisor, motivo, mensaje).await;
                        break;
                    }
                }
            }
        }
    }

    sesion.cerrar().await;
    let _ = emisor.close().await;
}

/// Dice el cierre iniciado por el servidor antes de
/// cerrar: motivo estable y explicación llana, sin
/// contenido de la sesión.
async fn decir_cierre(
    emisor: &mut futures_util::stream::SplitSink<WebSocket, Message>,
    motivo: &str,
    mensaje: &str,
) {
    let evento =
        serde_json::json!({ "type": "closed", "reason": motivo, "message": mensaje }).to_string();
    let _ = emisor.send(Message::Text(evento.into())).await;
}

/// Por qué terminó la tty, resuelto contra el modelo:
/// contenedor que ya no corre es parada; si sigue en
/// marcha, la shell salió por su cuenta.
async fn motivo_de_fin(state: &AppState, archivo: &str) -> (&'static str, &'static str) {
    let instantanea = construir(state).await;
    let corre = instantanea.services.iter().any(|servicio| {
        servicio.id == archivo
            && servicio.podman.present == Some(true)
            && servicio.podman.state.as_deref() == Some("running")
    });
    if corre {
        ("shell_exited", "la shell terminó")
    } else {
        (
            "container_stopped",
            "el contenedor se paró y la terminal se cerró con él",
        )
    }
}

/// El redimensionado de un mensaje de control, si lo es y
/// está dentro de cota.
fn redimensionado(texto: &str) -> Option<TamanoTerminal> {
    #[derive(Deserialize)]
    struct Control {
        #[serde(rename = "type")]
        tipo: String,
        cols: Option<u16>,
        rows: Option<u16>,
    }

    let control: Control = serde_json::from_str(texto).ok()?;
    if control.tipo != "resize" {
        return None;
    }
    TamanoTerminal::nuevo(control.cols?, control.rows?)
}

#[cfg(test)]
mod tests {
    use std::net::SocketAddr;
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::{Method, StatusCode};
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message as MensajeWs;
    use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

    use crate::podman::fake::{FakeInventario, FakeTerminal};
    use crate::podman::{ContenedorReal, Inventario, TamanoTerminal};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};
    use crate::test_support::{
        Entorno, cookie_de_sesion, cookie_de_sesion_con_auth_time_hace, entorno_con_terminal,
        entorno_oidc_con_terminal, peticion, peticion_con_cabeceras,
    };

    type ClienteWs = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

    /// Un servicio del fixture: archivo, unidad activa y
    /// contenedor con el estado dado.
    fn foto(servicios: &[(&str, &str)]) -> Inventario {
        Inventario {
            contenedores: servicios
                .iter()
                .map(|(nombre, estado)| ContenedorReal {
                    id: format!("id-{nombre}"),
                    nombre: format!("systemd-{nombre}"),
                    estado: (*estado).to_owned(),
                    etiquetas: [(
                        "PODMAN_SYSTEMD_UNIT".to_owned(),
                        format!("{nombre}.service"),
                    )]
                    .into_iter()
                    .collect(),
                    ..ContenedorReal::default()
                })
                .collect(),
            ..Inventario::default()
        }
    }

    /// Monta el entorno con los servicios dados y escribe
    /// sus archivos: la identidad sale del modelo, como en
    /// una instalación de verdad.
    async fn montar(
        servicios: &[(&str, &str)],
        extra: &[(&str, &str)],
        oidc: bool,
    ) -> (Entorno, Arc<FakeTerminal>, Arc<FakeInventario>) {
        let systemd = Arc::new(FakeSystemd::con(servicios.iter().map(|(nombre, _)| {
            UnitStatus {
                name: UnitName::sin_validar(&format!("{nombre}.service")),
                active_state: ActiveState::Active,
                sub_state: "running".to_owned(),
                unit_file_state: UnitFileState::Generated,
                origin: UnitOrigin::desde(&format!("{nombre}.container")),
            }
        })));
        let inventario = Arc::new(FakeInventario::con(foto(servicios)));
        let terminal = Arc::new(FakeTerminal::new());
        let entorno = if oidc {
            entorno_oidc_con_terminal(systemd, inventario.clone(), terminal.clone(), extra).await
        } else {
            entorno_con_terminal(systemd, inventario.clone(), terminal.clone(), extra).await
        };
        for (nombre, _) in servicios {
            std::fs::write(
                entorno.quadlet_dir().join(format!("{nombre}.container")),
                format!("[Container]\nImage=nginx\nLabel=podpot.stack={nombre}\n"),
            )
            .expect("fixture");
        }
        (entorno, terminal, inventario)
    }

    /// Sirve la aplicación en un puerto efímero de
    /// loopback: el WebSocket se prueba de verdad, con su
    /// upgrade, no con oneshot.
    async fn servir(entorno: &Entorno) -> SocketAddr {
        let escucha = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("puerto efímero");
        let direccion = escucha.local_addr().expect("dirección local");
        let app = entorno.app();
        tokio::spawn(async move {
            let _ = axum::serve(escucha, app).await;
        });
        direccion
    }

    /// Conecta el cliente WebSocket con Host permitido y
    /// el Origin y la cookie que se le digan.
    async fn conectar(
        direccion: SocketAddr,
        ruta: &str,
        cookie: Option<String>,
        origin: &str,
    ) -> Result<ClienteWs, (StatusCode, String)> {
        use tokio_tungstenite::tungstenite::client::IntoClientRequest;

        let mut peticion = format!("ws://{direccion}{ruta}")
            .into_client_request()
            .expect("petición de prueba");
        let cabeceras = peticion.headers_mut();
        cabeceras.insert("host", "127.0.0.1:8080".parse().expect("host"));
        cabeceras.insert("origin", origin.parse().expect("origin"));
        if let Some(cookie) = cookie {
            cabeceras.insert("cookie", cookie.parse().expect("cookie"));
        }
        match tokio_tungstenite::connect_async(peticion).await {
            Ok((cliente, _)) => Ok(cliente),
            Err(tokio_tungstenite::tungstenite::Error::Http(respuesta)) => Err((
                respuesta.status(),
                respuesta
                    .body()
                    .as_ref()
                    .map(|cuerpo| String::from_utf8_lossy(cuerpo).into_owned())
                    .unwrap_or_default(),
            )),
            Err(error) => panic!("la conexión tenía que contestar HTTP: {error}"),
        }
    }

    /// La ruta de terminal de un servicio del fixture.
    fn ruta(nombre: &str) -> String {
        format!("/api/v1/model/entities/{nombre}.container/terminal/stream")
    }

    /// La ruta de diagnóstico de un servicio del fixture.
    fn ruta_check(nombre: &str) -> String {
        format!("/api/v1/model/entities/{nombre}.container/terminal/check")
    }

    /// Lee el siguiente mensaje con plazo: una prueba que
    /// espera sin plazo es una prueba colgada, no un fallo.
    async fn leer(cliente: &mut ClienteWs) -> MensajeWs {
        tokio::time::timeout(Duration::from_secs(5), cliente.next())
            .await
            .expect("mensaje antes del plazo")
            .expect("el flujo sigue abierto")
            .expect("mensaje válido")
    }

    /// Lee el evento de apertura y afirma la shell.
    async fn leer_ready(cliente: &mut ClienteWs, shell: &str) {
        match leer(cliente).await {
            MensajeWs::Text(texto) => {
                assert!(texto.contains("\"ready\""), "{texto}");
                assert!(texto.contains(shell), "{texto}");
            }
            otro => panic!("se esperaba el evento ready: {otro:?}"),
        }
    }

    /// Espera una condición con plazo, sin fiar el desenlace
    /// a un sueño fijo.
    async fn esperar(condicion: impl Fn() -> bool, que: &str) {
        tokio::time::timeout(Duration::from_secs(5), async {
            while !condicion() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("condición no alcanzada: {que}"));
    }

    /// Eco, redimensionado, control ilegible ignorado y
    /// muerte al cerrar: el hueco queda libre y se puede
    /// abrir otra.
    #[tokio::test]
    async fn eco_redimensionado_y_cierre() {
        let (entorno, terminal, _) = montar(&[("eco", "running")], &[], false).await;
        let direccion = servir(&entorno).await;

        let mut cliente = conectar(direccion, &ruta("eco"), None, "http://127.0.0.1:8080")
            .await
            .expect("abre");
        leer_ready(&mut cliente, "/bin/sh").await;
        assert_eq!(terminal.pedidos(), vec!["id-eco".to_owned()]);

        cliente
            .send(MensajeWs::binary(b"hola".to_vec()))
            .await
            .expect("envía");
        match leer(&mut cliente).await {
            MensajeWs::Binary(datos) => assert_eq!(&datos[..], b"hola"),
            otro => panic!("se esperaba el eco: {otro:?}"),
        }

        cliente
            .send(MensajeWs::text(
                "{\"type\":\"resize\",\"cols\":120,\"rows\":40}".to_owned(),
            ))
            .await
            .expect("redimensiona");
        esperar(
            || {
                terminal.redimensionados()
                    == vec![TamanoTerminal::nuevo(120, 40).expect("dentro de cota")]
            },
            "redimensionado recibido",
        )
        .await;

        // Control ilegible: se ignora y la sesión sigue.
        cliente
            .send(MensajeWs::text("esto no es control".to_owned()))
            .await
            .expect("control ilegible");
        cliente
            .send(MensajeWs::binary(b"sigue".to_vec()))
            .await
            .expect("envía tras el control ilegible");
        match leer(&mut cliente).await {
            MensajeWs::Binary(datos) => assert_eq!(&datos[..], b"sigue"),
            otro => panic!("la sesión tenía que seguir: {otro:?}"),
        }

        cliente.close(None).await.expect("cierra");
        esperar(
            || terminal.abiertas() == 0 && terminal.cerradas() == 1,
            "sesión muerta al cerrar",
        )
        .await;

        // El hueco quedó libre: abrir otra sobre el mismo
        // servicio funciona.
        let mut otra = conectar(direccion, &ruta("eco"), None, "http://127.0.0.1:8080")
            .await
            .expect("reabre");
        leer_ready(&mut otra, "/bin/sh").await;
        otra.close(None).await.expect("cierra la segunda");
    }

    /// Sin shell: rechazo dicho antes del upgrade, con su
    /// código y su registro, sin sesión creada.
    #[tokio::test]
    async fn sin_shell_se_dice_sin_inventar_una() {
        let (entorno, terminal, _) = montar(&[("sinshell", "running")], &[], false).await;
        terminal.sin_shell();
        let direccion = servir(&entorno).await;

        let (status, cuerpo) =
            conectar(direccion, &ruta("sinshell"), None, "http://127.0.0.1:8080")
                .await
                .expect_err("sin shell no abre");
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(cuerpo.contains("terminal_no_shell"), "{cuerpo}");
        assert_eq!(terminal.abiertas(), 0);
        assert!(
            crate::acciones::ventana().iter().any(|entrada| {
                entrada.action == "terminal"
                    && entrada.target == "sinshell.container"
                    && entrada.result == "no_shell"
            }),
            "el rechazo queda registrado"
        );
    }

    /// Parado y desconocido: rechazo dicho sin crear exec.
    #[tokio::test]
    async fn parado_y_desconocido_no_crean_exec() {
        let (entorno, terminal, _) = montar(&[("parado", "exited")], &[], false).await;
        let direccion = servir(&entorno).await;

        let (status, cuerpo) = conectar(direccion, &ruta("parado"), None, "http://127.0.0.1:8080")
            .await
            .expect_err("parado no abre");
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(
            cuerpo.contains("terminal_container_not_running"),
            "{cuerpo}"
        );

        let (status, cuerpo) =
            conectar(direccion, &ruta("fantasma"), None, "http://127.0.0.1:8080")
                .await
                .expect_err("desconocido no abre");
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(cuerpo.contains("unit_not_found"), "{cuerpo}");

        assert!(
            terminal.pedidos().is_empty(),
            "ningún exec creado: {:?}",
            terminal.pedidos()
        );
    }

    /// La propia: bloqueada con motivo, sin exec.
    #[tokio::test]
    async fn la_propia_esta_bloqueada() {
        let (entorno, terminal, _) = montar(
            &[("podpot", "running")],
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
            false,
        )
        .await;
        let direccion = servir(&entorno).await;

        let (status, cuerpo) = conectar(direccion, &ruta("podpot"), None, "http://127.0.0.1:8080")
            .await
            .expect_err("la propia no abre");
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(cuerpo.contains("protected_unit"), "{cuerpo}");
        assert!(terminal.pedidos().is_empty());
    }

    /// Una por servicio y cuatro en total: la segunda y la
    /// quinta se rechazan dichas sin crear exec.
    #[tokio::test]
    async fn limites_de_sesion() {
        let servicios = [
            ("svc1", "running"),
            ("svc2", "running"),
            ("svc3", "running"),
            ("svc4", "running"),
            ("svc5", "running"),
        ];
        let (entorno, terminal, _) = montar(&servicios, &[], false).await;
        let direccion = servir(&entorno).await;

        let mut clientes = Vec::new();
        for (nombre, _) in &servicios[..4] {
            let mut cliente = conectar(direccion, &ruta(nombre), None, "http://127.0.0.1:8080")
                .await
                .expect("abre dentro del límite");
            leer_ready(&mut cliente, "/bin/sh").await;
            clientes.push(cliente);
        }

        let (status, cuerpo) = conectar(direccion, &ruta("svc1"), None, "http://127.0.0.1:8080")
            .await
            .expect_err("la segunda sobre el mismo servicio no abre");
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(cuerpo.contains("terminal_session_already_open"), "{cuerpo}");

        let (status, cuerpo) = conectar(direccion, &ruta("svc5"), None, "http://127.0.0.1:8080")
            .await
            .expect_err("la quinta no abre");
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(cuerpo.contains("terminal_session_limit"), "{cuerpo}");
        assert_eq!(terminal.pedidos().len(), 4, "solo los exec abiertos");

        for mut cliente in clientes {
            cliente.close(None).await.expect("cierra");
        }
        esperar(|| terminal.abiertas() == 0, "todas cerradas").await;
    }

    /// Parar el contenedor a mitad cierra la sesión dicha,
    /// sin reconectar solo.
    #[tokio::test]
    async fn parado_a_mitad_cierra_dicho() {
        let (entorno, terminal, inventario) = montar(&[("mitad", "running")], &[], false).await;
        let direccion = servir(&entorno).await;

        let mut cliente = conectar(direccion, &ruta("mitad"), None, "http://127.0.0.1:8080")
            .await
            .expect("abre");
        leer_ready(&mut cliente, "/bin/sh").await;

        inventario.reemplazar(foto(&[("mitad", "exited")]));
        terminal.terminar();

        match leer(&mut cliente).await {
            MensajeWs::Text(texto) => {
                assert!(texto.contains("\"closed\""), "{texto}");
                assert!(texto.contains("container_stopped"), "{texto}");
            }
            otro => panic!("se esperaba el cierre dicho: {otro:?}"),
        }
        esperar(|| terminal.abiertas() == 0, "sesión cerrada").await;
    }

    /// La shell que sale por su cuenta se dice como tal.
    #[tokio::test]
    async fn shell_que_sale_se_dice() {
        let (entorno, terminal, _) = montar(&[("salida", "running")], &[], false).await;
        let direccion = servir(&entorno).await;

        let mut cliente = conectar(direccion, &ruta("salida"), None, "http://127.0.0.1:8080")
            .await
            .expect("abre");
        leer_ready(&mut cliente, "/bin/sh").await;

        terminal.terminar();
        match leer(&mut cliente).await {
            MensajeWs::Text(texto) => {
                assert!(texto.contains("shell_exited"), "{texto}");
            }
            otro => panic!("se esperaba el cierre dicho: {otro:?}"),
        }
    }

    /// Reautenticación: vieja rechaza sin exec, reciente
    /// abre y sin sesión en OIDC ni upgrade ni exec.
    #[tokio::test]
    async fn reautenticacion_antes_de_aceptar() {
        let (entorno, terminal, _) = montar(&[("seguro", "running")], &[], true).await;
        let direccion = servir(&entorno).await;

        let (status, _) = conectar(direccion, &ruta("seguro"), None, "http://127.0.0.1:8080")
            .await
            .expect_err("sin sesión no abre");
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, cuerpo) = conectar(
            direccion,
            &ruta("seguro"),
            Some(vieja),
            "http://127.0.0.1:8080",
        )
        .await
        .expect_err("autenticación vieja no abre");
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(cuerpo.contains("reauth_required"), "{cuerpo}");
        assert!(
            terminal.pedidos().is_empty(),
            "ningún exec sin reautenticar"
        );

        let mut cliente = conectar(
            direccion,
            &ruta("seguro"),
            Some(cookie_de_sesion()),
            "http://127.0.0.1:8080",
        )
        .await
        .expect("reciente abre");
        leer_ready(&mut cliente, "/bin/sh").await;
        cliente.close(None).await.expect("cierra");
    }

    /// Origin ajeno y tamaño fuera de cota: rechazo antes
    /// de crear exec.
    #[tokio::test]
    async fn origin_ajeno_y_tamano_fuera_de_cota() {
        let (entorno, terminal, _) = montar(&[("valla", "running")], &[], false).await;
        let direccion = servir(&entorno).await;

        let (status, cuerpo) = conectar(direccion, &ruta("valla"), None, "https://ajeno.example")
            .await
            .expect_err("origin ajeno no abre");
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(cuerpo.contains("origin_not_allowed"), "{cuerpo}");

        let (status, cuerpo) = conectar(
            direccion,
            &format!("{}?cols=1&rows=24", ruta("valla")),
            None,
            "http://127.0.0.1:8080",
        )
        .await
        .expect_err("tamaño fuera de cota no abre");
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(cuerpo.contains("bad_request"), "{cuerpo}");

        assert!(terminal.pedidos().is_empty());
    }

    /// Método no permitido: `405` con la envoltura.
    #[tokio::test]
    async fn metodo_no_permitido_da_405() {
        let (entorno, _, _) = montar(&[("metodo", "running")], &[], false).await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, &ruta("metodo")).await;

        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// La apertura se registra sin lo tecleado ni la salida.
    #[tokio::test]
    async fn registro_sin_tecleo() {
        let (entorno, terminal, _) = montar(&[("diario", "running")], &[], false).await;
        let direccion = servir(&entorno).await;

        let mut cliente = conectar(direccion, &ruta("diario"), None, "http://127.0.0.1:8080")
            .await
            .expect("abre");
        leer_ready(&mut cliente, "/bin/sh").await;
        cliente
            .send(MensajeWs::binary(b"secreto-tecleado-xyz".to_vec()))
            .await
            .expect("teclea");
        let _ = leer(&mut cliente).await;
        cliente.close(None).await.expect("cierra");
        esperar(|| terminal.abiertas() == 0, "cerrada").await;

        let ventana = crate::acciones::ventana();
        assert!(
            ventana.iter().any(|entrada| {
                entrada.action == "terminal"
                    && entrada.target == "diario.container"
                    && entrada.result == "ok"
            }),
            "la apertura queda registrada"
        );
        assert!(
            ventana.iter().all(|entrada| {
                !entrada.target.contains("secreto-tecleado-xyz")
                    && !entrada.result.contains("secreto-tecleado-xyz")
                    && !entrada.actor.contains("secreto-tecleado-xyz")
            }),
            "nada de lo tecleado en el registro"
        );
    }

    /// El diagnóstico que pasa dice la shell sin abrir
    /// sesión, sin reservar hueco y sin registrar.
    #[tokio::test]
    async fn diagnostico_pasa_sin_abrir_ni_registrar() {
        let (entorno, terminal, _) = montar(&[("diag", "running")], &[], false).await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, &ruta_check("diag")).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["shell"], "/bin/sh");
        assert_eq!(terminal.abiertas(), 0);
        assert!(
            crate::acciones::ventana().iter().all(|entrada| {
                !(entrada.action == "terminal" && entrada.target == "diag.container")
            }),
            "el diagnóstico no registra"
        );

        // El hueco no quedó reservado: abrir funciona.
        let direccion = servir(&entorno).await;
        let mut cliente = conectar(direccion, &ruta("diag"), None, "http://127.0.0.1:8080")
            .await
            .expect("abre tras diagnosticar");
        leer_ready(&mut cliente, "/bin/sh").await;
        cliente.close(None).await.expect("cierra");
    }

    /// El diagnóstico dice cada rechazo con su código, sin
    /// abrir sesión ni registrar el intento otra vez.
    #[tokio::test]
    async fn diagnostico_dice_cada_rechazo() {
        let (entorno, terminal, _) = montar(
            &[("sinshell2", "running"), ("parado2", "exited")],
            &[],
            false,
        )
        .await;
        terminal.sin_shell();

        let (status, cuerpo) =
            peticion(&entorno.app(), Method::POST, &ruta_check("sinshell2")).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(cuerpo["error"]["code"], "terminal_no_shell");

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, &ruta_check("parado2")).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(cuerpo["error"]["code"], "terminal_container_not_running");

        let (status, cuerpo) =
            peticion(&entorno.app(), Method::POST, &ruta_check("fantasma")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "unit_not_found");

        assert_eq!(terminal.abiertas(), 0);
        assert!(
            crate::acciones::ventana().iter().all(|entrada| {
                !(entrada.action == "terminal"
                    && (entrada.target == "sinshell2.container"
                        || entrada.target == "parado2.container"))
            }),
            "el diagnóstico no registra rechazos"
        );
    }

    /// La propia diagnosticada: protegida con su código,
    /// sin sondear shell.
    #[tokio::test]
    async fn diagnostico_de_la_propia() {
        let (entorno, terminal, _) = montar(
            &[("podpot2", "running")],
            &[
                ("PODPOT_SELF_UNIT", "podpot2.service"),
                ("PODPOT_SELF_QUADLET", "podpot2.container"),
            ],
            false,
        )
        .await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, &ruta_check("podpot2")).await;

        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "protected_unit");
        assert!(terminal.pedidos().is_empty(), "sin sonda en la propia");
    }

    /// Los límites diagnosticados: ya abierta y quinta,
    /// mirados sin reservar ni sondear.
    #[tokio::test]
    async fn diagnostico_de_limites() {
        let servicios = [
            ("lim1", "running"),
            ("lim2", "running"),
            ("lim3", "running"),
            ("lim4", "running"),
            ("lim5", "running"),
        ];
        let (entorno, terminal, _) = montar(&servicios, &[], false).await;
        let direccion = servir(&entorno).await;

        let mut clientes = Vec::new();
        for (nombre, _) in &servicios[..4] {
            let mut cliente = conectar(direccion, &ruta(nombre), None, "http://127.0.0.1:8080")
                .await
                .expect("abre dentro del límite");
            leer_ready(&mut cliente, "/bin/sh").await;
            clientes.push(cliente);
        }
        let pedidos_antes = terminal.pedidos().len();

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, &ruta_check("lim1")).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(cuerpo["error"]["code"], "terminal_session_already_open");

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, &ruta_check("lim5")).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(cuerpo["error"]["code"], "terminal_session_limit");
        assert_eq!(
            terminal.pedidos().len(),
            pedidos_antes,
            "el límite se mira sin sondear shell"
        );

        for mut cliente in clientes {
            cliente.close(None).await.expect("cierra");
        }
        esperar(|| terminal.abiertas() == 0, "todas cerradas").await;
    }

    /// El diagnóstico tras la cerradura: sin sesión en
    /// OIDC 401, con autenticación vieja reauth dicho y
    /// sin cabecera CSRF rechazo de mutación, todo sin
    /// sondear shell.
    #[tokio::test]
    async fn diagnostico_tras_la_cerradura() {
        let (entorno, terminal, _) = montar(&[("seguro2", "running")], &[], true).await;
        let app = entorno.app();

        let (status, cuerpo) = peticion(&app, Method::POST, &ruta_check("seguro2")).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(cuerpo["error"]["code"], "unauthorized");

        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, cuerpo) = peticion_con_cabeceras(
            &app,
            Method::POST,
            &ruta_check("seguro2"),
            &[
                ("host", "127.0.0.1:8080"),
                ("x-podpot-request", "1"),
                ("cookie", &vieja),
            ],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "reauth_required");

        let reciente = cookie_de_sesion();
        let (status, _) = peticion_con_cabeceras(
            &app,
            Method::POST,
            &ruta_check("seguro2"),
            &[("host", "127.0.0.1:8080"), ("cookie", &reciente)],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "sin CSRF no diagnostica");

        assert!(
            terminal.pedidos().is_empty(),
            "ninguna sonda tras la cerradura: {:?}",
            terminal.pedidos()
        );
    }
}

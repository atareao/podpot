//! El error tipado de la aplicación y su traducción a respuesta HTTP.
//!
//! Toda respuesta fallida de `/api/v1/` sale por aquí, con la misma forma:
//! `{ "error": { "code": "<snake_case>", "message": "<texto>" } }`.
//!
//! La regla que gobierna la traducción es la de siempre y no admite excepciones:
//! un `5xx` **no publica su causa** —el texto de la causa puede llevar rutas del
//! despliegue, object paths de D-Bus o el `Display` de una consulta, que son
//! cosas del operador y no de quien pregunta—, y un `4xx` explica su motivo
//! nombrando el campo o la unidad, nunca el valor que llegó.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

use crate::api::response::ErrorResponse;
use crate::config::ConfigError;
use crate::editor::EditorError;
use crate::quadlet::QuadletError;
use crate::systemd::SystemdError;

/// El mensaje con el que el cliente recibe un fallo interno.
///
/// Es deliberadamente genérico: el texto de la causa se queda en el registro del
/// servidor, porque es donde acaban las rutas y los detalles de las bibliotecas.
pub const INTERNAL_MESSAGE: &str = "error interno del servidor";

/// El mensaje con el que el cliente recibe que systemd no contesta.
///
/// Es propio y no el genérico del `500` porque el desenlace no es el mismo: la
/// petición está bien y lo que no está disponible es el gestor de systemd, así
/// que lo que quien pregunta puede hacer es reintentar más tarde.
pub const SYSTEMD_UNAVAILABLE_MESSAGE: &str = "el gestor de systemd del usuario no está disponible";

/// El código del rechazo por una entrada que no se puede atender.
const CODE_BAD_REQUEST: &str = "bad_request";

/// El código de un recurso que no existe.
const CODE_NOT_FOUND: &str = "not_found";

/// El código de un método que no está declarado para la ruta.
const CODE_METHOD_NOT_ALLOWED: &str = "method_not_allowed";

/// El código de una unidad que el gestor no conoce.
const CODE_UNIT_NOT_FOUND: &str = "unit_not_found";

/// El código de una operación que systemd no pudo completar.
const CODE_SYSTEMD_OPERATION_FAILED: &str = "systemd_operation_failed";

/// El código de una operación que el gestor rechazó.
const CODE_SYSTEMD_UNIT_REJECTED: &str = "systemd_unit_rejected";

/// El código de una operación que no terminó en plazo.
const CODE_SYSTEMD_TIMEOUT: &str = "systemd_timeout";

/// El código de un gestor de systemd que no contesta.
const CODE_SYSTEMD_UNAVAILABLE: &str = "systemd_unavailable";

/// El código de una recarga de systemd que el gestor no pudo hacer.
const CODE_SYSTEMD_RELOAD_FAILED: &str = "systemd_reload_failed";

/// El código de una quadlet que ya existe con ese nombre.
const CODE_DUPLICATE: &str = "duplicate";

/// El código de un nombre de quadlet que no se puede usar.
const CODE_INVALID_NAME: &str = "invalid_name";

/// El código de un tipo de quadlet que no se puede crear.
const CODE_INVALID_KIND: &str = "invalid_kind";

/// El código de una quadlet que no se pudo escribir.
const CODE_WRITE_FAILED: &str = "write_failed";

/// El código de una quadlet que no se pudo leer.
const CODE_READ_FAILED: &str = "read_failed";

/// El código de un fallo del propio servidor.
const CODE_INTERNAL: &str = "internal";

/// El código de una petición sin sesión válida.
///
/// Es el que el *gate* de la superficie de negocio devuelve, y el que el panel
/// mira para distinguir «sin sesión» de cualquier otro fallo y volver a la
/// portada.
const CODE_UNAUTHORIZED: &str = "unauthorized";

/// El código de una identidad autenticada pero fuera de la lista permitida.
///
/// Distinto del `401`: quien pregunta sí tiene sesión o acaba de autenticarse,
/// pero no está en la lista. El panel lo mira para enseñar «sin acceso» en
/// vez de «sin sesión», sin reintentar en bucle.
const CODE_FORBIDDEN: &str = "forbidden";

/// El código de un `Host` ausente, malformado o fuera de la lista permitida.
const CODE_HOST_NOT_ALLOWED: &str = "host_not_allowed";

/// El código de un `Origin` ajeno en una mutación o un flujo SSE.
const CODE_ORIGIN_NOT_ALLOWED: &str = "origin_not_allowed";

/// El código de una mutación sin la cabecera CSRF, o con `Sec-Fetch-Site`
/// cruzado: la cookie sola no basta para mutar.
const CODE_CSRF_REJECTED: &str = "csrf_rejected";

/// El código de un cuerpo de petición por encima del límite de la API.
const CODE_PAYLOAD_TOO_LARGE: &str = "payload_too_large";

/// El código de una acción delicada con la autenticación demasiado vieja:
/// hay sesión, pero toca reautenticarse antes de ejecutarla.
const CODE_REAUTH_REQUIRED: &str = "reauth_required";

/// El código de la unidad propia declarada: no se puede parar ni
/// borrar su Quadlet desde el panel; editarla validada sí.
const CODE_PROTECTED_UNIT: &str = "protected_unit";

/// El código del conflicto en disco al guardar: el archivo cambió
/// desde que se abrió y el detalle trae lo que hay ahora.
const CODE_CONTENT_CONFLICT: &str = "content_conflict";

/// El código de un candidato que el generador Quadlet rechazó; el
/// detalle trae su salida recortada.
const CODE_GENERATOR_REJECTED: &str = "generator_rejected";

/// El código de un generador no alcanzable: no se guarda sin validar.
const CODE_GENERATOR_UNAVAILABLE: &str = "generator_unavailable";

/// El código de una copia previa imposible: sin copia no hay guardado.
const CODE_BACKUP_UNAVAILABLE: &str = "backup_unavailable";

/// El código de una recarga fallida con el archivo ya guardado; el
/// detalle trae la copia para restaurar.
const CODE_RELOAD_FAILED_AFTER_SAVE: &str = "reload_failed_after_save";

/// El código de un contenido por encima del límite de edición.
const CODE_CONTENT_TOO_LARGE: &str = "content_too_large";

/// El código de lo que en la raíz no es un archivo regular gobernable.
const CODE_NOT_A_REGULAR_FILE: &str = "not_a_regular_file";

/// El código de un archivo que no es texto UTF-8.
const CODE_NOT_UTF8: &str = "not_utf8";

/// El código de una copia previa que no existe para este archivo.
const CODE_BACKUP_NOT_FOUND: &str = "backup_not_found";

/// El código de una copia previa que existe pero no se puede restaurar.
const CODE_BACKUP_INVALID: &str = "backup_invalid";

/// El código de una tripleta que no declara ningún referenciado.
const CODE_REFERENCE_NOT_FOUND: &str = "reference_not_found";

/// El código de un referenciado declarado pero no editable; el
/// detalle trae motivo, ruta resuelta y montaje que falta.
const CODE_REFERENCE_NOT_EDITABLE: &str = "reference_not_editable";

/// El código de un mover o renombrar bloqueado antes de tocar
/// disco; el detalle trae el archivo que bloquea y el motivo.
const CODE_CARD_MOVE_BLOCKED: &str = "card_move_blocked";

/// El código de una escritura múltiple parcial: lo escrito se
/// restauró —o se intentó— y el detalle trae las listas exactas.
const CODE_PARTIAL_CARD_MOVE: &str = "partial_card_move";

/// El código de un cambio de política bloqueado antes
/// de tocar disco; el detalle trae el archivo y el
/// motivo.
const CODE_AUTO_UPDATE_BLOCKED: &str = "auto_update_blocked";

/// El código de una escritura de política parcial en
/// modo estricto; el detalle trae las listas exactas.
const CODE_PARTIAL_AUTO_UPDATE: &str = "partial_auto_update";

/// El código de un plan de política cuya membresía o
/// política de Ajustes cambió desde el plan.
const CODE_AUTO_UPDATE_PLAN_CHANGED: &str = "auto_update_plan_changed";
const CODE_TIMER_BLOCKED: &str = "timer_blocked";
const CODE_TIMER_READ_ONLY: &str = "timer_read_only";
const CODE_TIMER_INVALID: &str = "timer_invalid";

/// El código de un borrado bloqueado antes de tocar nada; el detalle
/// trae el motivo y quién usa el recurso si el bloqueo es por uso.
const CODE_DELETE_BLOCKED: &str = "delete_blocked";

/// El código de un trabajo que no está en la ventana reciente:
/// nunca existió o se perdió al reiniciar podpot.
const CODE_JOB_NOT_FOUND: &str = "job_not_found";

/// El código de un trabajo que ya no se puede cancelar porque
/// empezó o terminó: solo se cancela lo encolado.
const CODE_JOB_NOT_CANCELLABLE: &str = "job_not_cancellable";

/// El código de un Down bloqueado por su preflight entero, sin
/// parar ni retirar nada.
const CODE_DOWN_BLOCKED: &str = "down_blocked";

/// El código de un Down cuya membresía cambió desde el plan
/// confirmado: se confirma de nuevo o no se ejecuta.
const CODE_DOWN_PLAN_CHANGED: &str = "down_plan_changed";

/// El código de una limpieza bloqueada por foto incompleta.
const CODE_CLEANUP_BLOCKED: &str = "cleanup_blocked";

/// El código de una selección de limpieza que ya no casa
/// con el plan reconstruido.
const CODE_CLEANUP_PLAN_CHANGED: &str = "cleanup_plan_changed";

/// El código de un Build bloqueado por su preflight entero, sin
/// construir nada.
const CODE_BUILD_BLOCKED: &str = "build_blocked";

/// El código de un Build cuya membresía cambió desde el plan
/// confirmado: se confirma de nuevo o no se ejecuta.
const CODE_BUILD_PLAN_CHANGED: &str = "build_plan_changed";

/// El código de un Update bloqueado por su preflight, sin
/// descargar ni reiniciar nada.
const CODE_UPDATE_BLOCKED: &str = "update_blocked";
const CODE_ROLLBACK_BLOCKED: &str = "rollback_blocked";
const CODE_ROLLBACK_PLAN_CHANGED: &str = "rollback_plan_changed";

/// El código de un Update cuya membresía cambió desde el plan
/// confirmado: se confirma de nuevo o no se ejecuta.
const CODE_UPDATE_PLAN_CHANGED: &str = "update_plan_changed";

/// El código de un borrado parcial por capas; el detalle trae lo
/// borrado, lo que queda y las copias previas.
const CODE_PARTIAL_DELETE: &str = "partial_delete";

/// El código de una recarga fallida con los archivos ya borrados.
const CODE_RELOAD_FAILED_AFTER_DELETE: &str = "reload_failed_after_delete";

/// El código de un contenedor sin ninguna shell de la lista.
const CODE_TERMINAL_NO_SHELL: &str = "terminal_no_shell";

/// El código de una terminal pedida sobre un contenedor que no
/// está en marcha.
const CODE_TERMINAL_NOT_RUNNING: &str = "terminal_container_not_running";

/// El código de una segunda terminal sobre el mismo servicio.
const CODE_TERMINAL_ALREADY_OPEN: &str = "terminal_session_already_open";

/// El código de la quinta terminal simultánea.
const CODE_TERMINAL_LIMIT: &str = "terminal_session_limit";

/// El código de una terminal que no se puede abrir porque
/// Podman no contesta o su capa está degradada.
const CODE_TERMINAL_UNAVAILABLE: &str = "terminal_unavailable";

/// El mensaje con el que el cliente recibe que su identidad no tiene acceso.
///
/// Genérico a propósito: no revela qué usuarios o grupos sí están permitidos.
pub const FORBIDDEN_MESSAGE: &str = "esta identidad no tiene acceso a podpot";

/// El código de ajustes inválidos; el detalle trae el
/// error por clave, sin publicar el valor que llegó.
const CODE_SETTINGS_INVALID: &str = "settings_invalid";

/// El código del conflicto al guardar Ajustes: el archivo
/// cambió fuera desde la lectura.
const CODE_SETTINGS_CONFLICT: &str = "settings_conflict";

/// El código de Ajustes en solo lectura degradada; el
/// detalle trae el montaje exacto que falta.
const CODE_SETTINGS_READ_ONLY: &str = "settings_read_only";

/// El código de un fallo de un servicio de terceros (el proveedor de identidad).
const CODE_BAD_GATEWAY: &str = "bad_gateway";

/// El mensaje con el que el cliente recibe un fallo del proveedor de identidad.
///
/// Es genérico por la misma razón que el interno: la causa —el `Display` de
/// `reqwest`, una URL, un estado HTTP ajeno— es cosa del operador y acaba en el
/// registro, no en el cuerpo de la respuesta.
pub const BAD_GATEWAY_MESSAGE: &str = "el proveedor de identidad no está disponible";

/// El error de la aplicación, con el código HTTP que le corresponde.
#[derive(Debug, Error)]
pub enum AppError {
    /// La petición traía algo que no se puede atender: el motivo sí se explica.
    #[error("{0}")]
    BadRequest(String),

    /// El recurso pedido no existe.
    #[error("{0}")]
    NotFound(String),

    /// El método HTTP no está declarado para esta ruta.
    #[error("{0}")]
    MethodNotAllowed(String),

    /// No hay sesión válida para esta ruta.
    ///
    /// El motivo se explica —«hace falta una sesión válida»— pero **no** se
    /// distingue «no hay cookie» de «la cookie no vale»: decir cuál de las dos es
    /// contaría a quien no ha entrado si su sesión caducó o si la firma no
    /// cuadra. El detalle se queda en el registro.
    #[error("{0}")]
    Unauthorized(String),

    /// Hay identidad autenticada, pero no está en la lista permitida.
    ///
    /// El mensaje es genérico y no revela la lista; la denegación se registra
    /// con el `sub` en el sitio que la decide.
    #[error("{0}")]
    Forbidden(String),

    /// El `Host` de la petición no está permitido.
    ///
    /// El valor que llegó no se repite: el motivo nombra la guarda, no el
    /// host ajeno, que es de quien pregunta.
    #[error("{0}")]
    HostNotAllowed(String),

    /// El `Origin` de una mutación o un flujo SSE no está permitido.
    #[error("{0}")]
    OriginNotAllowed(String),

    /// Una mutación sin la cabecera CSRF, o con `Sec-Fetch-Site` cruzado.
    ///
    /// Distinto del `forbidden` de lista permitida: aquí la identidad puede
    /// ser válida y lo que falta es la cabecera que una página ajena no
    /// puede poner.
    #[error("{0}")]
    CsrfRejected(String),

    /// El cuerpo de la petición supera el límite de la API.
    #[error("{0}")]
    PayloadTooLarge(String),

    /// La acción es delicada y la autenticación tiene más de 15 minutos.
    ///
    /// Distinto del `401` y del `forbidden`: hay sesión válida y permitida,
    /// pero no reciente. El panel lo mira para guiar a reautenticarse y
    /// confirmar la acción otra vez; la acción no se ha ejecutado.
    #[error("{0}")]
    ReauthRequired(String),

    /// La unidad es la propia declarada y la operación está bloqueada.
    ///
    /// Pararla o borrar/editar su Quadlet no se puede ni reautenticando:
    /// es una guarda del despliegue, no de la sesión.
    #[error("{0}")]
    ProtectedUnit(String),

    /// Un servicio de terceros —el proveedor de identidad— falló.
    ///
    /// Es el desenlace del descubrimiento, del canje del código o del JWKS: la
    /// petición de podpot está bien y lo que no responde o responde mal es el
    /// proveedor. La causa viaja en el error y acaba en el registro, nunca en el
    /// cuerpo.
    #[error("{0}")]
    BadGateway(String),

    /// El trabajo pedido no está en la ventana reciente.
    #[error("{0}")]
    JobNotFound(String),

    /// El trabajo ya no se puede cancelar: empezó o terminó.
    #[error("{0}")]
    JobNotCancellable(String),

    /// El preflight de Down bloqueó la ejecución sin tocar nada.
    #[error("{0}")]
    DownBlocked(String),

    /// La membresía cambió entre el plan de Down y su ejecución.
    #[error("{0}")]
    DownPlanChanged(String),

    /// La limpieza bloqueó por foto incompleta, sin tocar nada.
    #[error("{0}")]
    CleanupBlocked(String),

    /// La selección de limpieza ya no casa con lo elegible.
    #[error("{0}")]
    CleanupPlanChanged(String),

    /// El preflight de Build bloqueó la ejecución sin construir nada.
    #[error("{0}")]
    BuildBlocked(String),

    /// La membresía cambió entre el plan de Build y su ejecución.
    #[error("{0}")]
    BuildPlanChanged(String),

    /// El preflight de Update bloqueó la ejecución sin tocar nada.
    #[error("{0}")]
    UpdateBlocked(String),

    /// La membresía cambió entre el plan de Update y su ejecución.
    #[error("{0}")]
    UpdatePlanChanged(String),

    /// La vuelta atrás o su descarte bloquearon sin tocar nada.
    #[error("{0}")]
    RollbackBlocked(String),

    /// La membresía compartida cambió entre el plan de
    /// vuelta atrás y su ejecución.
    #[error("{0}")]
    RollbackPlanChanged(String),

    /// El preflight de política bloqueó la ejecución
    /// sin tocar nada.
    #[error("{0}")]
    AutoUpdateBlocked(String),

    /// La membresía o el defecto cambió entre el plan
    /// de política y su ejecución.
    #[error("{0}")]
    AutoUpdatePlanChanged(String),

    /// El temporizador nativo está degradado o su hora
    /// bloqueada, sin tocar nada.
    #[error("{0}")]
    TimerBlocked(String),

    /// La hora del temporizador no es válida.
    #[error("{0}")]
    TimerInvalid(String),

    /// La hora en solo lectura degradada, con su montaje.
    #[error("{reason}")]
    TimerReadOnly {
        /// Motivo en llano.
        reason: String,
        /// Montaje exacto que lo resuelve.
        missing_mount: String,
    },

    /// El contenedor no tiene ninguna shell de la lista.
    #[error("{0}")]
    TerminalNoShell(String),

    /// El contenedor no está en marcha.
    #[error("{0}")]
    TerminalNotRunning(String),

    /// El servicio ya tiene una terminal abierta.
    #[error("{0}")]
    TerminalAlreadyOpen(String),

    /// Ya hay cuatro terminales abiertas.
    #[error("{0}")]
    TerminalLimit(String),

    /// Podman no contesta o su capa está degradada.
    #[error("{0}")]
    TerminalUnavailable(String),

    /// Ajustes inválidos, con error por clave.
    #[error("ajustes inválidos")]
    SettingsInvalid(BTreeMap<String, String>),

    /// El archivo de ajustes cambió fuera desde la lectura.
    #[error("{0}")]
    SettingsConflict(String),

    /// Ajustes en solo lectura degradada, con su montaje.
    #[error("{reason}")]
    SettingsReadOnly {
        /// Motivo en llano.
        reason: String,
        /// Montaje exacto que lo resuelve.
        missing_mount: String,
    },

    /// La capa de systemd falló. Cada variante suya tiene su propia traducción.
    #[error(transparent)]
    Systemd(#[from] SystemdError),

    /// La creación de una quadlet falló. Cada variante tiene su traducción.
    #[error(transparent)]
    Quadlet(#[from] QuadletError),

    /// El guardado seguro falló. Cada variante tiene su traducción,
    /// con detalle estructurado cuando el desenlace lo necesita.
    #[error(transparent)]
    Editor(#[from] EditorError),

    /// La configuración no permite atender la petición.
    ///
    /// Por construcción sólo se puede disparar al atender una petición: el
    /// arranque no pasa por el router, así que un error de configuración aquí es
    /// un fallo del servidor.
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// Fallo interno: el detalle va al registro y al cliente le llega un mensaje
    /// genérico.
    #[error("{0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // El editor tiene desenlaces con detalle estructurado —el
        // contenido actual en conflicto, la salida del generador, la
        // copia tras una recarga fallida— y su traducción compone la
        // envoltura entera.
        let resto = match self {
            Self::Editor(causa) => return traducir_editor(causa).into_response(),
            Self::SettingsInvalid(errores) => {
                return ErrorResponse::con_detalle(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    CODE_SETTINGS_INVALID,
                    "ajustes inválidos: no se guardó nada",
                    serde_json::json!({ "fields": errores }),
                )
                .into_response();
            }
            Self::SettingsReadOnly {
                reason,
                missing_mount,
            } => {
                return ErrorResponse::con_detalle(
                    StatusCode::SERVICE_UNAVAILABLE,
                    CODE_SETTINGS_READ_ONLY,
                    reason,
                    serde_json::json!({ "missing_mount": missing_mount }),
                )
                .into_response();
            }
            Self::TimerReadOnly {
                reason,
                missing_mount,
            } => {
                return ErrorResponse::con_detalle(
                    StatusCode::SERVICE_UNAVAILABLE,
                    CODE_TIMER_READ_ONLY,
                    reason,
                    serde_json::json!({ "missing_mount": missing_mount }),
                )
                .into_response();
            }
            resto => resto,
        };

        let (status, code, message) = match resto {
            // El cliente necesita saber qué traía mal la petición: el motivo se
            // explica, y se repite a `debug` para que quede la traza del rechazo.
            Self::BadRequest(motivo) => {
                tracing::debug!(motivo = %motivo, "petición rechazada");
                (StatusCode::BAD_REQUEST, CODE_BAD_REQUEST, motivo)
            }
            Self::NotFound(motivo) => (StatusCode::NOT_FOUND, CODE_NOT_FOUND, motivo),
            Self::MethodNotAllowed(motivo) => (
                StatusCode::METHOD_NOT_ALLOWED,
                CODE_METHOD_NOT_ALLOWED,
                motivo,
            ),
            // El 401 explica que hace falta sesión, no por qué la que llegó no
            // vale: el detalle se queda en el registro de `session::verify`.
            Self::Unauthorized(motivo) => {
                tracing::debug!(motivo = %motivo, "petición sin sesión válida");
                (StatusCode::UNAUTHORIZED, CODE_UNAUTHORIZED, motivo)
            }
            Self::Forbidden(motivo) => {
                tracing::debug!(motivo = %motivo, "identidad fuera de la lista permitida");
                (StatusCode::FORBIDDEN, CODE_FORBIDDEN, motivo)
            }
            Self::HostNotAllowed(motivo) => {
                tracing::debug!(motivo = %motivo, "host no permitido");
                (StatusCode::FORBIDDEN, CODE_HOST_NOT_ALLOWED, motivo)
            }
            Self::OriginNotAllowed(motivo) => {
                tracing::debug!(motivo = %motivo, "origen no permitido");
                (StatusCode::FORBIDDEN, CODE_ORIGIN_NOT_ALLOWED, motivo)
            }
            Self::CsrfRejected(motivo) => {
                tracing::debug!(motivo = %motivo, "mutación rechazada por CSRF");
                (StatusCode::FORBIDDEN, CODE_CSRF_REJECTED, motivo)
            }
            Self::PayloadTooLarge(motivo) => (
                StatusCode::PAYLOAD_TOO_LARGE,
                CODE_PAYLOAD_TOO_LARGE,
                motivo,
            ),
            Self::ReauthRequired(motivo) => {
                tracing::debug!(motivo = %motivo, "acción delicada sin autenticación reciente");
                (StatusCode::FORBIDDEN, CODE_REAUTH_REQUIRED, motivo)
            }
            Self::ProtectedUnit(motivo) => {
                tracing::debug!(motivo = %motivo, "operación sobre la unidad propia bloqueada");
                (StatusCode::FORBIDDEN, CODE_PROTECTED_UNIT, motivo)
            }
            // El 502 no publica la causa del proveedor: es del operador y va al
            // registro.
            Self::BadGateway(causa) => {
                tracing::error!(error = %causa, "el proveedor de identidad falló");
                (
                    StatusCode::BAD_GATEWAY,
                    CODE_BAD_GATEWAY,
                    BAD_GATEWAY_MESSAGE.to_owned(),
                )
            }
            // El editor se tradujo arriba con su detalle; aquí no llega.
            Self::Editor(causa) => {
                tracing::error!(error = %causa, "error del editor sin traducir");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    CODE_INTERNAL,
                    INTERNAL_MESSAGE.to_owned(),
                )
            }
            Self::JobNotFound(motivo) => (StatusCode::NOT_FOUND, CODE_JOB_NOT_FOUND, motivo),
            Self::JobNotCancellable(motivo) => {
                (StatusCode::CONFLICT, CODE_JOB_NOT_CANCELLABLE, motivo)
            }
            Self::DownBlocked(motivo) => (StatusCode::CONFLICT, CODE_DOWN_BLOCKED, motivo),
            Self::DownPlanChanged(motivo) => (StatusCode::CONFLICT, CODE_DOWN_PLAN_CHANGED, motivo),
            Self::CleanupBlocked(motivo) => (StatusCode::CONFLICT, CODE_CLEANUP_BLOCKED, motivo),
            Self::CleanupPlanChanged(motivo) => {
                (StatusCode::CONFLICT, CODE_CLEANUP_PLAN_CHANGED, motivo)
            }
            Self::BuildBlocked(motivo) => (StatusCode::CONFLICT, CODE_BUILD_BLOCKED, motivo),
            Self::BuildPlanChanged(motivo) => {
                (StatusCode::CONFLICT, CODE_BUILD_PLAN_CHANGED, motivo)
            }
            Self::UpdateBlocked(motivo) => (StatusCode::CONFLICT, CODE_UPDATE_BLOCKED, motivo),
            Self::UpdatePlanChanged(motivo) => {
                (StatusCode::CONFLICT, CODE_UPDATE_PLAN_CHANGED, motivo)
            }
            Self::RollbackBlocked(motivo) => (StatusCode::CONFLICT, CODE_ROLLBACK_BLOCKED, motivo),
            Self::RollbackPlanChanged(motivo) => {
                (StatusCode::CONFLICT, CODE_ROLLBACK_PLAN_CHANGED, motivo)
            }
            Self::AutoUpdateBlocked(motivo) => {
                (StatusCode::CONFLICT, CODE_AUTO_UPDATE_BLOCKED, motivo)
            }
            Self::AutoUpdatePlanChanged(motivo) => {
                (StatusCode::CONFLICT, CODE_AUTO_UPDATE_PLAN_CHANGED, motivo)
            }
            Self::TimerBlocked(motivo) => (StatusCode::CONFLICT, CODE_TIMER_BLOCKED, motivo),
            Self::TimerInvalid(motivo) => {
                (StatusCode::UNPROCESSABLE_ENTITY, CODE_TIMER_INVALID, motivo)
            }
            Self::TerminalNoShell(motivo) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                CODE_TERMINAL_NO_SHELL,
                motivo,
            ),
            Self::TerminalNotRunning(motivo) => {
                (StatusCode::CONFLICT, CODE_TERMINAL_NOT_RUNNING, motivo)
            }
            Self::TerminalAlreadyOpen(motivo) => {
                (StatusCode::CONFLICT, CODE_TERMINAL_ALREADY_OPEN, motivo)
            }
            Self::TerminalLimit(motivo) => (StatusCode::CONFLICT, CODE_TERMINAL_LIMIT, motivo),
            Self::TerminalUnavailable(motivo) => (
                StatusCode::SERVICE_UNAVAILABLE,
                CODE_TERMINAL_UNAVAILABLE,
                motivo,
            ),
            Self::SettingsConflict(motivo) => {
                (StatusCode::CONFLICT, CODE_SETTINGS_CONFLICT, motivo)
            }
            // Traducidos arriba con su detalle; aquí no llegan.
            Self::SettingsInvalid(_)
            | Self::SettingsReadOnly { .. }
            | Self::TimerReadOnly { .. } => (
                StatusCode::INTERNAL_SERVER_ERROR,
                CODE_INTERNAL,
                INTERNAL_MESSAGE.to_owned(),
            ),
            Self::Systemd(causa) => traducir_systemd(causa),
            Self::Quadlet(causa) => traducir_quadlet(causa),
            Self::Config(causa) => {
                tracing::error!(error = %causa, "error de configuración al atender la petición");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    CODE_INTERNAL,
                    INTERNAL_MESSAGE.to_owned(),
                )
            }
            Self::Internal(causa) => {
                tracing::error!(error = %causa, "fallo interno al atender la petición");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    CODE_INTERNAL,
                    INTERNAL_MESSAGE.to_owned(),
                )
            }
        };

        ErrorResponse::new(status, code, message).into_response()
    }
}

/// Traduce un fallo del guardado seguro a su envoltura, con detalle.
///
/// La frontera es la de siempre con una excepción dicha: el detalle
/// publica lo que quien guarda ya podía ver —el contenido actual del
/// archivo que abrió, la salida del generador sobre su candidato, la
/// copia de su guardado— porque sin eso el desenlace no se puede
/// resolver desde el panel. Nunca viaja contenido al registro.
fn traducir_editor(causa: EditorError) -> ErrorResponse {
    match causa {
        EditorError::Quadlet(causa) => {
            let (status, code, message) = traducir_quadlet(causa);
            ErrorResponse::new(status, code, message)
        }
        EditorError::Conflicto { actual, huella } => ErrorResponse::con_detalle(
            StatusCode::CONFLICT,
            CODE_CONTENT_CONFLICT,
            "el archivo cambió en disco desde que se abrió: revisa la diferencia              y vuelve a guardar sobre lo que hay",
            serde_json::json!({
                "current_content": actual,
                "current_fingerprint": huella,
            }),
        ),
        EditorError::NoValida { salida, file_name } => {
            let mut detalle = serde_json::Map::new();
            detalle.insert(
                "generator_output".to_owned(),
                serde_json::Value::String(salida),
            );
            if let Some(file_name) = file_name {
                detalle.insert("file_name".to_owned(), serde_json::Value::String(file_name));
            }
            ErrorResponse::con_detalle(
                StatusCode::UNPROCESSABLE_ENTITY,
                CODE_GENERATOR_REJECTED,
                "el generador Quadlet rechazó el contenido y ningún archivo se escribió",
                serde_json::Value::Object(detalle),
            )
        }
        EditorError::GeneradorNoAlcanzable {
            motivo,
            ruta,
            buscadas,
        } => {
            tracing::warn!(motivo = %motivo, "guardado bloqueado sin generador alcanzable");
            ErrorResponse::con_detalle(
                StatusCode::SERVICE_UNAVAILABLE,
                CODE_GENERATOR_UNAVAILABLE,
                motivo,
                serde_json::json!({
                    "configured_path": ruta.map(|ruta| ruta.display().to_string()),
                    "searched_paths": buscadas
                        .iter()
                        .map(|ruta| ruta.display().to_string())
                        .collect::<Vec<_>>(),
                }),
            )
        }
        EditorError::CopiaImposible { motivo } => {
            tracing::error!(motivo = %motivo, "guardado bloqueado sin copia previa posible");
            ErrorResponse::new(
                StatusCode::SERVICE_UNAVAILABLE,
                CODE_BACKUP_UNAVAILABLE,
                motivo,
            )
        }
        EditorError::RecargaFallida {
            copia,
            huella,
            causa,
        } => {
            tracing::error!(
                error = %causa,
                "la recarga falló con el archivo ya guardado"
            );
            ErrorResponse::con_detalle(
                StatusCode::BAD_GATEWAY,
                CODE_RELOAD_FAILED_AFTER_SAVE,
                "el archivo quedó guardado pero la recarga de systemd falló:                  la copia previa quedó listada para restaurar",
                serde_json::json!({
                    "backup_id": copia,
                    "fingerprint": huella,
                }),
            )
        }
        EditorError::ContenidoDemasiadoGrande { tamano, limite } => ErrorResponse::con_detalle(
            StatusCode::PAYLOAD_TOO_LARGE,
            CODE_CONTENT_TOO_LARGE,
            format!("el contenido ocupa {tamano} bytes y el límite de edición es {limite}"),
            serde_json::json!({ "size": tamano, "limit": limite }),
        ),
        EditorError::NoEsArchivoRegular { file_name } => {
            tracing::debug!(fichero = %file_name, "lo pedido no es un archivo regular");
            ErrorResponse::new(
                StatusCode::CONFLICT,
                CODE_NOT_A_REGULAR_FILE,
                "eso no es un archivo regular: no se abre ni se guarda por el editor",
            )
        }
        EditorError::NoUtf8 { file_name } => {
            tracing::debug!(fichero = %file_name, "el archivo no es texto UTF-8");
            ErrorResponse::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                CODE_NOT_UTF8,
                "el archivo no es texto UTF-8 y no se abre en el editor",
            )
        }
        EditorError::CopiaNoEncontrada => ErrorResponse::new(
            StatusCode::NOT_FOUND,
            CODE_BACKUP_NOT_FOUND,
            "la copia previa no existe para este archivo",
        ),
        EditorError::CopiaInvalida { motivo } => {
            tracing::error!(motivo = %motivo, "la copia previa no se puede restaurar");
            ErrorResponse::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                CODE_BACKUP_INVALID,
                motivo,
            )
        }
        EditorError::ReferenciaNoEncontrada => ErrorResponse::new(
            StatusCode::NOT_FOUND,
            CODE_REFERENCE_NOT_FOUND,
            "ningún archivo descubierto declara ese referenciado",
        ),
        EditorError::ReferenciaNoEditable {
            motivo,
            ruta,
            montaje,
        } => {
            tracing::debug!(motivo = %motivo, "referenciado declarado no editable");
            let mut detalle = serde_json::Map::new();
            detalle.insert(
                "reason".to_owned(),
                serde_json::Value::String(motivo.clone()),
            );
            if let Some(ruta) = ruta {
                detalle.insert("path".to_owned(), serde_json::Value::String(ruta));
            }
            if let Some(montaje) = montaje {
                detalle.insert(
                    "missing_mount".to_owned(),
                    serde_json::Value::String(montaje),
                );
            }
            ErrorResponse::con_detalle(
                StatusCode::CONFLICT,
                CODE_REFERENCE_NOT_EDITABLE,
                motivo,
                serde_json::Value::Object(detalle),
            )
        }
        EditorError::BloqueoEtiqueta { file_name, motivo } => {
            tracing::debug!(motivo = %motivo, "mover o renombrar bloqueado");
            let mut detalle = serde_json::Map::new();
            detalle.insert(
                "reason".to_owned(),
                serde_json::Value::String(motivo.clone()),
            );
            if let Some(file_name) = file_name {
                detalle.insert("file_name".to_owned(), serde_json::Value::String(file_name));
            }
            ErrorResponse::con_detalle(
                StatusCode::CONFLICT,
                CODE_CARD_MOVE_BLOCKED,
                motivo,
                serde_json::Value::Object(detalle),
            )
        }
        EditorError::ConflictoConjunto {
            file_name,
            motivo,
            huella,
        } => ErrorResponse::con_detalle(
            StatusCode::CONFLICT,
            CODE_CONTENT_CONFLICT,
            format!(
                "{file_name} cambió desde el plan y no se escribió ningún archivo:                  vuelve a pedir el plan"
            ),
            serde_json::json!({
                "file_name": file_name,
                "reason": motivo,
                "current_fingerprint": huella,
            }),
        ),
        EditorError::ParcialEtiqueta {
            fallo,
            motivo,
            restaurados,
            no_restaurados,
            copias,
        } => {
            tracing::error!(
                fichero = %fallo,
                restaurados = ?restaurados,
                sin_restaurar = ?no_restaurados,
                "escritura múltiple parcial"
            );
            let mensaje = if no_restaurados.is_empty() {
                format!(
                    "la escritura quedó parcial al fallar {fallo} y lo escrito se                      restauró: {motivo}"
                )
            } else {
                format!(
                    "la escritura quedó parcial al fallar {fallo} y no todo se pudo                      restaurar: las copias previas quedaron listadas"
                )
            };
            ErrorResponse::con_detalle(
                StatusCode::BAD_GATEWAY,
                CODE_PARTIAL_CARD_MOVE,
                mensaje,
                serde_json::json!({
                    "failed_file": fallo,
                    "reason": motivo,
                    "restored": restaurados,
                    "not_restored": no_restaurados,
                    "backups": copias
                        .iter()
                        .map(|(file_name, backup_id)| serde_json::json!({
                            "file_name": file_name,
                            "backup_id": backup_id,
                        }))
                        .collect::<Vec<_>>(),
                }),
            )
        }
        EditorError::BloqueoPolitica { file_name, motivo } => {
            tracing::debug!(motivo = %motivo, "cambio de política bloqueado");
            let mut detalle = serde_json::Map::new();
            detalle.insert(
                "reason".to_owned(),
                serde_json::Value::String(motivo.clone()),
            );
            if let Some(file_name) = file_name {
                detalle.insert("file_name".to_owned(), serde_json::Value::String(file_name));
            }
            ErrorResponse::con_detalle(
                StatusCode::CONFLICT,
                CODE_AUTO_UPDATE_BLOCKED,
                motivo,
                serde_json::Value::Object(detalle),
            )
        }
        EditorError::ParcialPolitica(detalle) => {
            let crate::editor::ParcialPoliticaDetalle {
                fallo,
                motivo,
                restaurados,
                no_restaurados,
                copias,
            } = *detalle;
            tracing::error!(
                fichero = %fallo,
                restaurados = ?restaurados,
                sin_restaurar = ?no_restaurados,
                "escritura de política parcial"
            );
            let mensaje = if no_restaurados.is_empty() {
                format!(
                    "la escritura de política quedó parcial al fallar {fallo} y lo escrito se restauró: {motivo}"
                )
            } else {
                format!(
                    "la escritura de política quedó parcial al fallar {fallo} y no todo se pudo restaurar: las copias previas quedaron listadas"
                )
            };
            ErrorResponse::con_detalle(
                StatusCode::BAD_GATEWAY,
                CODE_PARTIAL_AUTO_UPDATE,
                mensaje,
                serde_json::json!({
                    "failed_file": fallo,
                    "reason": motivo,
                    "restored": restaurados,
                    "not_restored": no_restaurados,
                    "backups": copias
                        .iter()
                        .map(|(file_name, backup_id)| serde_json::json!({
                            "file_name": file_name,
                            "backup_id": backup_id,
                        }))
                        .collect::<Vec<_>>(),
                }),
            )
        }
        EditorError::BloqueoBorrado {
            file_name,
            motivo,
            usados,
        } => {
            tracing::debug!(motivo = %motivo, "borrado bloqueado");
            let mut detalle = serde_json::Map::new();
            detalle.insert(
                "reason".to_owned(),
                serde_json::Value::String(motivo.clone()),
            );
            if let Some(file_name) = file_name {
                detalle.insert("file_name".to_owned(), serde_json::Value::String(file_name));
            }
            if !usados.is_empty() {
                detalle.insert(
                    "used_by".to_owned(),
                    serde_json::to_value(&usados).unwrap_or(serde_json::Value::Null),
                );
            }
            ErrorResponse::con_detalle(
                StatusCode::CONFLICT,
                CODE_DELETE_BLOCKED,
                motivo,
                serde_json::Value::Object(detalle),
            )
        }
        EditorError::ParcialBorrado(parcial) => {
            let crate::editor::ParcialDeBorrado {
                fallo,
                motivo,
                borrados,
                quedan,
                copias,
                recargada,
            } = *parcial;
            tracing::error!(
                fichero = %fallo,
                borrados = ?borrados,
                quedan = ?quedan,
                "borrado de archivos parcial"
            );
            ErrorResponse::con_detalle(
                StatusCode::BAD_GATEWAY,
                CODE_PARTIAL_DELETE,
                format!(
                    "el borrado quedó parcial al fallar {fallo}: las copias previas                      quedaron listadas"
                ),
                serde_json::json!({
                    "failed_file": fallo,
                    "reason": motivo,
                    "deleted": borrados,
                    "remaining": quedan,
                    "reloaded": recargada,
                    "backups": copias
                        .iter()
                        .map(|(file_name, backup_id)| serde_json::json!({
                            "file_name": file_name,
                            "backup_id": backup_id,
                        }))
                        .collect::<Vec<_>>(),
                }),
            )
        }
        EditorError::RecargaFallidaBorrado {
            borrados,
            copias,
            causa,
        } => {
            tracing::error!(
                error = %causa,
                "la recarga falló con los archivos ya borrados"
            );
            ErrorResponse::con_detalle(
                StatusCode::BAD_GATEWAY,
                CODE_RELOAD_FAILED_AFTER_DELETE,
                "los archivos quedaron borrados pero la recarga de systemd falló:                  las copias previas quedaron listadas",
                serde_json::json!({
                    "deleted": borrados,
                    "backups": copias
                        .iter()
                        .map(|(file_name, backup_id)| serde_json::json!({
                            "file_name": file_name,
                            "backup_id": backup_id,
                        }))
                        .collect::<Vec<_>>(),
                }),
            )
        }
        EditorError::RecargaFallidaConjunto { copias, causa } => {
            tracing::error!(
                error = %causa,
                "la recarga falló con los archivos del conjunto ya escritos"
            );
            ErrorResponse::con_detalle(
                StatusCode::BAD_GATEWAY,
                CODE_RELOAD_FAILED_AFTER_SAVE,
                "los archivos quedaron escritos pero la recarga de systemd falló:                  las copias previas quedaron listadas para restaurar",
                serde_json::json!({
                    "backups": copias
                        .iter()
                        .map(|(file_name, backup_id)| serde_json::json!({
                            "file_name": file_name,
                            "backup_id": backup_id,
                        }))
                        .collect::<Vec<_>>(),
                }),
            )
        }
    }
}

/// Traduce un fallo de la capa de systemd al código y el mensaje que le tocan.
///
/// La frontera es la que separa «lo que pidió quien llama está mal» de «el
/// sistema no pudo»: una unidad que no existe es un `404`; que el gestor diga
/// que **no** a la operación —enmascarada, no cargable, transacción destructiva—
/// es un `502`, y una operación que no llega a su estado, otro `502`: en los dos
/// el fallo está en el gestor, no en podpot. Un bus que no contesta es un `503`,
/// porque la petición está bien y lo que falta es poder atenderla ahora.
///
/// Los `5xx` publican un mensaje propio que **nombra la unidad** y no copia ni el
/// texto de la causa ni el resultado crudo del job.
fn traducir_systemd(causa: SystemdError) -> (StatusCode, &'static str, String) {
    match causa {
        SystemdError::UnitNotFound { unit } => (
            StatusCode::NOT_FOUND,
            CODE_UNIT_NOT_FOUND,
            format!("la unidad `{unit}` no existe"),
        ),
        SystemdError::InvalidUnitName { name } => {
            // El valor que llegó se queda en el registro: un `4xx` explica el
            // motivo nombrando el campo, no repitiendo lo que mandó quien llama.
            tracing::debug!(nombre = %name, "nombre de unidad rechazado");

            (
                StatusCode::BAD_REQUEST,
                CODE_BAD_REQUEST,
                "el nombre de unidad no es un nombre de systemd válido".to_owned(),
            )
        }
        SystemdError::OperationFailed {
            unit,
            action,
            result,
        } => {
            tracing::error!(
                unit = %unit,
                accion = action,
                resultado = %result,
                "systemd no llevó la unidad al estado pedido"
            );

            (
                StatusCode::BAD_GATEWAY,
                CODE_SYSTEMD_OPERATION_FAILED,
                format!("no se pudo completar la operación sobre la unidad `{unit}`"),
            )
        }
        SystemdError::UnitRejected { unit, causa } => {
            tracing::error!(
                unit = %unit,
                error = %causa,
                "el gestor de systemd rechazó la operación"
            );

            (
                StatusCode::BAD_GATEWAY,
                CODE_SYSTEMD_UNIT_REJECTED,
                format!("el gestor de systemd rechazó la operación sobre la unidad `{unit}`"),
            )
        }
        SystemdError::TimedOut { unit } => {
            tracing::error!(unit = %unit, "la operación de systemd no terminó en plazo");

            (
                StatusCode::GATEWAY_TIMEOUT,
                CODE_SYSTEMD_TIMEOUT,
                format!("la operación sobre la unidad `{unit}` no terminó a tiempo"),
            )
        }
        SystemdError::ReloadFailed { causa } => {
            tracing::error!(
                error = %causa,
                "el gestor de systemd no pudo recargar su configuración"
            );

            (
                StatusCode::BAD_GATEWAY,
                CODE_SYSTEMD_RELOAD_FAILED,
                "el gestor de systemd no pudo recargar su configuración".to_owned(),
            )
        }
        SystemdError::Transport { causa } => {
            tracing::error!(error = %causa, "no se pudo hablar con el gestor de systemd del usuario");

            (
                StatusCode::SERVICE_UNAVAILABLE,
                CODE_SYSTEMD_UNAVAILABLE,
                SYSTEMD_UNAVAILABLE_MESSAGE.to_owned(),
            )
        }
    }
}

/// Traduce un fallo de la creación de una quadlet.
///
/// La frontera es la misma que en systemd: lo que quien llama puede arreglar
/// —un nombre que ya está en uso, un nombre o un tipo que no valen— sale con su
/// `4xx` y **sin** repetir el valor que llegó; lo que falla del lado del servidor
/// —la escritura, el registro— sale con el mensaje genérico del `500` y el
/// detalle se queda en el registro —la ruta del fichero no se publica—. Los
/// fallos de systemd se delegan en [`traducir_systemd`], que ya los clasifica.
fn traducir_quadlet(causa: QuadletError) -> (StatusCode, &'static str, String) {
    match causa {
        QuadletError::Duplicate { file_name } => {
            tracing::debug!(fichero = %file_name, "la quadlet ya existe");

            (
                StatusCode::CONFLICT,
                CODE_DUPLICATE,
                "ya existe una quadlet con ese nombre en el directorio de quadlets".to_owned(),
            )
        }
        QuadletError::InvalidName { stem } => {
            tracing::debug!(nombre = %stem, "nombre de quadlet rechazado");

            (
                StatusCode::BAD_REQUEST,
                CODE_INVALID_NAME,
                "el nombre de la quadlet no es válido".to_owned(),
            )
        }
        QuadletError::InvalidKind { kind } => {
            tracing::debug!(tipo = %kind, "tipo de quadlet rechazado");

            (
                StatusCode::BAD_REQUEST,
                CODE_INVALID_KIND,
                "el tipo de quadlet no es de los que se pueden crear: se espera \
                 `container`, `volume`, `network`, `image` o `build`"
                    .to_owned(),
            )
        }
        QuadletError::WriteFailed { file_name, causa } => {
            tracing::error!(fichero = %file_name, error = %causa, "no se pudo escribir la quadlet");

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                CODE_WRITE_FAILED,
                INTERNAL_MESSAGE.to_owned(),
            )
        }
        QuadletError::ReadFailed { file_name, causa } => {
            tracing::error!(fichero = %file_name, error = %causa, "no se pudo leer la quadlet");

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                CODE_READ_FAILED,
                INTERNAL_MESSAGE.to_owned(),
            )
        }
        QuadletError::NotFound { file_name } => {
            tracing::debug!(fichero = %file_name, "la quadlet no existe");

            (
                StatusCode::NOT_FOUND,
                CODE_NOT_FOUND,
                "no existe una quadlet con ese nombre en el directorio de quadlets".to_owned(),
            )
        }
        QuadletError::Systemd(causa) => traducir_systemd(causa),
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    use crate::test_support::body_json;

    use super::{AppError, INTERNAL_MESSAGE, SYSTEMD_UNAVAILABLE_MESSAGE, SystemdError};
    use crate::quadlet::QuadletError;

    /// Requisito «Envoltura JSON única»: un rechazo de la petición explica su
    /// motivo y viaja con la envoltura de error.
    #[tokio::test]
    async fn una_peticion_invalida_da_400_con_el_motivo() {
        let respuesta =
            AppError::BadRequest("la acción `saltar` no existe".to_owned()).into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "bad_request");
        assert_eq!(cuerpo["error"]["message"], "la acción `saltar` no existe");
        assert!(
            cuerpo.get("data").is_none(),
            "un error no puede traer datos: {cuerpo}"
        );
    }

    /// Escenario «Recurso desconocido»: `404` con la envoltura y un error
    /// descriptivo.
    #[tokio::test]
    async fn un_recurso_desconocido_da_404_con_la_envoltura() {
        let respuesta =
            AppError::NotFound("la ruta solicitada no existe".to_owned()).into_response();

        assert_eq!(respuesta.status(), StatusCode::NOT_FOUND);

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "not_found");
    }

    /// Escenario «Método no permitido»: `405` con la misma envoltura.
    #[tokio::test]
    async fn un_metodo_no_permitido_da_405_con_la_envoltura() {
        let respuesta =
            AppError::MethodNotAllowed("método no permitido".to_owned()).into_response();

        assert_eq!(respuesta.status(), StatusCode::METHOD_NOT_ALLOWED);

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// Escenario «Unidad inexistente»: el error nombra la unidad y **no** filtra
    /// detalles internos.
    #[tokio::test]
    async fn una_unidad_inexistente_da_404_nombrando_la_unidad() {
        let respuesta = AppError::Systemd(SystemdError::UnitNotFound {
            unit: "fantasma.service".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::NOT_FOUND);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "unit_not_found");
        assert!(
            cuerpo["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("fantasma.service"),
            "el error tiene que nombrar la unidad: {cuerpo}"
        );
    }

    /// Un nombre de unidad que no lo es se rechaza como entrada, no como recurso
    /// ausente.
    #[tokio::test]
    async fn un_nombre_de_unidad_invalido_da_400() {
        let respuesta = AppError::Systemd(SystemdError::InvalidUnitName {
            name: "lo-que-sea".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "bad_request");
    }

    /// Requisito «Apagado ordenado»/trampa de D-Bus: un fallo de transporte llega
    /// como `503` genérico, sin object paths ni texto de la biblioteca.
    #[tokio::test]
    async fn un_fallo_de_transporte_no_filtra_object_paths() {
        let objeto = "/org/freedesktop/systemd1/unit/fantasma_2eservice";
        let respuesta = AppError::Systemd(SystemdError::Transport {
            causa: Box::new(std::io::Error::other(format!(
                "did not receive a reply for {objeto}"
            ))),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::SERVICE_UNAVAILABLE);

        let texto = serde_json::to_string(&body_json(respuesta).await).expect("el cuerpo es JSON");

        assert!(
            !texto.contains("systemd1"),
            "el 503 publicó el object path de D-Bus: {texto}"
        );
        assert!(
            !texto.contains("did not receive a reply"),
            "el 503 publicó el texto de la biblioteca: {texto}"
        );

        let cuerpo: serde_json::Value =
            serde_json::from_str(&texto).expect("el cuerpo es un objeto JSON");

        assert_eq!(cuerpo["error"]["code"], "systemd_unavailable");
        assert_eq!(cuerpo["error"]["message"], SYSTEMD_UNAVAILABLE_MESSAGE);
    }

    /// Un nombre de unidad inválido da `400` y **no** repite el valor que llegó:
    /// un `4xx` explica el motivo nombrando el campo, no devolviendo la entrada.
    #[tokio::test]
    async fn un_nombre_de_unidad_invalido_no_repite_el_valor() {
        let respuesta = AppError::Systemd(SystemdError::InvalidUnitName {
            name: "  <script>alert(1)</script>.service".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

        let texto = serde_json::to_string(&body_json(respuesta).await).expect("el cuerpo es JSON");

        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&texto).expect("es JSON")["error"]["code"],
            "bad_request"
        );
        assert!(
            !texto.contains("script"),
            "el 400 repitió el valor que llegó: {texto}"
        );
    }

    /// Un gestor que rechaza la operación da `502` nombrando la unidad, sin
    /// publicar la negativa del gestor.
    #[tokio::test]
    async fn un_rechazo_del_gestor_da_502_sin_filtrar_la_causa() {
        let respuesta = AppError::Systemd(SystemdError::UnitRejected {
            unit: "centinela-db.service".to_owned(),
            causa: Box::new(std::io::Error::other(
                "org.freedesktop.systemd1.UnitMasked: Unit is masked",
            )),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_GATEWAY);

        let texto = serde_json::to_string(&body_json(respuesta).await).expect("el cuerpo es JSON");

        assert!(texto.contains("centinela-db.service"), "{texto}");
        assert!(
            !texto.contains("UnitMasked"),
            "el 502 publicó la negativa del gestor: {texto}"
        );
    }

    /// Un fallo interno no publica su causa: el detalle va al registro.
    #[tokio::test]
    async fn un_fallo_interno_no_publica_la_causa() {
        let respuesta =
            AppError::Internal("la consulta falló en /srv/podpot/data/podpot.db".to_owned())
                .into_response();

        assert_eq!(respuesta.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "internal");
        assert_eq!(cuerpo["error"]["message"], INTERNAL_MESSAGE);
    }

    /// Un fallo del gestor de systemd que no es «no existe» no se confunde con un
    /// `5xx` del propio podpot: la culpa es de la unidad que no llegó a su estado.
    #[tokio::test]
    async fn una_operacion_que_no_llega_a_su_estado_da_502() {
        let respuesta = AppError::Systemd(SystemdError::OperationFailed {
            unit: "rota.service".to_owned(),
            action: "start",
            result: "failed".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_GATEWAY);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "systemd_operation_failed");
        assert_eq!(
            cuerpo["error"]["message"],
            "no se pudo completar la operación sobre la unidad `rota.service`",
            "el 502 nombra la unidad y no repite el resultado crudo del job: {cuerpo}"
        );
    }

    /// Y una operación que no termina en plazo lo dice con un `504`.
    #[tokio::test]
    async fn una_operacion_que_no_termina_en_plazo_da_504() {
        let respuesta = AppError::Systemd(SystemdError::TimedOut {
            unit: "lenta.service".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::GATEWAY_TIMEOUT);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "systemd_timeout");
        assert!(
            cuerpo["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .contains("lenta.service"),
            "el error tiene que nombrar la unidad: {cuerpo}"
        );
    }

    /// Una recarga que el gestor no pudo hacer es un `502` sin publicar la causa.
    #[tokio::test]
    async fn una_recarga_fallida_da_502_sin_filtrar_la_causa() {
        let respuesta = AppError::Systemd(SystemdError::ReloadFailed {
            causa: Box::new(std::io::Error::other(
                "org.freedesktop.systemd1.TooManyJobs: no hay sitio para el job",
            )),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_GATEWAY);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "systemd_reload_failed");
        assert!(
            !cuerpo.to_string().contains("TooManyJobs"),
            "el 502 no puede publicar la causa del gestor: {cuerpo}"
        );
    }

    /// Escenario «Fallo de escritura»: `500` con el mensaje genérico y **sin**
    /// publicar la ruta del fichero.
    #[tokio::test]
    async fn un_fallo_de_escritura_da_500_sin_publicar_la_ruta() {
        let respuesta = AppError::Quadlet(QuadletError::WriteFailed {
            file_name: "web.container".to_owned(),
            causa: std::io::Error::other("permiso denegado en /home/tester/.config"),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "write_failed");
        assert_eq!(cuerpo["error"]["message"], INTERNAL_MESSAGE);
        assert!(
            !cuerpo.to_string().contains("/home/tester"),
            "el 500 no puede publicar la ruta del fichero: {cuerpo}"
        );
    }

    /// Un nombre de quadlet inválido es un `400` que no repite el valor.
    #[tokio::test]
    async fn un_nombre_de_quadlet_invalido_da_400_sin_repetir_el_valor() {
        let respuesta = AppError::Quadlet(QuadletError::InvalidName {
            stem: "../escape".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "invalid_name");
        assert!(
            !cuerpo.to_string().contains("escape"),
            "el 400 repitió el valor que llegó: {cuerpo}"
        );
    }

    /// Escenario «Nombre duplicado»: un `409`.
    #[tokio::test]
    async fn un_nombre_duplicado_da_409() {
        let respuesta = AppError::Quadlet(QuadletError::Duplicate {
            file_name: "web.container".to_owned(),
        })
        .into_response();

        assert_eq!(respuesta.status(), StatusCode::CONFLICT);

        let cuerpo = body_json(respuesta).await;

        assert_eq!(cuerpo["error"]["code"], "duplicate");
    }
}

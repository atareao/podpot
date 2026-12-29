//! La API del modelo: `GET /api/v1/model` y su canal en vivo.
//!
//! La instantánea se reconstruye en cada petición uniendo archivos,
//! systemd y Podman. Una capa caída no es un error HTTP: viaja
//! declarada como degradada dentro de la instantánea, porque el panel
//! tiene que enseñar la casa con la capa que falta marcada, no una
//! pantalla de error entera.
//!
//! El canal empuja instantáneas completas reconstruidas: el primer
//! evento al conectar y uno nuevo tras
//! cada aviso —cambio de unidad oído por el fan-out o acción
//! conocida de podpot—. Al reconectar se reconstruye de nuevo; una
//! instantánea vieja nunca se enseña como actual.

use std::time::Duration;

use axum::extract::{Extension, Path, State};
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::stream::{self, Stream};
use tokio::sync::{broadcast, watch};

use serde::Serialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::error::AppError;
use crate::modelo::{self, Discrepancia, InstantaneaModelo, Recurso, Servicio};
use crate::state::AppState;
use crate::systemd::{SystemdError, UnitAction, UnitName};

/// El nombre del evento que viaja por el flujo del modelo.
const EVENTO: &str = "model";

/// Cuánto espera el cliente antes de reconectar si el flujo se corta.
const RETRY: Duration = Duration::from_secs(3);

/// Cada cuánto se manda un latido cuando no hay nada que contar.
const LATIDO: Duration = Duration::from_secs(15);

/// `GET /api/v1/model` — la instantánea completa, reconstruida ahora.
pub async fn instantanea(
    State(state): State<AppState>,
) -> Result<ApiResponse<InstantaneaModelo>, AppError> {
    Ok(ApiResponse::new(construir(&state).await))
}

/// `GET /api/v1/model/stream` — la instantánea, en vivo.
///
/// La suscripción va antes de construir la inicial: un cambio entre
/// la construcción y la suscripción no puede
/// perderse. La inicial nunca falla por una capa caída, así que el
/// flujo abre siempre tras el gate.
pub async fn stream(
    State(state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static>, AppError> {
    let avisos = state.avisos_modelo.subscribe();
    let inicial = construir(&state).await;

    Ok(flujo(inicial, avisos, state.apagado.clone(), state, LATIDO))
}

/// Reconstruye la instantánea desde el estado compartido.
async fn construir(state: &AppState) -> InstantaneaModelo {
    modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await
}

/// Compone la respuesta SSE: inicial primero, reconstruida tras aviso.
fn flujo(
    inicial: InstantaneaModelo,
    avisos: broadcast::Receiver<()>,
    apagado: watch::Receiver<bool>,
    state: AppState,
    latido: Duration,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    Sse::new(instantaneas(inicial, avisos, apagado, state))
        .keep_alive(KeepAlive::new().interval(latido).text("latido"))
}

/// El flujo de eventos del modelo.
fn instantaneas(
    inicial: InstantaneaModelo,
    avisos: broadcast::Receiver<()>,
    apagado: watch::Receiver<bool>,
    state: AppState,
) -> impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static {
    stream::unfold(
        (Some(inicial), avisos, apagado, state),
        |(mut pendiente, mut avisos, mut apagado, state)| async move {
            if let Some(instantanea) = pendiente.take() {
                return Some((evento(instantanea), (pendiente, avisos, apagado, state)));
            }

            loop {
                let seguir = tokio::select! {
                    biased;

                    cierre = apagado.wait_for(|apagado| *apagado) => {
                        let _ = cierre;
                        false
                    }
                    aviso = avisos.recv() => match aviso {
                        Ok(()) => true,
                        // Avisos perdidos por atraso: la reconstrucción
                        // es entera, así que el siguiente pone al día.
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => false,
                    },
                };

                if !seguir {
                    return None;
                }

                let instantanea = construir(&state).await;
                return Some((evento(instantanea), (pendiente, avisos, apagado, state)));
            }
        },
    )
}

/// Traduce una instantánea a evento SSE con la envoltura `{data}`.
fn evento(instantanea: InstantaneaModelo) -> Result<Event, std::io::Error> {
    let cuerpo = serde_json::to_string(&ApiResponse::new(instantanea)).map_err(|error| {
        tracing::error!(%error, "no se pudo serializar la instantánea del modelo");
        std::io::Error::other(error)
    })?;

    Ok(Event::default().event(EVENTO).retry(RETRY).data(cuerpo))
}

/// El resultado de accionar un elemento: servicio o recurso.
#[derive(Debug, Serialize)]
pub struct ResultadoElemento {
    /// Identidad del elemento: su nombre de archivo.
    pub id: String,
    /// Unidad accionada o que se habría accionado.
    pub unit: String,
    /// `ok`, `error`, `blocked` o `skipped`.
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

/// El resultado de una acción de tarjeta o de entidad.
///
/// El desenlace nunca resume de más: `partial` si unos elementos
/// salieron y otros no, `blocked` si el preflight impidió ejecutar
/// nada y `failed` si todo lo intentado falló.
#[derive(Debug, Serialize)]
pub struct ResultadoAccionModelo {
    /// `start`, `stop` o `restart`.
    pub action: String,
    /// `card` o `entity`.
    pub target_type: String,
    /// Identidad de la tarjeta o del archivo accionado.
    pub target_id: String,
    /// `ok`, `partial`, `failed` o `blocked`.
    pub outcome: String,
    /// Un resultado por elemento, en orden de ejecución.
    pub results: Vec<ResultadoElemento>,
}

/// La vista común de un servicio o recurso para accionar.
struct Vista<'a> {
    id: &'a str,
    unidad: &'a str,
    valido: bool,
    bloqueado: bool,
    cargada: Option<bool>,
    origen_casa: Option<bool>,
    protegido: bool,
    discrepancias: &'a [Discrepancia],
}

impl<'a> From<&'a Servicio> for Vista<'a> {
    fn from(servicio: &'a Servicio) -> Self {
        Self {
            id: &servicio.id,
            unidad: &servicio.systemd.expected_unit,
            valido: servicio.file.valid,
            bloqueado: servicio.blocked,
            cargada: servicio.systemd.loaded,
            origen_casa: servicio.systemd.origin_matches,
            protegido: servicio.protected,
            discrepancias: &servicio.discrepancies,
        }
    }
}

impl<'a> From<&'a Recurso> for Vista<'a> {
    fn from(recurso: &'a Recurso) -> Self {
        Self {
            id: &recurso.id,
            unidad: &recurso.systemd.expected_unit,
            valido: recurso.file.valid,
            bloqueado: recurso.blocked,
            cargada: recurso.systemd.loaded,
            origen_casa: recurso.systemd.origin_matches,
            protegido: false,
            discrepancias: &recurso.discrepancies,
        }
    }
}

/// Códigos de discrepancia que impiden actuar con seguridad.
const CODIGOS_QUE_BLOQUEAN: &[&str] = &[
    "name_conflict",
    "ambiguous_reference",
    "broken_reference",
    "unsupported_reference",
    "invalid_file",
];

/// El bloqueo de un elemento, si lo hay: código y motivo escrito.
///
/// El orden es el de las guardas de la casa: primero la unidad propia
/// —pararla no se puede ni reautenticando, reiniciarla pide step-up— y
/// después lo que el modelo sabe: archivo con error, discrepancia que
/// bloquea, unidad no cargada o de otra procedencia y capa caída.
fn bloqueo(
    vista: &Vista<'_>,
    accion: UnitAction,
    identidad: Option<&SessionIdentity>,
) -> Option<(String, String)> {
    if vista.protegido {
        match accion {
            UnitAction::Stop => {
                return Some((
                    "protected_unit".to_owned(),
                    "esta es la unidad de podpot y no se puede parar desde el panel".to_owned(),
                ));
            }
            UnitAction::Restart => {
                if exigir_autenticacion_reciente(identidad).is_err() {
                    return Some((
                        "reauth_required".to_owned(),
                        "reiniciar la unidad de podpot exige reautenticarse: la autenticación tiene más de 15 minutos".to_owned(),
                    ));
                }
            }
            UnitAction::Start => {}
        }
    }

    if !vista.valido || vista.bloqueado {
        let marca = vista
            .discrepancias
            .iter()
            .find(|d| CODIGOS_QUE_BLOQUEAN.contains(&d.code.as_str()));
        return Some(match marca {
            Some(marca) => (marca.code.clone(), marca.message.clone()),
            None => (
                "action_blocked".to_owned(),
                format!("{} está bloqueado por una discrepancia", vista.id),
            ),
        });
    }

    match (vista.cargada, vista.origen_casa) {
        (None, _) => Some((
            "layer_unavailable".to_owned(),
            "la capa systemd no respondió: no se acciona a ciegas".to_owned(),
        )),
        (Some(false), _) | (_, Some(false)) => Some((
            "unit_not_loaded".to_owned(),
            format!(
                "la unidad {} no está cargada desde {}: pendiente de daemon-reload",
                vista.unidad, vista.id
            ),
        )),
        _ => None,
    }
}

/// Código y mensaje publicables de un fallo de systemd, sin causa cruda.
fn fallo_publicable(error: &SystemdError, unidad: &str) -> (String, String) {
    match error {
        SystemdError::UnitNotFound { .. } => (
            "unit_not_found".to_owned(),
            format!("la unidad `{unidad}` no existe"),
        ),
        SystemdError::OperationFailed { .. } => (
            "systemd_operation_failed".to_owned(),
            format!("no se pudo completar la operación sobre la unidad `{unidad}`"),
        ),
        SystemdError::UnitRejected { .. } => (
            "systemd_unit_rejected".to_owned(),
            format!("el gestor de systemd rechazó la operación sobre la unidad `{unidad}`"),
        ),
        SystemdError::TimedOut { .. } => (
            "systemd_timeout".to_owned(),
            format!("la operación sobre la unidad `{unidad}` no terminó a tiempo"),
        ),
        _ => (
            "systemd_unavailable".to_owned(),
            "el gestor de systemd del usuario no está disponible".to_owned(),
        ),
    }
}

/// Acciona los elementos en secuencia, o ninguno si hay bloqueo.
///
/// El preflight es entero antes de tocar systemd: lo bloqueado no se
/// ejecuta ni a medias. Sin bloqueos, cada elemento se acciona en
/// orden y un fallo no detiene a los demás: queda dicho por elemento.
/// Cada elemento se registra en el journal con actor, objetivo,
/// acción y resultado, sin contenido ni secretos.
async fn accionar_elementos(
    state: &AppState,
    identidad: Option<&SessionIdentity>,
    accion: UnitAction,
    objetivo: &str,
    vistas: Vec<Vista<'_>>,
) -> Vec<ResultadoElemento> {
    let bloqueos: Vec<Option<(String, String)>> = vistas
        .iter()
        .map(|vista| bloqueo(vista, accion, identidad))
        .collect();
    let hay_bloqueo = bloqueos.iter().any(Option::is_some);

    let mut resultados = Vec::with_capacity(vistas.len());
    for (vista, bloqueo) in vistas.iter().zip(bloqueos) {
        let resultado = if let Some((code, message)) = bloqueo {
            ResultadoElemento {
                id: vista.id.to_owned(),
                unit: vista.unidad.to_owned(),
                status: "blocked".to_owned(),
                active_state: None,
                code: Some(code),
                message: Some(message),
            }
        } else if hay_bloqueo {
            ResultadoElemento {
                id: vista.id.to_owned(),
                unit: vista.unidad.to_owned(),
                status: "skipped".to_owned(),
                active_state: None,
                code: Some("blocked_by_other".to_owned()),
                message: Some(
                    "no se ejecutó: otro elemento de la tarjeta está bloqueado".to_owned(),
                ),
            }
        } else {
            match UnitName::parse(vista.unidad) {
                Ok(unidad) => match state.systemd.action(&unidad, accion).await {
                    Ok(estado) => ResultadoElemento {
                        id: vista.id.to_owned(),
                        unit: vista.unidad.to_owned(),
                        status: "ok".to_owned(),
                        active_state: Some(estado.active_state.as_str().to_owned()),
                        code: None,
                        message: None,
                    },
                    Err(error) => {
                        let (code, message) = fallo_publicable(&error, vista.unidad);
                        ResultadoElemento {
                            id: vista.id.to_owned(),
                            unit: vista.unidad.to_owned(),
                            status: "error".to_owned(),
                            active_state: None,
                            code: Some(code),
                            message: Some(message),
                        }
                    }
                },
                Err(error) => {
                    let (code, message) = fallo_publicable(&error, vista.unidad);
                    ResultadoElemento {
                        id: vista.id.to_owned(),
                        unit: vista.unidad.to_owned(),
                        status: "error".to_owned(),
                        active_state: None,
                        code: Some(code),
                        message: Some(message),
                    }
                }
            }
        };

        registrar_accion(
            identidad,
            accion.as_str(),
            &format!("{objetivo}/{}", resultado.id),
            &resultado.status,
        );
        resultados.push(resultado);
    }

    if resultados
        .iter()
        .any(|r| r.status == "ok" || r.status == "error")
    {
        avisar_modelo(state);
    }
    resultados
}

/// El desenlace conjunto sin resumir de más.
fn desenlace(resultados: &[ResultadoElemento]) -> String {
    let ok = resultados.iter().filter(|r| r.status == "ok").count();
    let error = resultados.iter().filter(|r| r.status == "error").count();
    if ok > 0 && error == 0 {
        "ok"
    } else if ok > 0 {
        "partial"
    } else if error > 0 {
        "failed"
    } else {
        "blocked"
    }
    .to_owned()
}

/// La acción de la ruta, o el `404` que dice cuáles valen.
fn accion_de_ruta(accion: &str) -> Result<UnitAction, AppError> {
    UnitAction::parse(accion).ok_or_else(|| {
        AppError::NotFound(format!(
            "la acción `{accion}` no existe: se esperaba `start`, `stop` o `restart`"
        ))
    })
}

/// `POST /api/v1/model/cards/{id}/{action}` — la tarjeta, solo sus
/// `.container`, en secuencia y con resultado por servicio.
pub async fn accionar_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path((id, accion)): Path<(String, String)>,
) -> Result<ApiResponse<ResultadoAccionModelo>, AppError> {
    let accion = accion_de_ruta(&accion)?;
    let foto = construir(&state).await;
    let tarjeta = foto
        .cards
        .iter()
        .find(|tarjeta| tarjeta.id == id)
        .ok_or_else(|| AppError::NotFound(format!("la tarjeta `{id}` no existe")))?;

    let vistas: Vec<Vista<'_>> = tarjeta
        .service_ids
        .iter()
        .filter_map(|servicio_id| {
            foto.services
                .iter()
                .find(|servicio| &servicio.id == servicio_id)
        })
        .map(Vista::from)
        .collect();

    let identidad = identidad.as_ref().map(|Extension(i)| i);
    let resultados = accionar_elementos(&state, identidad, accion, &id, vistas).await;

    Ok(ApiResponse::new(ResultadoAccionModelo {
        action: accion.as_str().to_owned(),
        target_type: "card".to_owned(),
        target_id: id,
        outcome: desenlace(&resultados),
        results: resultados,
    }))
}

/// `POST /api/v1/model/entities/{file}/{action}` — un servicio o un
/// recurso desde su ficha, por nombre de archivo.
pub async fn accionar_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path((archivo, accion)): Path<(String, String)>,
) -> Result<ApiResponse<ResultadoAccionModelo>, AppError> {
    let accion = accion_de_ruta(&accion)?;
    let foto = construir(&state).await;

    let vista = foto
        .services
        .iter()
        .find(|servicio| servicio.id == archivo)
        .map(Vista::from)
        .or_else(|| {
            foto.resources
                .iter()
                .find(|recurso| recurso.id == archivo)
                .map(Vista::from)
        })
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "`{archivo}` no es un servicio ni un recurso del modelo"
            ))
        })?;

    let identidad = identidad.as_ref().map(|Extension(i)| i);
    let resultados = accionar_elementos(&state, identidad, accion, &archivo, vec![vista]).await;

    Ok(ApiResponse::new(ResultadoAccionModelo {
        action: accion.as_str().to_owned(),
        target_type: "entity".to_owned(),
        target_id: archivo,
        outcome: desenlace(&resultados),
        results: resultados,
    }))
}

/// Las unidades de una tarjeta del modelo, para pedir sus logs.
///
/// Solo una tarjeta del modelo —por su identidad— tiene flujo: una
/// identidad desconocida contesta `unit_not_found` sin abrirlo. Un
/// servicio cuya unidad cargada viene de otra ruta queda fuera del
/// lector con el mismo criterio que la guarda de raíz de acciones:
/// su journal no es el de esta casa. Con la capa systemd degradada
/// se devuelven las unidades esperadas: journald sobrevive al
/// contenedor y al gestor que no contesta.
pub(crate) async fn tarjeta_para_logs(
    state: &AppState,
    tarjeta: &str,
) -> Result<Vec<crate::registros::UnidadDeTarjeta>, AppError> {
    let foto = construir(state).await;
    if !foto.cards.iter().any(|candidata| candidata.id == tarjeta) {
        return Err(SystemdError::UnitNotFound {
            unit: tarjeta.to_owned(),
        }
        .into());
    }
    Ok(foto
        .services
        .iter()
        .filter(|servicio| servicio.card_id == tarjeta)
        .filter(|servicio| servicio.systemd.origin_matches != Some(false))
        .map(|servicio| crate::registros::UnidadDeTarjeta {
            file: servicio.id.clone(),
            unit: servicio.systemd.expected_unit.clone(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::body::BodyDataStream;
    use axum::http::{Method, StatusCode};
    use futures_util::StreamExt;

    use crate::podman::fake::FakeInventario;
    use crate::podman::{ContenedorReal, Inventario};
    use crate::systemd::UnitAction;
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};
    use crate::test_support::{
        DobleQueFalla, EMISOR_CAIDO, cookie_de_sesion_con_auth_time_hace, entorno,
        entorno_con_modelo, entorno_oidc, entorno_oidc_con_extra, peticion, peticion_con_cookie,
        peticion_cruda,
    };

    /// El plazo de las esperas del flujo.
    const ESPERA: Duration = Duration::from_secs(5);

    /// Una unidad generada desde un archivo de la raíz de prueba.
    fn unidad(raiz: &std::path::Path, nombre: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(nombre).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(&raiz.join(archivo).display().to_string()),
        }
    }

    /// Lee del cuerpo hasta tener un cuadro SSE completo.
    async fn leer_cuadro(cuerpo: &mut BodyDataStream) -> String {
        let mut cuadro = String::new();
        loop {
            let trozo = tokio::time::timeout(ESPERA, cuerpo.next())
                .await
                .expect("el cuadro tiene que llegar")
                .expect("el flujo sigue vivo")
                .expect("el trozo se lee");
            cuadro.push_str(&String::from_utf8_lossy(&trozo));
            if cuadro.contains("\n\n") {
                return cuadro;
            }
        }
    }

    /// El `data` de un cuadro SSE como JSON.
    fn data_del_cuadro(cuadro: &str) -> serde_json::Value {
        let linea = cuadro
            .lines()
            .find(|linea| linea.starts_with("data:"))
            .expect("el cuadro lleva data");
        serde_json::from_str(linea.trim_start_matches("data:").trim()).expect("el data es JSON")
    }

    /// La instantánea trae tarjetas por etiqueta con la envoltura.
    #[tokio::test]
    async fn la_instantanea_trae_tarjetas_por_etiqueta() {
        let inventario = Inventario {
            contenedores: vec![ContenedorReal {
                id: "c1".to_owned(),
                nombre: "systemd-web".to_owned(),
                estado: "running".to_owned(),
                ..ContenedorReal::default()
            }],
            ..Inventario::default()
        };
        let entorno = entorno_con_modelo(
            Arc::new(FakeSystemd::con([unidad(
                std::path::Path::new("/raiz"),
                "web.service",
                "web.container",
            )])),
            Arc::new(FakeInventario::con(inventario)),
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["layers"]["podman"]["status"], "ok");
        assert_eq!(cuerpo["data"]["cards"][0]["name"], "atareao");
        assert_eq!(cuerpo["data"]["services"][0]["id"], "web.container");
        assert_eq!(cuerpo["data"]["services"][0]["podman"]["present"], true);
    }

    /// Sin sesión en modo OIDC, el modelo da 401 con la envoltura.
    #[tokio::test]
    async fn sin_sesion_el_modelo_da_401() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::UNAUTHORIZED, "{cuerpo}");
        assert!(cuerpo.get("error").is_some(), "{cuerpo}");
    }

    /// Una capa caída degrada la instantánea, no la convierte en 500.
    #[tokio::test]
    async fn una_capa_caida_degrada_sin_500() {
        let entorno = entorno_con_modelo(
            Arc::new(DobleQueFalla::con(|| {
                crate::systemd::SystemdError::Transport {
                    causa: Box::new(std::io::Error::other("sin bus")),
                }
            })),
            Arc::new(FakeInventario::caido()),
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\n",
        )
        .expect("fixture");

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["layers"]["systemd"]["status"], "degraded");
        assert_eq!(cuerpo["data"]["layers"]["podman"]["status"], "degraded");
        assert_eq!(
            cuerpo["data"]["services"][0]["systemd"]["loaded"],
            serde_json::Value::Null
        );
        assert_eq!(
            cuerpo["data"]["externals"].as_array().map(Vec::len),
            Some(0)
        );
    }

    /// El canal empuja la inicial y una reconstruida tras el aviso.
    #[tokio::test]
    async fn el_canal_empuja_inicial_y_reconstruida() {
        let entorno = entorno().await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/model/stream").await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let mut cuerpo = respuesta.into_body().into_data_stream();

        let primero = leer_cuadro(&mut cuerpo).await;
        assert!(primero.contains("event: model"), "{primero}");
        assert_eq!(
            data_del_cuadro(&primero)["data"]["cards"][0]["name"],
            "atareao"
        );

        // Un archivo nuevo y el aviso: la siguiente instantánea lo trae
        // sin reconectar, reconstruida entera.
        std::fs::write(
            entorno.quadlet_dir().join("db.container"),
            "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");
        entorno
            .state()
            .avisos_modelo
            .send(())
            .expect("hay un suscriptor");

        let segundo = leer_cuadro(&mut cuerpo).await;
        let datos = data_del_cuadro(&segundo);
        assert_eq!(
            datos["data"]["services"].as_array().map(Vec::len),
            Some(2),
            "{datos}"
        );

        entorno.cerrar();
    }
    /// Una unidad cargada cuya procedencia es el archivo dado.
    fn cargada(unidad_nombre: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(unidad_nombre).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(archivo),
        }
    }

    /// Escribe un archivo en la raíz del entorno.
    fn escribir(entorno: &crate::test_support::Entorno, nombre: &str, contenido: &str) {
        std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
    }

    /// Escenario «Stop con recurso compartido»: solo paran los
    /// contenedores de la tarjeta y la red compartida queda viva.
    #[tokio::test]
    async fn parar_tarjeta_no_toca_la_red_compartida() {
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("db.service", "db.container"),
            cargada("solo.service", "solo.container"),
            cargada("app-network.service", "app.network"),
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nNetwork=app.network\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\nNetwork=app.network\n",
        );
        escribir(
            &entorno,
            "solo.container",
            "[Container]\nImage=redis\nLabel=podpot.stack=otra\nNetwork=app.network\n",
        );
        escribir(&entorno, "app.network", "[Network]\n");

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/stop",
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(cuerpo["data"]["results"].as_array().map(Vec::len), Some(2));
        let ejecutadas = fake.acciones_ejecutadas();
        assert_eq!(
            ejecutadas,
            [
                ("db.service".to_owned(), UnitAction::Stop),
                ("web.service".to_owned(), UnitAction::Stop),
            ],
            "solo los contenedores de la tarjeta, ningún recurso"
        );
    }

    /// Escenario «Start no acciona el volumen»: systemd tira de él.
    #[tokio::test]
    async fn arrancar_tarjeta_no_acciona_el_volumen() {
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("datos-volume.service", "datos.volume"),
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nVolume=datos.volume:/data\n",
        );
        escribir(&entorno, "datos.volume", "[Volume]\n");

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/start",
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(
            fake.acciones_ejecutadas(),
            [("web.service".to_owned(), UnitAction::Start)]
        );
    }

    /// Escenario «Fallo parcial»: dicho por servicio, sin resumir éxito.
    #[tokio::test]
    async fn fallo_parcial_se_dice_por_servicio() {
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("db.service", "db.container"),
        ]));
        fake.fallar_al_accionar("db.service");
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\n",
        );

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/restart",
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "partial", "{cuerpo}");
        let resultados = cuerpo["data"]["results"].as_array().expect("resultados");
        let por_id = |id: &str| {
            resultados
                .iter()
                .find(|r| r["id"] == id)
                .expect("resultado del servicio")
        };
        assert_eq!(por_id("web.container")["status"], "ok");
        assert_eq!(por_id("db.container")["status"], "error");
        assert_eq!(por_id("db.container")["code"], "systemd_operation_failed");
    }

    /// Bloqueos del plan: conflicto, inválido, no cargada y referencia
    /// no soportada dan motivo y no llaman a systemd.
    #[tokio::test]
    async fn bloqueos_con_motivo_no_ejecutan_nada() {
        // Conflicto de nombre real entre dos servicios de la tarjeta.
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("db.service", "db.container"),
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nContainerName=igual\nLabel=podpot.stack=atareao\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nContainerName=igual\nLabel=podpot.stack=atareao\n",
        );
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/stop",
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert!(
            cuerpo["data"]["results"]
                .as_array()
                .expect("resultados")
                .iter()
                .any(|r| r["code"] == "name_conflict"),
            "{cuerpo}"
        );
        assert_eq!(fake.acciones(), 0, "el conflicto no ejecuta ni a medias");

        // Archivo inválido, unidad no cargada y Pod= no soportado.
        for (contenido, unidades, codigo) in [
            (
                "[Container]\nImage nginx\n",
                vec![cargada("web.service", "web.container")],
                "invalid_file",
            ),
            ("[Container]\nImage=nginx\n", Vec::new(), "unit_not_loaded"),
            (
                "[Container]\nImage=nginx\nPod=algo.pod\n",
                vec![cargada("web.service", "web.container")],
                "unsupported_reference",
            ),
        ] {
            let fake = Arc::new(FakeSystemd::con(unidades));
            let entorno = entorno_con_modelo(
                fake.clone(),
                Arc::new(FakeInventario::con(Inventario::default())),
            )
            .await;
            escribir(&entorno, "web.container", contenido);
            let (_, cuerpo) = peticion(
                &entorno.app(),
                Method::POST,
                "/api/v1/model/entities/web.container/start",
            )
            .await;
            assert_eq!(cuerpo["data"]["outcome"], "blocked", "{codigo}: {cuerpo}");
            assert_eq!(cuerpo["data"]["results"][0]["code"], codigo, "{cuerpo}");
            assert!(
                cuerpo["data"]["results"][0]["message"]
                    .as_str()
                    .is_some_and(|mensaje| !mensaje.is_empty()),
                "el bloqueo dice su motivo: {cuerpo}"
            );
            assert_eq!(fake.acciones(), 0, "{codigo} no ejecuta");
        }
    }

    /// Tarjeta propia: Stop bloqueado y Restart con reautenticación,
    /// también por las rutas del modelo.
    #[tokio::test]
    async fn tarjeta_propia_protegida_en_el_modelo() {
        let fake = Arc::new(FakeSystemd::con([cargada(
            "podpot.service",
            "podpot.container",
        )]));
        let entorno = entorno_oidc_con_extra(
            fake.clone(),
            EMISOR_CAIDO,
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(&entorno, "podpot.container", "[Container]\nImage=podpot\n");
        let reciente = cookie_de_sesion_con_auth_time_hace(60);
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);

        let (_, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot.container/stop",
            &reciente,
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert_eq!(cuerpo["data"]["results"][0]["code"], "protected_unit");

        let (_, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/own%3Apodpot.container/restart",
            &vieja,
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert_eq!(cuerpo["data"]["results"][0]["code"], "reauth_required");
        assert_eq!(fake.acciones(), 0, "nada se ejecutó");

        let (_, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/own%3Apodpot.container/restart",
            &reciente,
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(fake.acciones(), 1);
    }

    /// Guarda de raíz: la API vieja ya no existe, accionar por el
    /// modelo lo bloqueado no ejecuta, los logs de una tarjeta cuya
    /// única unidad viene de otra ruta abren degradados sin leerla y
    /// una tarjeta desconocida da `unit_not_found`.
    #[tokio::test]
    async fn unidad_fuera_de_la_raiz_no_se_acciona_ni_da_logs() {
        let fake = Arc::new(FakeSystemd::con([
            UnitStatus {
                name: UnitName::parse("ajena.service").expect("válido"),
                active_state: ActiveState::Active,
                sub_state: "running".to_owned(),
                unit_file_state: UnitFileState::Generated,
                origin: UnitOrigin::desde("/otra/ruta/ajena.container"),
            },
            UnitStatus {
                name: UnitName::parse("web.service").expect("válido"),
                active_state: ActiveState::Active,
                sub_state: "running".to_owned(),
                unit_file_state: UnitFileState::Generated,
                origin: UnitOrigin::desde("/otra/ruta/web.container"),
            },
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        // El archivo existe en la raíz, pero la unidad cargada viene de
        // otra ruta: no es la suya.
        escribir(&entorno, "web.container", "[Container]\nImage=nginx\n");

        // La API vieja murió con el modelo anterior.
        for ruta in ["/api/v1/units", "/api/v1/units/stream"] {
            let (status, cuerpo) = peticion(&entorno.app(), Method::GET, ruta).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{ruta}: {cuerpo}");
            assert_eq!(cuerpo["error"]["code"], "not_found");
        }
        // Accionar el servicio cuya unidad viene de otra ruta queda
        // bloqueado con motivo, sin ejecutar.
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/stop",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        // Y sus logs: la tarjeta existe pero su única unidad viene de
        // otra ruta, así que el flujo abre degradado sin leerla; una
        // tarjeta desconocida da `unit_not_found` sin abrir el flujo.
        let respuesta = peticion_cruda(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/cards/own%3Aweb.container/logs/stream",
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let mut degradado = String::new();
        for _ in 0..4 {
            degradado = leer_cuadro(&mut cuerpo).await;
            if degradado.contains("degraded") {
                break;
            }
        }
        assert!(
            degradado.contains("degraded"),
            "sin unidad gobernada el flujo degrada dicho: {degradado:?}"
        );
        drop(cuerpo);
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/cards/label%3Aajena/logs/stream",
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "unit_not_found");
        assert_eq!(fake.acciones(), 0, "fuera de la raíz no se ejecuta");
    }

    /// Un recurso se acciona desde su ficha por nombre de archivo.
    #[tokio::test]
    async fn recurso_desde_su_ficha_se_acciona_por_archivo() {
        let fake = Arc::new(FakeSystemd::con([cargada(
            "datos-volume.service",
            "datos.volume",
        )]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(&entorno, "datos.volume", "[Volume]\n");

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/datos.volume/restart",
        )
        .await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok");
        assert_eq!(
            fake.acciones_ejecutadas(),
            [("datos-volume.service".to_owned(), UnitAction::Restart)]
        );
    }
}

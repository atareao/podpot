//! Los trabajos de acción por HTTP: canal en vivo, consulta y
//! cancelación en cola.
//!
//! `GET /api/v1/jobs/stream` empuja al conectar un evento `jobs`
//! con la instantánea de activos y recientes —recargar a mitad
//! de trabajo lo reencuentra— y después un evento `job` con el
//! trabajo entero en cada cambio. El cliente reemplaza por
//! identificador: idempotente, sin deltas que reconciliar. Un
//! cliente atrasado que pierde cambios recibe instantánea
//! fresca en vez de un hueco.
//!
//! Ya no viajan transiciones del job de systemd: el progreso que
//! se enseña es el del trabajo de podpot, con su tarjeta, sus
//! elementos y su salida. El estado de las unidades sigue por el
//! canal del modelo.

use std::time::Duration;

use axum::extract::{Extension, Path, State};
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::stream::{self, Stream};
use tokio::sync::{broadcast, watch};

use crate::api::registrar_accion;
use crate::api::response::ApiResponse;
use crate::auth::middleware::SessionIdentity;
use crate::error::AppError;
use crate::state::AppState;
use crate::trabajos::{CambioTrabajo, RegistroTrabajos, Trabajo};

/// El evento de la instantánea al conectar y tras un atraso.
const EVENTO_INSTANTANEA: &str = "jobs";
/// El evento de cada cambio, con el trabajo entero.
const EVENTO_TRABAJO: &str = "job";

/// Cuánto espera el cliente antes de reconectar si el flujo se corta.
const RETRY: Duration = Duration::from_secs(3);

/// Cada cuánto se manda un latido cuando no hay nada que contar.
const LATIDO: Duration = Duration::from_secs(15);

/// `GET /api/v1/jobs/{id}` — el trabajo entero, si sigue en la
/// ventana reciente. Ausente dice que ya no está, sin fingir
/// desenlace: nunca existió o se perdió al reiniciar podpot.
pub async fn obtener(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<ApiResponse<Trabajo>, AppError> {
    state
        .trabajos
        .obtener(&id)
        .map(ApiResponse::new)
        .ok_or_else(|| no_esta(&id))
}

/// `POST /api/v1/jobs/{id}/cancel` — cancela lo encolado. Lo
/// empezado termina: cancelarlo contesta `409` con el motivo.
/// La cancelación se registra con actor, como toda acción.
pub async fn cancelar(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
) -> Result<ApiResponse<Trabajo>, AppError> {
    match state.trabajos.cancelar(&id) {
        Ok(trabajo) => {
            registrar_accion(
                identidad.as_ref().map(|Extension(i)| i),
                "cancel-job",
                &format!("{}/{}", trabajo.target_id, trabajo.id),
                "cancelled",
            );
            Ok(ApiResponse::new(trabajo))
        }
        Err(None) => Err(no_esta(&id)),
        Err(Some(estado)) => Err(AppError::JobNotCancellable(format!(
            "el trabajo `{id}` ya no se puede cancelar: está {} y lo empezado termina",
            match estado {
                crate::trabajos::EstadoTrabajo::Running => "en curso",
                _ => "terminado",
            }
        ))),
    }
}

fn no_esta(id: &str) -> AppError {
    AppError::JobNotFound(format!(
        "el trabajo `{id}` no está: nunca existió o se perdió al reiniciar podpot, y su desenlace no se inventa"
    ))
}

/// `GET /api/v1/jobs/stream` — instantánea y cambios, en vivo.
///
/// La suscripción va antes de la instantánea: un cambio entre
/// ambas no puede perderse, y reemplazar por identificador hace
/// el duplicado inocuo.
pub async fn stream(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    let cambios = state.trabajos.observar();
    let instantanea = state.trabajos.instantanea();
    flujo(
        instantanea,
        cambios,
        state.trabajos.clone(),
        state.apagado.clone(),
        LATIDO,
    )
}

/// Compone la respuesta SSE. El latido entra por parámetro para
/// que la prueba lo mida sin esperar quince segundos.
fn flujo(
    instantanea: Vec<Trabajo>,
    cambios: broadcast::Receiver<CambioTrabajo>,
    registro: std::sync::Arc<RegistroTrabajos>,
    apagado: watch::Receiver<bool>,
    latido: Duration,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    Sse::new(eventos(instantanea, cambios, registro, apagado))
        .keep_alive(KeepAlive::new().interval(latido).text("latido"))
}

fn eventos(
    instantanea: Vec<Trabajo>,
    cambios: broadcast::Receiver<CambioTrabajo>,
    registro: std::sync::Arc<RegistroTrabajos>,
    apagado: watch::Receiver<bool>,
) -> impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static {
    stream::unfold(
        (Some(instantanea), cambios, registro, apagado),
        |(mut pendiente, mut cambios, registro, mut apagado)| async move {
            if let Some(instantanea) = pendiente.take() {
                return Some((
                    evento_instantanea(instantanea),
                    (pendiente, cambios, registro, apagado),
                ));
            }
            {
                let siguiente = tokio::select! {
                    biased;
                    cierre = apagado.wait_for(|apagado| *apagado) => {
                        let _ = cierre;
                        None
                    }
                    cambio = cambios.recv() => match cambio {
                        Ok(trabajo) => Some(Ok(trabajo)),
                        // Atraso: cambios tirados. No hay hueco que
                        // reconciliar porque lo siguiente es la
                        // instantánea fresca entera.
                        Err(broadcast::error::RecvError::Lagged(_)) => Some(Err(())),
                        Err(broadcast::error::RecvError::Closed) => None,
                    },
                };
                match siguiente {
                    None => None,
                    Some(Ok(trabajo)) => Some((
                        evento_trabajo(trabajo),
                        (pendiente, cambios, registro, apagado),
                    )),
                    Some(Err(())) => Some((
                        evento_instantanea(registro.instantanea()),
                        (pendiente, cambios, registro, apagado),
                    )),
                }
            }
        },
    )
}

fn evento_instantanea(trabajos: Vec<Trabajo>) -> Result<Event, std::io::Error> {
    let cuerpo = serde_json::to_string(&ApiResponse::new(serde_json::json!({ "jobs": trabajos })))
        .map_err(|error| {
            tracing::error!(%error, "no se pudo serializar la instantánea de trabajos");
            std::io::Error::other(error)
        })?;
    Ok(Event::default()
        .event(EVENTO_INSTANTANEA)
        .retry(RETRY)
        .data(cuerpo))
}

fn evento_trabajo(trabajo: Trabajo) -> Result<Event, std::io::Error> {
    let cuerpo = serde_json::to_string(&ApiResponse::new(trabajo)).map_err(|error| {
        tracing::error!(%error, "no se pudo serializar un trabajo");
        std::io::Error::other(error)
    })?;
    Ok(Event::default().event(EVENTO_TRABAJO).data(cuerpo))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::body::BodyDataStream;
    use axum::http::{Method, StatusCode, header};
    use axum::response::IntoResponse;
    use futures_util::StreamExt;

    use crate::test_support::{
        cookie_de_sesion, entorno, entorno_oidc, header_texto, peticion, peticion_con_cookie,
        peticion_cruda, peticion_cruda_con_cookie,
    };
    use crate::trabajos::{ElementoTrabajo, NuevoTrabajo};

    use super::{LATIDO, RETRY, flujo};

    const ESPERA: Duration = Duration::from_secs(5);

    async fn leer_cuadro(cuerpo: &mut BodyDataStream) -> String {
        let mut cuadro = String::new();
        loop {
            let trozo = tokio::time::timeout(ESPERA, cuerpo.next())
                .await
                .expect("el flujo tiene que mandar algo antes del plazo")
                .expect("el flujo sigue abierto")
                .expect("el cuerpo del flujo no puede fallar");
            cuadro.push_str(&String::from_utf8_lossy(&trozo));
            if cuadro.contains("\n\n") {
                return cuadro;
            }
        }
    }

    fn data_del_cuadro(cuadro: &str) -> serde_json::Value {
        let json = cuadro
            .lines()
            .find_map(|linea| linea.strip_prefix("data: "))
            .unwrap_or_else(|| panic!("el cuadro no traía campo `data`: {cuadro:?}"));
        serde_json::from_str(json).expect("el `data` del evento es JSON")
    }

    fn crear_trabajo(entorno: &crate::test_support::Entorno) -> String {
        entorno
            .trabajos()
            .crear(
                NuevoTrabajo {
                    kind: "restart".to_owned(),
                    actor: "sin-sesion".to_owned(),
                    target_type: "card".to_owned(),
                    target_id: "label:web".to_owned(),
                    card_ids: vec!["label:web".to_owned()],
                    claves: vec!["card:label:web".to_owned()],
                    elementos: vec![ElementoTrabajo::pendiente("web.container", "web.service")],
                },
                |control| {
                    Box::pin(async move {
                        let mut resultado =
                            ElementoTrabajo::pendiente("web.container", "web.service");
                        resultado.status = "ok".to_owned();
                        control.elemento_terminado(resultado);
                    })
                },
            )
            .id
    }

    /// Al conectar llega la instantánea con los trabajos, y cada
    /// cambio después como evento `job` con el trabajo entero.
    #[tokio::test]
    async fn instantanea_al_conectar_y_cambios_despues() {
        let entorno = entorno().await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/jobs/stream").await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        assert_eq!(
            header_texto(&respuesta, header::CONTENT_TYPE).as_deref(),
            Some("text/event-stream")
        );
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let primero = leer_cuadro(&mut cuerpo).await;
        assert!(primero.contains("event: jobs"), "{primero}");
        assert!(primero.contains(&format!("retry: {}", RETRY.as_millis())));
        assert_eq!(
            data_del_cuadro(&primero)["data"]["jobs"]
                .as_array()
                .map(Vec::len),
            Some(0)
        );

        let id = crear_trabajo(&entorno);
        // Nace, arranca y termina: algún cuadro trae el trabajo
        // terminado con su desenlace, sin huecos que reconciliar.
        let mut terminado = None;
        for _ in 0..6 {
            let cuadro = leer_cuadro(&mut cuerpo).await;
            assert!(cuadro.contains("event: job"), "{cuadro}");
            let datos = data_del_cuadro(&cuadro);
            assert_eq!(datos["data"]["id"], id);
            if datos["data"]["state"] == "completed" {
                terminado = Some(datos);
                break;
            }
        }
        let terminado = terminado.expect("el trabajo termina en el canal");
        assert_eq!(terminado["data"]["outcome"], "ok");
        assert_eq!(terminado["data"]["elements"][0]["status"], "ok");
    }

    /// Consultar por identificador y el ausente dicho sin fingir.
    #[tokio::test]
    async fn consultar_y_ausente_dicho() {
        let entorno = entorno().await;
        let id = crear_trabajo(&entorno);
        let (status, cuerpo) =
            peticion(&entorno.app(), Method::GET, &format!("/api/v1/jobs/{id}")).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["id"], id);
        assert_eq!(cuerpo["data"]["kind"], "restart");

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/jobs/job-99").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "job_not_found");
    }

    /// Cancelar lo terminado da `409`; lo ausente, `404`.
    #[tokio::test]
    async fn cancelar_terminado_da_409() {
        let entorno = entorno().await;
        let id = crear_trabajo(&entorno);
        // Esperar a que termine por condición, no por reloj.
        tokio::time::timeout(ESPERA, async {
            loop {
                let trabajo = entorno.trabajos().obtener(&id).expect("está");
                if trabajo.state.terminado() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("el trabajo termina");
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/jobs/{id}/cancel"),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "job_not_cancellable");

        let (status, cuerpo) =
            peticion(&entorno.app(), Method::POST, "/api/v1/jobs/job-99/cancel").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "job_not_found");
    }

    /// Latido sin cambios, cierre ordenado y guardas de la casa:
    /// `405` sin sesión y `401` en OIDC sin abrir el flujo.
    #[tokio::test]
    async fn latido_cierre_y_guardas() {
        let entorno = entorno().await;
        let state = entorno.state().clone();
        let respuesta = flujo(
            Vec::new(),
            state.trabajos.observar(),
            state.trabajos.clone(),
            state.apagado.clone(),
            Duration::from_millis(1),
        )
        .into_response();
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_cuadro(&mut cuerpo).await;
        let latido = leer_cuadro(&mut cuerpo).await;
        assert!(latido.contains(": latido"), "{latido:?}");
        drop(cuerpo);

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/jobs/stream").await;
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_cuadro(&mut cuerpo).await;
        entorno.cerrar();
        let fin = tokio::time::timeout(ESPERA, cuerpo.next())
            .await
            .expect("el cierre termina el flujo");
        assert!(fin.is_none(), "{fin:?}");

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, "/api/v1/jobs/stream").await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");

        let entorno = entorno_oidc().await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/jobs/stream").await;
        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
        let respuesta = peticion_cruda_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/jobs/stream",
            &cookie_de_sesion(),
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let (status, _) = peticion_con_cookie(
            &entorno.app(),
            Method::DELETE,
            "/api/v1/jobs/stream",
            &cookie_de_sesion(),
        )
        .await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert!(LATIDO >= Duration::from_secs(5));
    }
}

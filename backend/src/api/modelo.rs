//! La API del modelo: `GET /api/v1/model` y su canal en vivo.
//!
//! La instantánea se reconstruye en cada petición uniendo archivos,
//! systemd y Podman. Una capa caída no es un error HTTP: viaja
//! declarada como degradada dentro de la instantánea, porque el panel
//! tiene que enseñar la casa con la capa que falta marcada, no una
//! pantalla de error entera.
//!
//! El canal empuja instantáneas completas reconstruidas, como el
//! viejo de unidades: el primer evento al conectar y uno nuevo tras
//! cada aviso —cambio de unidad oído por el fan-out o acción
//! conocida de podpot—. Al reconectar se reconstruye de nuevo; una
//! instantánea vieja nunca se enseña como actual.

use std::time::Duration;

use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::stream::{self, Stream};
use tokio::sync::{broadcast, watch};

use crate::api::response::ApiResponse;
use crate::error::AppError;
use crate::modelo::{self, InstantaneaModelo};
use crate::state::AppState;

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
/// La suscripción va antes de construir la inicial, como en el canal
/// viejo: un cambio entre la construcción y la suscripción no puede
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::body::BodyDataStream;
    use axum::http::{Method, StatusCode};
    use futures_util::StreamExt;

    use crate::podman::fake::FakeInventario;
    use crate::podman::{ContenedorReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};
    use crate::test_support::{
        DobleQueFalla, entorno, entorno_con_modelo, entorno_oidc, peticion, peticion_cruda,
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
}

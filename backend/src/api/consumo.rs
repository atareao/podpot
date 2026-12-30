//! El canal de consumo: `GET /api/v1/usage/stream`.
//!
//! Instantánea entera al conectar —la última si el colector
//! estaba despierto, la primera del ciclo inmediato si dormía—
//! y una nueva en cada ciclo de muestreo. Suscribirse es lo que
//! despierta al colector; soltar el flujo es lo que, tras la
//! gracia, lo duerme. Un cliente atrasado que pierde
//! instantáneas se cierra para reconectar fresco, en vez de
//! enseñar muestras viejas en cola como si fueran de ahora.

use std::time::Duration;

use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::stream::{self, Stream};
use tokio::sync::{broadcast, watch};

use crate::api::response::ApiResponse;
use crate::consumo::{InstantaneaConsumo, Suscripcion};
use crate::state::AppState;

/// El evento de cada instantánea de consumo.
const EVENTO: &str = "usage";

/// Cuánto espera el cliente antes de reconectar si el flujo se
/// corta, también cuando se cierra por atraso.
const RETRY: Duration = Duration::from_secs(3);

/// Cada cuánto se manda un latido cuando no hay ciclo que contar.
const LATIDO: Duration = Duration::from_secs(15);

/// `GET /api/v1/usage/stream` — el consumo, en vivo.
///
/// Tras el gate y con las guardas SSE de la casa, como el resto
/// de canales: sin sesión en modo OIDC ni se abre el flujo ni se
/// despierta el colector. Con la capa Podman caída abre
/// degradado con el motivo, sin tumbar el panel.
pub async fn stream(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    let suscripcion = state.consumo.suscribir();
    flujo(suscripcion, state.apagado.clone(), LATIDO)
}

/// Compone la respuesta SSE. El latido entra por parámetro para
/// que la prueba lo mida sin esperar quince segundos.
fn flujo(
    suscripcion: Suscripcion,
    apagado: watch::Receiver<bool>,
    latido: Duration,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    Sse::new(eventos(suscripcion, apagado))
        .keep_alive(KeepAlive::new().interval(latido).text("latido"))
}

fn eventos(
    suscripcion: Suscripcion,
    apagado: watch::Receiver<bool>,
) -> impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static {
    stream::unfold(
        (suscripcion, apagado),
        |(mut suscripcion, mut apagado)| async move {
            if let Some(inicial) = suscripcion.inicial.take() {
                return Some((evento(inicial), (suscripcion, apagado)));
            }
            let siguiente = tokio::select! {
                biased;
                cierre = apagado.wait_for(|apagado| *apagado) => {
                    let _ = cierre;
                    None
                }
                instantanea = suscripcion.receptor.recv() => match instantanea {
                    Ok(instantanea) => Some(instantanea),
                    // Atraso o canal cerrado: se cierra el flujo y
                    // el cliente reconecta a instantánea fresca.
                    Err(broadcast::error::RecvError::Lagged(_)) => None,
                    Err(broadcast::error::RecvError::Closed) => None,
                },
            };
            siguiente.map(|instantanea| (evento(instantanea), (suscripcion, apagado)))
        },
    )
}

fn evento(instantanea: InstantaneaConsumo) -> Result<Event, std::io::Error> {
    let cuerpo = serde_json::to_string(&ApiResponse::new(instantanea)).map_err(|error| {
        tracing::error!(%error, "no se pudo serializar la instantánea de consumo");
        std::io::Error::other(error)
    })?;
    Ok(Event::default().event(EVENTO).retry(RETRY).data(cuerpo))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::body::BodyDataStream;
    use axum::http::{Method, StatusCode, header};
    use futures_util::StreamExt;

    use crate::podman::fake::{FakeInventario, FakeMedicion};
    use crate::podman::{ContenedorReal, Inventario, MuestraCruda};
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{entorno_con_consumo, entorno_oidc, peticion, peticion_cruda};

    async fn leer_cuadro(cuerpo: &mut BodyDataStream) -> String {
        let mut cuadro = String::new();
        loop {
            let trozo = tokio::time::timeout(Duration::from_secs(5), cuerpo.next())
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

    /// El canal abre tras el gate, despierta el colector y la
    /// primera instantánea trae el servicio en marcha con su
    /// memoria y la CPU pendiente, sin vender cero.
    #[tokio::test]
    async fn el_stream_de_consumo_entrega_la_primera_instantanea() {
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![ContenedorReal {
                id: "abc123".to_owned(),
                nombre: "systemd-web".to_owned(),
                estado: "running".to_owned(),
                etiquetas: [("PODMAN_SYSTEMD_UNIT".to_owned(), "web.service".to_owned())]
                    .into_iter()
                    .collect(),
                ..ContenedorReal::default()
            }],
            ..Inventario::default()
        }));
        let medidor = Arc::new(FakeMedicion::new());
        medidor.poner(
            "abc123",
            vec![MuestraCruda {
                cpu_total_ns: 1_000_000_000,
                cpu_sistema_ns: Some(20_000_000_000),
                nucleos: Some(4),
                memoria_bytes: Some(100),
                ..MuestraCruda::default()
            }],
        );
        let entorno = entorno_con_consumo(
            Arc::new(FakeSystemd::demo()),
            inventario,
            medidor.clone(),
            &[],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        )
        .expect("fixture");

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/usage/stream").await;

        assert_eq!(respuesta.status(), StatusCode::OK);
        assert_eq!(
            respuesta
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|valor| valor.to_str().ok()),
            Some("text/event-stream")
        );
        let mut flujo = respuesta.into_body().into_data_stream();
        let cuerpo = leer_cuadro(&mut flujo).await;
        assert!(cuerpo.contains("event: usage"), "{cuerpo}");
        assert!(cuerpo.contains("\"status\":\"ok\""), "{cuerpo}");
        assert!(cuerpo.contains("\"id\":\"web.container\""), "{cuerpo}");
        assert!(cuerpo.contains("\"state\":\"pending_cpu\""), "{cuerpo}");
        assert!(cuerpo.contains("\"memory_bytes\":100"), "{cuerpo}");
        assert_eq!(medidor.pedidos(), vec!["abc123".to_owned()]);
    }

    /// Método no permitido: `405` con la envoltura de la casa.
    #[tokio::test]
    async fn un_metodo_no_permitido_en_el_stream_de_consumo_da_405() {
        let entorno = entorno_con_consumo(
            Arc::new(FakeSystemd::demo()),
            Arc::new(FakeInventario::new()),
            Arc::new(FakeMedicion::new()),
            &[],
        )
        .await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, "/api/v1/usage/stream").await;

        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// Sin sesión en modo OIDC: `401` y el colector ni se
    /// despierta, que medir sin permiso sería gastar por nadie.
    #[tokio::test]
    async fn sin_sesion_en_oidc_el_stream_de_consumo_da_401() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/usage/stream").await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(cuerpo["error"]["code"].as_str().is_some(), "{cuerpo}");
    }
}

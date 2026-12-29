//! El canal de logs de una tarjeta:
//! `GET /api/v1/model/cards/{id}/logs/stream`.
//!
//! Comparte el patrón del canal del modelo: no lleva la envoltura
//! JSON de fuera —una respuesta continua no tiene un `data` único—,
//! pero el **contenido de cada evento** sí la reutiliza.
//!
//! A diferencia del antiguo canal por contenedor, aquí el flujo no
//! termina porque un contenedor se pare: journald sobrevive al
//! contenedor. Termina al cerrarse el servidor o al irse el cliente.
//! Sin journal alcanzable el flujo se abre igual, con el estado
//! degradado y el montaje que falta: un visor que dice qué pasa, no
//! un error que lo tumba ni una vuelta a otra fuente.
//!
//! La reanudación es por secuencia: cada línea lleva su `id` SSE y
//! reconectar con `Last-Event-ID` repite solo lo posterior si sigue
//! en el anillo; si ya no enlaza, un evento de reinicio anuncia la
//! cola fresca entera.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::stream::{self, Stream};
use tokio::sync::{mpsc, watch};

use crate::api::modelo::tarjeta_para_logs;
use crate::api::response::ApiResponse;
use crate::error::AppError;
use crate::registros::EventoDeRegistros;
use crate::state::AppState;

/// El evento que lleva cada línea.
const EVENTO: &str = "log";
/// El evento que lleva el estado del journal.
const EVENTO_ESTADO: &str = "log-state";
/// El evento que anuncia la cola fresca entera tras un hueco.
const EVENTO_REINICIO: &str = "log-reset";
/// Cuánto espera el cliente antes de reconectar si el flujo se corta.
const RETRY: Duration = Duration::from_secs(3);
/// Cada cuánto se manda un latido cuando no hay líneas nuevas.
const LATIDO: Duration = Duration::from_secs(15);

/// `GET /api/v1/model/cards/{id}/logs/stream` — los logs de la
/// tarjeta, en vivo.
///
/// Una identidad que no sea una tarjeta del modelo contesta `404`
/// con `unit_not_found` sin abrir el flujo. Todo lo demás abre: el
/// estado del journal —al día o degradado dicho— es el primer
/// evento con contenido, seguido de la cola y el vivo.
pub async fn stream(
    State(state): State<AppState>,
    Path(tarjeta): Path<String>,
    cabeceras: HeaderMap,
) -> Result<Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static>, AppError> {
    let unidades = tarjeta_para_logs(&state, &tarjeta).await?;
    let ultima_secuencia = cabeceras
        .get("last-event-id")
        .and_then(|valor| valor.to_str().ok())
        .and_then(|valor| valor.parse::<u64>().ok());
    let eventos = state
        .registros
        .suscribir(&tarjeta, &unidades, ultima_secuencia);
    Ok(flujo(eventos, state.apagado.clone(), LATIDO))
}

/// Compone la respuesta SSE a partir del canal del hub y el cierre.
fn flujo(
    eventos: mpsc::Receiver<EventoDeRegistros>,
    apagado: watch::Receiver<bool>,
    latido: Duration,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    Sse::new(registros(eventos, apagado))
        .keep_alive(KeepAlive::new().interval(latido).text("latido"))
}

fn registros(
    eventos: mpsc::Receiver<EventoDeRegistros>,
    apagado: watch::Receiver<bool>,
) -> impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static {
    stream::unfold(
        Estado {
            eventos,
            apagado,
            anunciado: false,
        },
        |mut estado| async move {
            if !estado.anunciado {
                estado.anunciado = true;
                return Some((Ok(Event::default().retry(RETRY)), estado));
            }
            let evento = tokio::select! {
                biased;
                cierre = estado.apagado.wait_for(|apagado| *apagado) => {
                    let _ = cierre;
                    return None;
                }
                evento = estado.eventos.recv() => match evento {
                    Some(evento) => traducir(evento),
                    // El hub soltó el canal: no queda nada que servir.
                    None => return None,
                },
            };
            Some((evento, estado))
        },
    )
}

struct Estado {
    eventos: mpsc::Receiver<EventoDeRegistros>,
    apagado: watch::Receiver<bool>,
    anunciado: bool,
}

/// Traduce un evento del hub a SSE con la envoltura `{data}`.
fn traducir(evento: EventoDeRegistros) -> Result<Event, std::io::Error> {
    match evento {
        EventoDeRegistros::Linea(linea) => {
            let secuencia = linea.sequence;
            let cuerpo = serializar(linea)?;
            Ok(Event::default()
                .event(EVENTO)
                .id(secuencia.to_string())
                .retry(RETRY)
                .data(cuerpo))
        }
        EventoDeRegistros::Estado(estado) => {
            let cuerpo = serializar(estado)?;
            Ok(Event::default()
                .event(EVENTO_ESTADO)
                .retry(RETRY)
                .data(cuerpo))
        }
        EventoDeRegistros::Reinicio => Ok(Event::default().event(EVENTO_REINICIO).retry(RETRY)),
    }
}

fn serializar<T: serde::Serialize>(valor: T) -> Result<String, std::io::Error> {
    serde_json::to_string(&ApiResponse::new(valor)).map_err(|error| {
        tracing::error!(%error, "no se pudo serializar un evento de registros");
        std::io::Error::other(error)
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::body::BodyDataStream;
    use axum::http::{Method, StatusCode, header};
    use axum::response::IntoResponse;
    use futures_util::StreamExt;
    use tokio::sync::mpsc;

    use crate::registros::fake::FakeJournal;
    use crate::registros::{CAPACIDAD_DE_SUSCRIPTOR, LineaCruda};
    use crate::test_support::{
        HOST_DE_PRUEBA, body_json, cookie_de_sesion, entorno_con_registros,
        entorno_oidc_con_registros, header_texto, peticion, peticion_cruda,
        peticion_cruda_con_cabeceras, peticion_cruda_con_cookie,
    };

    use super::{EVENTO, EVENTO_ESTADO, EVENTO_REINICIO, LATIDO, RETRY, flujo};

    const ESPERA: Duration = Duration::from_secs(5);
    /// La tarjeta propia del servicio de muestra, codificada como la
    /// manda el panel.
    const RUTA: &str = "/api/v1/model/cards/own%3Apodpot-demo-db.container/logs/stream";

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

    async fn leer_evento(cuerpo: &mut BodyDataStream) -> String {
        loop {
            let cuadro = leer_cuadro(cuerpo).await;
            if cuadro.contains("data:") || cuadro.contains("event:") {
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

    /// Escenario «Cola inicial al conectar»: estado primero y después
    /// las líneas de la tarjeta con servicio y origen.
    #[tokio::test]
    async fn al_conectar_llegan_estado_y_cola() {
        let doble = Arc::new(FakeJournal::con([
            LineaCruda::nueva("podpot-demo-db.service", "una vieja").con_cursor("c1"),
            LineaCruda::nueva("podpot-demo-db.service", "otra vieja").con_cursor("c2"),
        ]));
        let entorno = entorno_con_registros(doble).await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, RUTA).await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        assert_eq!(
            header_texto(&respuesta, header::CONTENT_TYPE).as_deref(),
            Some("text/event-stream")
        );
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let estado = leer_evento(&mut cuerpo).await;
        assert!(
            estado.contains(&format!("event: {EVENTO_ESTADO}")),
            "{estado:?}"
        );
        assert_eq!(data_del_cuadro(&estado)["data"]["state"], "ok");
        let primero = leer_evento(&mut cuerpo).await;
        assert!(primero.contains(&format!("event: {EVENTO}")), "{primero:?}");
        assert!(primero.contains("id: 1"), "la secuencia viaja: {primero:?}");
        assert_eq!(data_del_cuadro(&primero)["data"]["line"], "una vieja");
        assert_eq!(data_del_cuadro(&primero)["data"]["origin"], "journal");
        assert_eq!(
            data_del_cuadro(&primero)["data"]["service_file"],
            "podpot-demo-db.container"
        );
        let segundo = leer_evento(&mut cuerpo).await;
        assert_eq!(data_del_cuadro(&segundo)["data"]["line"], "otra vieja");
    }

    /// Escenario «Líneas nuevas según se producen».
    #[tokio::test]
    async fn una_linea_nueva_llega_como_evento_log() {
        let doble = Arc::new(FakeJournal::new());
        let entorno = entorno_con_registros(Arc::clone(&doble)).await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, RUTA).await;
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_evento(&mut cuerpo).await;
        doble
            .emitir(LineaCruda::nueva("podpot-demo-db.service", "recién escrita").con_cursor("c1"));
        let cuadro = leer_evento(&mut cuerpo).await;
        assert!(cuadro.contains(&format!("event: {EVENTO}")), "{cuadro:?}");
        assert_eq!(data_del_cuadro(&cuadro)["data"]["line"], "recién escrita");
    }

    /// Escenario «Reanudación sin duplicar»: `Last-Event-ID` repite
    /// solo lo posterior; una secuencia que no enlaza anuncia
    /// reinicio y cola entera.
    #[tokio::test]
    async fn la_reanudacion_no_duplica_y_el_hueco_se_dice() {
        let doble = Arc::new(FakeJournal::con([
            LineaCruda::nueva("podpot-demo-db.service", "una").con_cursor("c1"),
            LineaCruda::nueva("podpot-demo-db.service", "dos").con_cursor("c2"),
        ]));
        let entorno = entorno_con_registros(doble).await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, RUTA).await;
        let mut cuerpo = respuesta.into_body().into_data_stream();
        for _ in 0..3 {
            let _ = leer_evento(&mut cuerpo).await;
        }
        drop(cuerpo);

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            RUTA,
            &[("host", HOST_DE_PRUEBA), ("last-event-id", "1")],
            None,
        )
        .await;
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_evento(&mut cuerpo).await;
        let repetida = leer_evento(&mut cuerpo).await;
        assert_eq!(data_del_cuadro(&repetida)["data"]["line"], "dos");
        drop(cuerpo);

        let respuesta = peticion_cruda_con_cabeceras(
            &entorno.app(),
            Method::GET,
            RUTA,
            &[("host", HOST_DE_PRUEBA), ("last-event-id", "999")],
            None,
        )
        .await;
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_evento(&mut cuerpo).await;
        let reinicio = leer_evento(&mut cuerpo).await;
        assert!(
            reinicio.contains(&format!("event: {EVENTO_REINICIO}")),
            "{reinicio:?}"
        );
    }

    /// Escenario «Sin journal alcanzable»: el flujo abre degradado
    /// con motivo y montaje, no un error envuelto.
    #[tokio::test]
    async fn sin_journal_el_flujo_abre_degradado() {
        let entorno = entorno_con_registros(Arc::new(FakeJournal::degradado(
            "no se encontró ningún directorio de journal",
            Some("Volume=/run/log/journal:/run/log/journal:ro".to_owned()),
        )))
        .await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, RUTA).await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let mut degradado = None;
        for _ in 0..3 {
            let cuadro = leer_evento(&mut cuerpo).await;
            if cuadro.contains(EVENTO_ESTADO)
                && data_del_cuadro(&cuadro)["data"]["state"] == "degraded"
            {
                degradado = Some(cuadro);
                break;
            }
        }
        let degradado = degradado.expect("estado degradado en el flujo");
        assert!(
            data_del_cuadro(&degradado)["data"]["missing_mount"]
                .as_str()
                .is_some_and(|montaje| montaje.contains("/run/log/journal")),
            "{degradado:?}"
        );
    }

    /// Escenario «Tarjeta desconocida»: `404 unit_not_found` sin
    /// abrir el flujo; la ruta por entidad ya no existe.
    #[tokio::test]
    async fn una_tarjeta_desconocida_da_unit_not_found() {
        let entorno = entorno_con_registros(Arc::new(FakeJournal::new())).await;
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/cards/label%3Ano-existe/logs/stream",
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "unit_not_found");

        let (status, _) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/entities/podpot-demo-db.container/logs/stream",
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "la ruta por entidad murió");
    }

    /// Escenario «Cierre con el servidor».
    #[tokio::test]
    async fn el_cierre_termina_el_flujo() {
        let doble = Arc::new(FakeJournal::con([LineaCruda::nueva(
            "podpot-demo-db.service",
            "algo",
        )
        .con_cursor("c1")]));
        let entorno = entorno_con_registros(doble).await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, RUTA).await;
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_cuadro(&mut cuerpo).await;
        entorno.cerrar();
        let fin = tokio::time::timeout(ESPERA, cuerpo.next())
            .await
            .expect("el cierre tiene que terminar el flujo antes del plazo");
        assert!(fin.is_none(), "tras el cierre el flujo acaba: {fin:?}");
    }

    /// Latido y `retry`, con intervalo de milisegundos.
    #[tokio::test]
    async fn el_flujo_indica_retry_y_manda_latidos() {
        let entorno = entorno_con_registros(Arc::new(FakeJournal::new())).await;
        let state = entorno.state().clone();
        let (_emisor, receptor) = mpsc::channel(CAPACIDAD_DE_SUSCRIPTOR);
        let respuesta =
            flujo(receptor, state.apagado.clone(), Duration::from_millis(1)).into_response();
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let primero = leer_cuadro(&mut cuerpo).await;
        assert!(
            primero.contains(&format!("retry: {}", RETRY.as_millis())),
            "{primero:?}"
        );
        let latido = leer_cuadro(&mut cuerpo).await;
        assert!(latido.contains(": latido"), "{latido:?}");
    }

    /// Escenario «Método no permitido».
    #[tokio::test]
    async fn un_metodo_distinto_de_get_da_405_con_la_envoltura() {
        let entorno = entorno_con_registros(Arc::new(FakeJournal::new())).await;
        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, RUTA).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// Escenario «Sin sesión en modo OIDC», y con sesión se abre.
    #[tokio::test]
    async fn sin_sesion_da_401_y_con_sesion_se_abre() {
        let doble = Arc::new(FakeJournal::con([LineaCruda::nueva(
            "podpot-demo-db.service",
            "con sesión",
        )
        .con_cursor("c1")]));
        let entorno = entorno_oidc_con_registros(doble).await;
        let respuesta = peticion_cruda(&entorno.app(), Method::GET, RUTA).await;
        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
        let tipo = header_texto(&respuesta, header::CONTENT_TYPE).unwrap_or_default();
        assert!(!tipo.starts_with("text/event-stream"), "{tipo}");
        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "unauthorized");

        let respuesta =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, RUTA, &cookie_de_sesion()).await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let _ = leer_evento(&mut cuerpo).await;
        let cuadro = leer_evento(&mut cuerpo).await;
        assert_eq!(data_del_cuadro(&cuadro)["data"]["line"], "con sesión");
    }

    #[test]
    fn el_latido_y_el_retry_son_valores_sensatos() {
        assert!(LATIDO >= Duration::from_secs(5));
        assert!(LATIDO <= Duration::from_secs(60));
        assert!(RETRY >= Duration::from_secs(1));
        assert!(RETRY <= Duration::from_secs(30));
    }
}

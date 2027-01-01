//! Últimas acciones: `GET /api/v1/actions`.
//!
//! La historia sale del journal de la unidad propia declarada,
//! leído por el puerto de journald del PR 1 y filtrado por la
//! marca del registro; la ventana en memoria desde el arranque
//! aporta la frescura de lo recién hecho y es el respaldo
//! etiquetado cuando el journal no se alcanza o la identidad
//! propia no está declarada. Sin filtros ni paginación:
//! últimas acciones y nada más, que esto no es un buscador de
//! auditoría.

use axum::extract::State;
use serde::Serialize;

use crate::acciones::{self, EntradaAccion, ULTIMAS};
use crate::api::response::ApiResponse;
use crate::registros::EstadoDeJournal;
use crate::state::AppState;

/// Cuántas entradas de la unidad propia se escanean buscando
/// la marca. La unidad también escribe el resto de su salida,
/// así que el escaneo es mayor que la vista; si entre estas
/// entradas hay menos de cien acciones, se enseñan las que
/// haya. No se pagina historial.
const ESCANEO_DE_JOURNAL: usize = 2_000;

/// Las últimas acciones tal y como viajan al panel.
#[derive(Debug, Serialize)]
pub struct UltimasAcciones {
    /// De dónde sale la historia: `journal` si se leyó el
    /// journal propio, `memory` si solo se enseña desde el
    /// arranque del proceso.
    pub source: &'static str,
    /// El estado del journal: degradado con motivo y montaje
    /// cuando la fuente es la memoria por no alcanzarse.
    pub journal: EstadoDeJournal,
    /// Las acciones, de más reciente a más antigua.
    pub actions: Vec<EntradaAccion>,
}

/// `GET /api/v1/actions` — de negocio, tras el gate.
pub async fn ultimas(State(state): State<AppState>) -> ApiResponse<UltimasAcciones> {
    let memoria = acciones::ventana();

    // La unidad sale de la identidad resuelta: la declarada
    // si está, si no la detectada inequívoca. Sin foto que
    // la resuelva se construye una; en conflicto o sin señal
    // no se elige journal en silencio.
    let mut identidad = state.identidad_actual();
    if identidad.unidad_para_journal().is_none() && identidad.status == "none" {
        let _ = super::modelo::construir(&state).await;
        identidad = state.identidad_actual();
    }
    let Some(unidad) = identidad.unidad_para_journal().map(str::to_owned) else {
        return ApiResponse::new(UltimasAcciones {
            source: "memory",
            journal: EstadoDeJournal::degradado(
                format!(
                    "{} Sin unidad inequívoca no se sabe qué journal leer",
                    identidad.message
                ),
                None,
            ),
            actions: memoria,
        });
    };

    match state
        .registros
        .cola_de_unidad(&unidad, ESCANEO_DE_JOURNAL)
        .await
    {
        Ok(lineas) => {
            let del_journal: Vec<EntradaAccion> = lineas
                .iter()
                .filter_map(|linea| acciones::analizar_linea(&linea.line, linea.timestamp_ms))
                .collect();
            ApiResponse::new(UltimasAcciones {
                source: "journal",
                journal: EstadoDeJournal::ok(),
                actions: acciones::fusionar(del_journal, memoria),
            })
        }
        Err(degradado) => ApiResponse::new(UltimasAcciones {
            source: "memory",
            journal: degradado,
            actions: memoria.into_iter().take(ULTIMAS).collect(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};

    use crate::registros::LineaCruda;
    use crate::registros::fake::FakeJournal;
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{
        EMISOR_CAIDO, cookie_de_sesion, entorno, entorno_con_registros, entorno_oidc_con_extra,
        peticion, peticion_con_cookie,
    };

    /// Una línea del journal propio con una acción marcada de
    /// antes del arranque, como la dejaría un proceso anterior.
    fn accion_de_antes(id: &str, timestamp_ms: i64, objetivo: &str) -> LineaCruda {
        LineaCruda {
            cursor: None,
            timestamp_ms: Some(timestamp_ms),
            unit: Some("podpot.service".to_owned()),
            priority: Some(6),
            line: format!(
                "INFO podpot::acciones: podpot-accion {{\"v\":1,\"id\":\"{id}\",\"ts\":{timestamp_ms},\"actor\":\"sub-antes\",\"action\":\"restart\",\"target\":\"{objetivo}\",\"result\":\"ok\"}} evento=\"accion\""
            ),
            truncated: false,
        }
    }

    const IDENTIDAD: [(&str, &str); 2] = [
        ("PODPOT_SELF_UNIT", "podpot.service"),
        ("PODPOT_SELF_QUADLET", "podpot.container"),
    ];

    /// Escenario «Historia desde el journal»: con identidad
    /// declarada y journal alcanzable, las acciones de antes
    /// del arranque aparecen y la fuente dice journal; las
    /// líneas sin marca de la unidad no se enseñan.
    #[tokio::test]
    async fn la_historia_sale_del_journal_propio() {
        let doble = Arc::new(FakeJournal::con([
            accion_de_antes("antes-1", 1_000, "label:antes/web.container"),
            LineaCruda::nueva("podpot.service", "escuchando en 127.0.0.1:8080"),
        ]));
        let entorno =
            crate::test_support::entorno_oidc_con_registros_y_vars(doble, &IDENTIDAD).await;

        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/actions",
            &cookie_de_sesion(),
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["source"], "journal");
        assert_eq!(cuerpo["data"]["journal"]["state"], "ok");
        let acciones = cuerpo["data"]["actions"]
            .as_array()
            .expect("la lista de acciones");
        assert!(
            acciones.iter().any(|accion| accion["id"] == "antes-1"
                && accion["actor"] == "sub-antes"
                && accion["target"] == "label:antes/web.container"),
            "la acción de antes del arranque aparece: {cuerpo}"
        );
        assert!(
            acciones
                .iter()
                .all(|accion| accion["target"] != "escuchando en 127.0.0.1:8080"),
            "las líneas sin marca no se enseñan: {cuerpo}"
        );
    }

    /// Escenario «Sin journal alcanzable»: la fuente dice
    /// memoria, el degradado nombra el montaje y lo registrado
    /// desde el arranque se enseña.
    #[tokio::test]
    async fn sin_journal_se_ensena_la_memoria_etiquetada() {
        let registrada =
            crate::acciones::registrar("sub-1", "restart", "label:memoria/web.container", "ok");
        let doble = Arc::new(FakeJournal::degradado(
            "no se encontró ningún directorio de journal",
            Some("Volume=/run/log/journal:/run/log/journal:ro".to_owned()),
        ));
        let entorno =
            crate::test_support::entorno_oidc_con_registros_y_vars(doble, &IDENTIDAD).await;

        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/actions",
            &cookie_de_sesion(),
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["source"], "memory");
        assert_eq!(cuerpo["data"]["journal"]["state"], "degraded");
        assert_eq!(
            cuerpo["data"]["journal"]["missing_mount"],
            "Volume=/run/log/journal:/run/log/journal:ro"
        );
        assert!(
            cuerpo["data"]["actions"]
                .as_array()
                .expect("la lista")
                .iter()
                .any(|accion| accion["id"] == registrada.id),
            "lo de desde el arranque se enseña: {cuerpo}"
        );
    }

    /// Escenario «Sin unidad propia declarada»: memoria y
    /// motivo, sin adivinar ninguna unidad.
    #[tokio::test]
    async fn sin_identidad_declarada_no_se_adivina_la_unidad() {
        let entorno = entorno_con_registros(Arc::new(FakeJournal::con([accion_de_antes(
            "antes-2",
            1_000,
            "label:antes/web.container",
        )])))
        .await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/actions").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["source"], "memory");
        assert!(
            cuerpo["data"]["journal"]["reason"]
                .as_str()
                .is_some_and(|motivo| motivo.contains("PODPOT_SELF_UNIT")),
            "el motivo nombra lo que falta declarar: {cuerpo}"
        );
        assert!(
            cuerpo["data"]["journal"].get("missing_mount").is_none(),
            "no falta un montaje, falta declarar: {cuerpo}"
        );
    }

    /// Escenario «Sin sesión en modo OIDC»: el gate contesta
    /// antes de leer ningún journal.
    #[tokio::test]
    async fn sin_sesion_en_oidc_da_401() {
        let entorno =
            entorno_oidc_con_extra(Arc::new(FakeSystemd::demo()), EMISOR_CAIDO, &IDENTIDAD).await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/actions").await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(cuerpo["error"]["code"], "unauthorized");
    }

    /// En loopback sin sesión se atiende igual y lo registrado
    /// sin sesión lleva su actor dicho.
    #[tokio::test]
    async fn en_loopback_sin_sesion_se_atiende() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/actions").await;

        assert_eq!(status, StatusCode::OK);
        assert!(cuerpo["data"]["actions"].is_array(), "{cuerpo}");
    }
}

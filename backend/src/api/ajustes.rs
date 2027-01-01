//! Las rutas de Ajustes.
//!
//! `GET /api/v1/settings` enseña valores, origen por
//! clave y degradado dicho tras la cerradura;
//! `PUT /api/v1/settings` guarda el conjunto entero en
//! HOME, lo aplica en caliente y reconstruye el webhook
//! sin reiniciar. Reautenticación reciente solo cuando
//! cambia la URL del webhook o su mando: es un destino
//! de salida nuevo. La URL viaja solo a quien ya puede
//! ver Ajustes; nunca al registro ni a errores.

use std::collections::BTreeMap;

use axum::body::Bytes;
use axum::extract::{Extension, State};
use serde::Serialize;

use crate::ajustes::{
    Ajustes, AjustesError, Degradado, FotoAjustes, FrecuenciaComprobacion, IdiomaAjuste, Origen,
    PoliticaDefecto, ResumenEstado, WebhookAjuste, hora_valida, url_webhook_valida,
};
use crate::api::registrar_accion;
use crate::api::response::ApiResponse;
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::editor::Huella;
use crate::error::AppError;
use crate::state::AppState;

/// La vista de Ajustes tal y como viaja al panel.
#[derive(Debug, Clone, Serialize)]
pub struct VistaAjustes {
    /// Política por defecto de servicios nuevos.
    pub default_auto_update: String,
    /// Frecuencia de comprobación periódica.
    pub check_frequency: String,
    /// Hora diaria o semanal.
    pub check_time: String,
    /// Aviso por webhook de actualización disponible.
    pub webhook_update_available: bool,
    /// URL efectiva del webhook, si está encendido.
    pub webhook_url: Option<String>,
    /// Quién manda el webhook: archivo, semilla o apagado.
    pub webhook_state: String,
    /// Si la variable heredada queda tapada por Ajustes.
    pub webhook_legacy_tapped: bool,
    /// Ventana de vuelta atrás, en minutos.
    pub rollback_window_minutes: u32,
    /// Plazo de protección, en días.
    pub rollback_retention_days: u32,
    /// Preferencia de idioma: `auto`, `es` o `en`.
    pub language: String,
    /// Origen por clave.
    pub origins: BTreeMap<String, Origen>,
    /// Claves desconocidas conservadas.
    pub unknown_keys: Vec<String>,
    /// Error del archivo al leerlo.
    pub file_error: Option<String>,
    /// Solo lectura degradada, si la hay.
    pub read_only: Option<Degradado>,
    /// Avisos de resolución de rutas.
    pub path_warnings: Vec<String>,
    /// Ruta del archivo, si se resolvió.
    pub path: Option<String>,
    /// Huella leída, para guardar sobre ella.
    pub fingerprint: Option<Huella>,
    /// Estado de actualizaciones resumido.
    pub update_state: ResumenEstado,
}

fn vista(state: &AppState, foto: FotoAjustes) -> VistaAjustes {
    let ajustes = &foto.ajustes;
    let semilla = state.config.webhook_url.as_deref();
    let (webhook_state, webhook_legacy_tapped) = match &ajustes.webhook {
        WebhookAjuste::Url(_) => ("set", semilla.is_some()),
        WebhookAjuste::Apagado => ("disabled", semilla.is_some()),
        WebhookAjuste::SinDecir if semilla.is_some() => ("legacy", false),
        WebhookAjuste::SinDecir => ("unset", false),
    };
    VistaAjustes {
        default_auto_update: ajustes.default_auto_update.as_str().to_owned(),
        check_frequency: ajustes.check_frequency.as_str().to_owned(),
        check_time: ajustes.check_time.clone(),
        webhook_update_available: ajustes.webhook_update_available,
        webhook_url: ajustes.webhook_efectivo(semilla).map(str::to_owned),
        webhook_state: webhook_state.to_owned(),
        webhook_legacy_tapped,
        rollback_window_minutes: ajustes.rollback_window_minutes,
        rollback_retention_days: ajustes.rollback_retention_days,
        language: ajustes.language.as_str().to_owned(),
        origins: foto.origenes,
        unknown_keys: foto.desconocidas,
        file_error: foto.error_archivo,
        read_only: foto.solo_lectura,
        path_warnings: foto.avisos,
        path: foto.ruta.map(|ruta| ruta.display().to_string()),
        fingerprint: foto.huella,
        update_state: state.estado_actualizaciones.resumen(),
    }
}

/// `GET /api/v1/settings` — valores con su origen.
pub async fn obtener_ajustes(
    State(state): State<AppState>,
) -> Result<ApiResponse<VistaAjustes>, AppError> {
    Ok(ApiResponse::new(vista(&state, state.ajustes.foto())))
}

const CAMPOS: [&str; 9] = [
    "default_auto_update",
    "check_frequency",
    "check_time",
    "webhook_update_available",
    "webhook_url",
    "rollback_window_minutes",
    "rollback_retention_days",
    "language",
    "fingerprint",
];

fn candidato(bytes: &[u8]) -> Result<(Ajustes, Option<Huella>), AppError> {
    let valor: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| {
        AppError::BadRequest("el cuerpo de Ajustes no es el objeto esperado".to_owned())
    })?;
    let Some(objeto) = valor.as_object() else {
        return Err(AppError::BadRequest(
            "el cuerpo de Ajustes no es el objeto esperado".to_owned(),
        ));
    };
    let mut errores: BTreeMap<String, String> = BTreeMap::new();
    for clave in objeto.keys() {
        if !CAMPOS.contains(&clave.as_str()) {
            errores.insert(clave.clone(), "clave no conocida".to_owned());
        }
    }
    let mut ajustes = Ajustes::default();

    match objeto
        .get("default_auto_update")
        .and_then(|v| v.as_str())
        .and_then(PoliticaDefecto::parse)
    {
        Some(politica) => ajustes.default_auto_update = politica,
        None => {
            errores.insert(
                "default_auto_update".to_owned(),
                "se esperaba none, registry o local".to_owned(),
            );
        }
    }
    match objeto
        .get("check_frequency")
        .and_then(|v| v.as_str())
        .and_then(FrecuenciaComprobacion::parse)
    {
        Some(frecuencia) => ajustes.check_frequency = frecuencia,
        None => {
            errores.insert(
                "check_frequency".to_owned(),
                "se esperaba off, hourly, every_6_hours, daily o weekly".to_owned(),
            );
        }
    }
    match objeto
        .get("check_time")
        .and_then(|v| v.as_str())
        .filter(|hora| hora_valida(hora))
    {
        Some(hora) => ajustes.check_time = hora.to_owned(),
        None => {
            errores.insert(
                "check_time".to_owned(),
                "se esperaba una hora HH:MM de 24 horas".to_owned(),
            );
        }
    }
    match objeto
        .get("webhook_update_available")
        .and_then(|v| v.as_bool())
    {
        Some(activo) => ajustes.webhook_update_available = activo,
        None => {
            errores.insert(
                "webhook_update_available".to_owned(),
                "se esperaba true o false".to_owned(),
            );
        }
    }
    match objeto.get("webhook_url") {
        Some(serde_json::Value::Null) => ajustes.webhook = WebhookAjuste::Apagado,
        Some(serde_json::Value::String(url)) if url_webhook_valida(url.trim()) => {
            ajustes.webhook = WebhookAjuste::Url(url.trim().to_owned());
        }
        _ => {
            errores.insert(
                "webhook_url".to_owned(),
                "se esperaba una URL http o https con host, o null para apagar".to_owned(),
            );
        }
    }
    match objeto
        .get("rollback_window_minutes")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (1..=60).contains(n))
    {
        Some(n) => ajustes.rollback_window_minutes = n,
        None => {
            errores.insert(
                "rollback_window_minutes".to_owned(),
                "se esperaba un entero entre 1 y 60".to_owned(),
            );
        }
    }
    match objeto
        .get("rollback_retention_days")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (1..=90).contains(n))
    {
        Some(n) => ajustes.rollback_retention_days = n,
        None => {
            errores.insert(
                "rollback_retention_days".to_owned(),
                "se esperaba un entero entre 1 y 90".to_owned(),
            );
        }
    }
    match objeto
        .get("language")
        .and_then(|v| v.as_str())
        .and_then(IdiomaAjuste::parse)
    {
        Some(idioma) => ajustes.language = idioma,
        None => {
            errores.insert(
                "language".to_owned(),
                "se esperaba auto, es o en".to_owned(),
            );
        }
    }
    let huella = match objeto.get("fingerprint") {
        None | Some(serde_json::Value::Null) => None,
        Some(valor) => match serde_json::from_value::<Huella>(valor.clone()) {
            Ok(huella) => Some(huella),
            Err(_) => {
                errores.insert(
                    "fingerprint".to_owned(),
                    "huella no reconocida: recarga Ajustes".to_owned(),
                );
                None
            }
        },
    };

    if errores.is_empty() {
        Ok((ajustes, huella))
    } else {
        Err(AppError::SettingsInvalid(errores))
    }
}

/// `PUT /api/v1/settings` — guarda y aplica en caliente.
pub async fn guardar_ajustes(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaAjustes>, AppError> {
    let identidad = identidad.as_ref().map(|Extension(i)| i);
    let (candidato, huella) = match candidato(&cuerpo) {
        Ok(par) => par,
        Err(error) => {
            registrar_accion(identidad, "settings-save", "settings", "error");
            return Err(error);
        }
    };

    if state.ajustes.cambia_webhook(&candidato)
        && let Err(error) = exigir_autenticacion_reciente(identidad)
    {
        registrar_accion(identidad, "settings-save", "settings", "error");
        return Err(error);
    }

    match state.ajustes.guardar(candidato, huella.as_ref()) {
        Ok(foto) => {
            state.reconstruir_webhook();
            registrar_accion(identidad, "settings-save", "settings", "ok");
            Ok(ApiResponse::new(vista(&state, foto)))
        }
        Err(AjustesError::Invalidos(errores)) => {
            registrar_accion(identidad, "settings-save", "settings", "error");
            Err(AppError::SettingsInvalid(errores))
        }
        Err(AjustesError::Conflicto) => {
            registrar_accion(identidad, "settings-save", "settings", "error");
            Err(AppError::SettingsConflict(
                "el archivo de ajustes cambió en disco desde que se leyó: recarga antes de guardar"
                    .to_owned(),
            ))
        }
        Err(AjustesError::SoloLectura(degradado)) => {
            registrar_accion(identidad, "settings-save", "settings", "blocked");
            Err(AppError::SettingsReadOnly {
                reason: degradado.reason,
                missing_mount: degradado.missing_mount,
            })
        }
        Err(AjustesError::Escritura(motivo)) => {
            registrar_accion(identidad, "settings-save", "settings", "error");
            Err(AppError::Internal(motivo))
        }
    }
}

/// `PUT /api/v1/settings/language` — solo el idioma.
///
/// La cabecera y el campo de Ajustes guardan al instante
/// sin arrastrar el conjunto entero: cambiar de idioma no
/// es un destino de salida nuevo y no pide reautenticación.
pub async fn guardar_idioma(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaAjustes>, AppError> {
    let identidad = identidad.as_ref().map(|Extension(i)| i);
    let idioma = idioma_de_cuerpo(&cuerpo);
    let idioma = match idioma {
        Ok(idioma) => idioma,
        Err(error) => {
            registrar_accion(identidad, "settings-language", "settings", "error");
            return Err(error);
        }
    };
    match state.ajustes.guardar_idioma(idioma) {
        Ok(foto) => {
            registrar_accion(identidad, "settings-language", "settings", "ok");
            Ok(ApiResponse::new(vista(&state, foto)))
        }
        Err(AjustesError::Invalidos(errores)) => {
            registrar_accion(identidad, "settings-language", "settings", "error");
            Err(AppError::SettingsInvalid(errores))
        }
        Err(AjustesError::Conflicto) => {
            registrar_accion(identidad, "settings-language", "settings", "error");
            Err(AppError::SettingsConflict(
                "el archivo de ajustes cambió en disco desde que se leyó: recarga antes de guardar"
                    .to_owned(),
            ))
        }
        Err(AjustesError::SoloLectura(degradado)) => {
            registrar_accion(identidad, "settings-language", "settings", "blocked");
            Err(AppError::SettingsReadOnly {
                reason: degradado.reason,
                missing_mount: degradado.missing_mount,
            })
        }
        Err(AjustesError::Escritura(motivo)) => {
            registrar_accion(identidad, "settings-language", "settings", "error");
            Err(AppError::Internal(motivo))
        }
    }
}

fn idioma_de_cuerpo(bytes: &[u8]) -> Result<IdiomaAjuste, AppError> {
    let valor: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| {
        AppError::BadRequest("el cuerpo de idioma no es el objeto esperado".to_owned())
    })?;
    let Some(objeto) = valor.as_object() else {
        return Err(AppError::BadRequest(
            "el cuerpo de idioma no es el objeto esperado".to_owned(),
        ));
    };
    let mut errores: BTreeMap<String, String> = BTreeMap::new();
    for clave in objeto.keys() {
        if clave != "language" {
            errores.insert(clave.clone(), "clave no conocida".to_owned());
        }
    }
    let idioma = objeto
        .get("language")
        .and_then(|v| v.as_str())
        .and_then(IdiomaAjuste::parse);
    if idioma.is_none() {
        errores.insert(
            "language".to_owned(),
            "se esperaba auto, es o en".to_owned(),
        );
    }
    match (idioma, errores.is_empty()) {
        (Some(idioma), true) => Ok(idioma),
        _ => Err(AppError::SettingsInvalid(errores)),
    }
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::json;

    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{
        EMISOR_CAIDO, cookie_de_sesion_con_auth_time_hace, entorno, entorno_oidc_con_extra,
        peticion, peticion_json, peticion_json_con_cookie,
    };

    fn cuerpo_ajustes(webhook_url: serde_json::Value) -> serde_json::Value {
        json!({
            "default_auto_update": "registry",
            "check_frequency": "daily",
            "check_time": "04:00",
            "webhook_update_available": false,
            "webhook_url": webhook_url,
            "rollback_window_minutes": 10,
            "rollback_retention_days": 7,
            "language": "auto",
            "fingerprint": null
        })
    }

    #[tokio::test]
    async fn leer_y_guardar_aplica_en_caliente_sin_publicar_en_registro() {
        let entorno = entorno().await;
        let (status, lectura) = peticion(&entorno.app(), Method::GET, "/api/v1/settings").await;
        assert_eq!(status, StatusCode::OK, "{lectura}");
        assert_eq!(lectura["data"]["origins"]["webhook_url"], "default");
        assert_eq!(lectura["data"]["webhook_state"], "unset");

        let (status, guardado) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings",
            cuerpo_ajustes(json!("https://example.test/credencial-distinguible")),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{guardado}");
        assert_eq!(guardado["data"]["webhook_state"], "set");
        assert!(entorno.state().webhook.activo());
        assert!(entorno.settings_path().exists());

        let acciones = crate::acciones::ventana();
        assert!(
            acciones
                .iter()
                .any(|accion| accion.action == "settings-save" && accion.result == "ok"),
            "el cambio queda registrado"
        );
        assert!(
            !format!("{acciones:?}").contains("credencial-distinguible"),
            "la URL no entra en el registro"
        );
    }

    #[tokio::test]
    async fn invalido_contesta_por_clave_sin_repetir_la_url() {
        let entorno = entorno().await;
        let mut invalido = cuerpo_ajustes(json!("ftp://example.test/credencial-distinguible"));
        invalido["check_time"] = json!("25:99");
        let (status, respuesta) =
            peticion_json(&entorno.app(), Method::PUT, "/api/v1/settings", invalido).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{respuesta}");
        assert_eq!(respuesta["error"]["code"], "settings_invalid");
        assert!(respuesta["error"]["details"]["fields"]["webhook_url"].is_string());
        assert!(respuesta["error"]["details"]["fields"]["check_time"].is_string());
        assert!(
            !respuesta.to_string().contains("credencial-distinguible"),
            "el error no repite la URL: {respuesta}"
        );
        assert!(!entorno.settings_path().exists());
    }

    #[tokio::test]
    async fn reauth_solo_cuando_cambia_la_url() {
        let entorno =
            entorno_oidc_con_extra(std::sync::Arc::new(FakeSystemd::demo()), EMISOR_CAIDO, &[])
                .await;
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);

        // Sin tocar la URL, sesión vieja basta.
        let (status, respuesta) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings",
            &vieja,
            cuerpo_ajustes(json!(null)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{respuesta}");

        // Poner una URL es destino de salida nuevo.
        let (status, respuesta) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings",
            &vieja,
            cuerpo_ajustes(json!("https://example.test/hook")),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{respuesta}");
        assert_eq!(respuesta["error"]["code"], "reauth_required");
        assert!(!entorno.state().webhook.activo());

        let reciente = cookie_de_sesion_con_auth_time_hace(60);
        let (status, respuesta) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings",
            &reciente,
            cuerpo_ajustes(json!("https://example.test/hook")),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{respuesta}");
        assert!(entorno.state().webhook.activo());
    }

    #[tokio::test]
    async fn la_semilla_heredada_se_ensena_y_ajustes_la_tapa() {
        let entorno = entorno_oidc_con_extra(
            std::sync::Arc::new(FakeSystemd::demo()),
            EMISOR_CAIDO,
            &[("PODPOT_WEBHOOK_URL", "https://example.test/heredado")],
        )
        .await;
        let reciente = cookie_de_sesion_con_auth_time_hace(60);
        let (status, lectura) = crate::test_support::peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/settings",
            &reciente,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{lectura}");
        assert_eq!(lectura["data"]["webhook_state"], "legacy");
        assert_eq!(lectura["data"]["origins"]["webhook_url"], "legacy_env");
        assert!(entorno.state().webhook.activo());

        let (status, guardado) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings",
            &reciente,
            cuerpo_ajustes(json!(null)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{guardado}");
        assert_eq!(guardado["data"]["webhook_state"], "disabled");
        assert_eq!(guardado["data"]["webhook_legacy_tapped"], true);
        assert!(!entorno.state().webhook.activo());
    }

    #[tokio::test]
    async fn idioma_se_guarda_solo_sin_reauth_ni_arrastrar_webhook() {
        let entorno =
            entorno_oidc_con_extra(std::sync::Arc::new(FakeSystemd::demo()), EMISOR_CAIDO, &[])
                .await;
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, respuesta) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings/language",
            &vieja,
            json!({"language": "en"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{respuesta}");
        assert_eq!(respuesta["data"]["language"], "en");
        assert_eq!(respuesta["data"]["origins"]["language"], "file");
        assert_eq!(respuesta["data"]["webhook_state"], "unset");

        let (status, respuesta) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/settings/language",
            &vieja,
            json!({"language": "fr", "webhook_url": "https://example.test/x"}),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{respuesta}");
        assert!(respuesta["error"]["details"]["fields"]["language"].is_string());
        assert!(respuesta["error"]["details"]["fields"]["webhook_url"].is_string());
        assert!(!entorno.state().webhook.activo());
        assert!(
            crate::acciones::ventana()
                .iter()
                .any(|a| a.action == "settings-language" && a.result == "ok")
        );
    }
}

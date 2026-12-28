//! La ruta pública de salud.
//!
//! Es lo que un orquestador consulta para saber si el proceso está en pie, así
//! que no lleva autenticación y no toca el bus de D-Bus: un monitor que
//! dependiera de systemd no podría distinguir «podpot está roto» de «systemd
//! está ocupado». Publica lo mínimo —estado y modo de autenticación—: ni la
//! versión ni la dirección de escucha, que solo servían para reconocer el
//! despliegue a quien no tiene sesión.

use axum::extract::State;
use serde::Serialize;

use crate::api::response::ApiResponse;
use crate::state::AppState;

/// El cuerpo de la respuesta de salud.
#[derive(Debug, Serialize)]
pub struct Health {
    /// Estado del proceso: `ok` mientras se pueda atender.
    pub status: &'static str,
    /// El modo de autenticación activo: `oidc` o `disabled`.
    ///
    /// Es lo que el panel consulta —antes de llamar a ninguna ruta protegida—
    /// para decidir si monta la guarda de sesión: en modo `oidc` sin sesión, la
    /// primera llamada a una ruta de negocio daría `401` sin haber intentado
    /// entrar, así que el modo tiene que poder leerse de una ruta pública.
    pub auth_mode: &'static str,
}

/// `GET /api/v1/health` — el proceso está vivo, y nada más que eso.
pub async fn health(State(state): State<AppState>) -> ApiResponse<Health> {
    ApiResponse::new(Health {
        status: "ok",
        auth_mode: state.config.auth.as_str(),
    })
}

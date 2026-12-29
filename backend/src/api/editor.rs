//! Las rutas de contenido del editor seguro.
//!
//! `GET`, `PUT` y `POST /api/v1/editor/quadlets/{file}/content`,
//! `GET …/backups`, `POST …/restore` y `GET /api/v1/editor/generator`
//! sobre un Quadlet descubierto, identificado por su nombre de
//! archivo, y las rutas de referenciado bajo
//! `/api/v1/editor/references/{entity}/…`, identificadas por entidad,
//! clave y valor declarados y resueltas contra el modelo reconstruido:
//! la API no acepta una ruta libre. La ruta no decide nada: el
//! pipeline vive en [`crate::editor`] y la traducción de errores en
//! [`crate::error`], con detalle estructurado cuando el desenlace lo
//! necesita.
//!
//! Abrir un Quadlet no pide reautenticación reciente, como leer la
//! definición hoy. Guardar, crear y restaurar son delicados, y abrir,
//! listar copias, guardar y restaurar un referenciado también,
//! porque puede enseñar un secreto: autenticación reciente antes de
//! resolver o tocar el disco. La Quadlet propia se edita validada sin
//! aplicar hasta el siguiente reinicio; parar y borrar siguen
//! bloqueados en sus rutas. Cada acción se registra con actor,
//! archivo, acción y resultado, nunca con contenido ni con la salida
//! del generador.
//!
//! El cuerpo se deserializa a mano, como en el resto de la casa, para
//! que el rechazo lleve la envoltura y no cite el valor recibido.

use axum::body::Bytes;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::editor::copias::CopiaInfo;
use crate::editor::generador::EstadoGenerador;
use crate::editor::{
    Abierto, EditorError, Guardado, GuardadoReferenciado, GuardadoSeguro, Huella,
    ReferenciadoAbierto,
};
use crate::error::AppError;
use crate::modelo::{self, ReferenciadoResuelto};
use crate::state::AppState;

/// El cuerpo de guardar: contenido entero y huella base.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Guardar {
    content: String,
    base_fingerprint: Huella,
}

/// El cuerpo de crear: el texto entero de la plantilla editada.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Crear {
    content: String,
}

/// El cuerpo de restaurar: copia por identificador y huella base.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Restaurar {
    backup_id: String,
    base_fingerprint: Huella,
}

/// La identidad de un referenciado en la consulta: clave y valor
/// declarados exactos. La entidad va en la ruta. Es `pub` porque el
/// manejador que la extrae también lo es.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentidadReferencia {
    key: String,
    value: String,
}

/// El cuerpo de guardar un referenciado: identidad declarada,
/// contenido entero y huella base.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GuardarReferenciado {
    key: String,
    value: String,
    content: String,
    base_fingerprint: Huella,
}

/// El cuerpo de restaurar un referenciado: identidad declarada,
/// copia por identificador y huella base.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RestaurarReferenciado {
    key: String,
    value: String,
    backup_id: String,
    base_fingerprint: Huella,
}

/// El pipeline compuesto desde el estado.
fn pipeline(state: &AppState) -> GuardadoSeguro<'_> {
    GuardadoSeguro::new(
        &state.config.quadlet_dir,
        state.config.backup_dir.as_deref(),
        state.generador.as_ref(),
        state.systemd.as_ref(),
    )
}

/// Quién guarda, para el manifiesto y el registro.
fn actor(identidad: Option<&Extension<SessionIdentity>>) -> &str {
    identidad
        .map(|Extension(i)| i.sub.as_str())
        .unwrap_or("sin-sesion")
}

/// La guarda de guardar, crear y restaurar, antes de tocar el
/// disco: autenticación reciente. La Quadlet propia también pasa
/// por aquí: editarla validada está permitido y lo que sigue
/// bloqueado es pararla y borrarla.
fn guarda(identidad: Option<&Extension<SessionIdentity>>) -> Result<(), AppError> {
    exigir_autenticacion_reciente(identidad.map(|Extension(i)| i))
}

/// Deserializa un cuerpo del editor sin citar el valor recibido.
fn cuerpo<T: for<'de> Deserialize<'de>>(bytes: &[u8], que: &str) -> Result<T, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo del editor rechazado");
        AppError::BadRequest(format!("el cuerpo no es {que} válido"))
    })
}

/// Si el desenlace cambió el disco aunque contestara error: la recarga
/// falló con el archivo ya guardado y el modelo tiene que enterarse.
fn cambio_el_disco(resultado: &Result<Guardado, EditorError>) -> bool {
    resultado.is_ok() || matches!(resultado, Err(EditorError::RecargaFallida { .. }))
}

/// Resuelve la tripleta contra el modelo reconstruido.
///
/// Solo lo que un archivo descubierto declara como referencia de
/// sistema de archivos existe para esta API: lo demás es
/// `reference_not_found` sin leer ningún archivo.
async fn resolver_referenciado(
    state: &AppState,
    entidad: &str,
    clave: &str,
    valor: &str,
) -> Result<ReferenciadoResuelto, AppError> {
    let instantanea = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    modelo::buscar_referenciado(&instantanea, entidad, clave, valor)
        .ok_or_else(|| EditorError::ReferenciaNoEncontrada.into())
}

/// El objetivo que se registra de un referenciado: entidad, clave,
/// ruta real y tarjetas afectadas. Nunca contenido.
fn objetivo_referenciado(resuelto: &ReferenciadoResuelto) -> String {
    format!(
        "{} {}={} ruta={} tarjetas={}",
        resuelto.entity_id,
        resuelto.referencia.key,
        resuelto.referencia.value,
        resuelto
            .referencia
            .real_path
            .as_deref()
            .or(resuelto.referencia.file_path.as_deref())
            .unwrap_or("-"),
        resuelto.affected_cards.join(",")
    )
}

/// La identidad de la consulta, o el rechazo con envoltura.
fn identidad_consulta(
    params: Result<Query<IdentidadReferencia>, QueryRejection>,
) -> Result<IdentidadReferencia, AppError> {
    match params {
        Ok(Query(identidad)) => Ok(identidad),
        Err(_) => Err(AppError::BadRequest(
            "la consulta tiene que llevar key y value declarados".to_owned(),
        )),
    }
}

/// `GET /api/v1/editor/quadlets/{file}/content` — abre el texto entero
/// con su huella, sus copias y el estado del generador.
pub async fn abrir(
    State(state): State<AppState>,
    Path(nombre): Path<String>,
) -> Result<(StatusCode, ApiResponse<Abierto>), AppError> {
    let mut abierto = pipeline(&state).abrir(&nombre).await?;
    abierto.protected = state.config.es_quadlet_propia(&nombre);
    Ok((StatusCode::OK, ApiResponse::new(abierto)))
}

/// `GET /api/v1/editor/generator` — el estado del generador, para
/// que crear también nazca en solo lectura con motivo cuando no hay
/// generador alcanzable.
pub async fn estado_generador(
    State(state): State<AppState>,
) -> Result<(StatusCode, ApiResponse<EstadoGenerador>), AppError> {
    Ok((StatusCode::OK, ApiResponse::new(state.generador.estado())))
}

/// `POST /api/v1/editor/quadlets/{file}/content` — crea un archivo
/// nuevo por el pipeline, sin pisar y sin arrancar nada.
pub async fn crear(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<Guardado>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "create-content",
            &nombre,
            "error",
        );
        return Err(error);
    }

    let peticion: Crear = cuerpo(&bytes, "una creación de contenido")?;
    let resultado = pipeline(&state).crear(&nombre, &peticion.content).await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "create-content",
        &nombre,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    if cambio_el_disco(&resultado) {
        avisar_modelo(&state);
    }

    Ok((StatusCode::CREATED, ApiResponse::new(resultado?)))
}

/// `GET /api/v1/editor/quadlets/{file}/backups` — las copias previas.
pub async fn copias(
    State(state): State<AppState>,
    Path(nombre): Path<String>,
) -> Result<(StatusCode, ApiResponse<Vec<CopiaInfo>>), AppError> {
    let copias = pipeline(&state).listar_copias(&nombre).await?;
    Ok((StatusCode::OK, ApiResponse::new(copias)))
}

/// `PUT /api/v1/editor/quadlets/{file}/content` — guarda el texto
/// entero por el pipeline seguro.
pub async fn guardar(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<Guardado>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "edit-content",
            &nombre,
            "error",
        );
        return Err(error);
    }

    let peticion: Guardar = cuerpo(&bytes, "un guardado de contenido")?;
    let resultado = pipeline(&state)
        .guardar(
            &nombre,
            &peticion.content,
            &peticion.base_fingerprint,
            actor(identidad.as_ref()),
        )
        .await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "edit-content",
        &nombre,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    if cambio_el_disco(&resultado) {
        avisar_modelo(&state);
    }

    Ok((StatusCode::OK, ApiResponse::new(resultado?)))
}

/// `POST /api/v1/editor/quadlets/{file}/restore` — restaura una copia
/// previa por el mismo pipeline.
pub async fn restaurar(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<Guardado>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "restore-content",
            &nombre,
            "error",
        );
        return Err(error);
    }

    let peticion: Restaurar = cuerpo(&bytes, "una restauración de copia")?;
    let resultado = pipeline(&state)
        .restaurar(
            &nombre,
            &peticion.backup_id,
            &peticion.base_fingerprint,
            actor(identidad.as_ref()),
        )
        .await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "restore-content",
        &nombre,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    if cambio_el_disco(&resultado) {
        avisar_modelo(&state);
    }

    Ok((StatusCode::OK, ApiResponse::new(resultado?)))
}

/// `GET /api/v1/editor/references/{entity}/content?key=…&value=…` —
/// abre un referenciado declarado, con reautenticación reciente
/// antes de resolver: puede enseñar un secreto.
pub async fn abrir_referenciado(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(entidad): Path<String>,
    params: Result<Query<IdentidadReferencia>, QueryRejection>,
) -> Result<(StatusCode, ApiResponse<ReferenciadoAbierto>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "open-reference",
            &entidad,
            "error",
        );
        return Err(error);
    }
    let consulta = identidad_consulta(params)?;
    let resuelto = resolver_referenciado(&state, &entidad, &consulta.key, &consulta.value).await;
    let resultado = match resuelto {
        Ok(resuelto) => {
            let objetivo = objetivo_referenciado(&resuelto);
            let resultado = pipeline(&state).abrir_referenciado(&resuelto).await;
            registrar_accion(
                identidad.as_ref().map(|Extension(i)| i),
                "open-reference",
                &objetivo,
                if resultado.is_ok() { "ok" } else { "error" },
            );
            resultado
        }
        Err(error) => return Err(error),
    };
    Ok((StatusCode::OK, ApiResponse::new(resultado?)))
}

/// `GET /api/v1/editor/references/{entity}/backups?key=…&value=…` —
/// las copias previas de un referenciado, también delicadas: enseñan
/// metadatos de un posible secreto.
pub async fn copias_referenciado(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(entidad): Path<String>,
    params: Result<Query<IdentidadReferencia>, QueryRejection>,
) -> Result<(StatusCode, ApiResponse<Vec<CopiaInfo>>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "list-reference-backups",
            &entidad,
            "error",
        );
        return Err(error);
    }
    let consulta = identidad_consulta(params)?;
    let resuelto = resolver_referenciado(&state, &entidad, &consulta.key, &consulta.value).await?;
    let objetivo = objetivo_referenciado(&resuelto);
    let resultado = pipeline(&state).listar_copias_referenciado(&resuelto).await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "list-reference-backups",
        &objetivo,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    Ok((StatusCode::OK, ApiResponse::new(resultado?)))
}

/// `PUT /api/v1/editor/references/{entity}/content` — guarda un
/// referenciado declarado sin generador ni recarga.
pub async fn guardar_referenciado(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(entidad): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<GuardadoReferenciado>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "edit-reference",
            &entidad,
            "error",
        );
        return Err(error);
    }
    let peticion: GuardarReferenciado = cuerpo(&bytes, "un guardado de referenciado")?;
    let resuelto = resolver_referenciado(&state, &entidad, &peticion.key, &peticion.value).await?;
    let objetivo = objetivo_referenciado(&resuelto);
    let resultado = pipeline(&state)
        .guardar_referenciado(
            &resuelto,
            &peticion.content,
            &peticion.base_fingerprint,
            actor(identidad.as_ref()),
        )
        .await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "edit-reference",
        &objetivo,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    if resultado.as_ref().is_ok_and(|guardado| !guardado.unchanged) {
        avisar_modelo(&state);
    }
    Ok((StatusCode::OK, ApiResponse::new(resultado?)))
}

/// `POST /api/v1/editor/references/{entity}/restore` — restaura una
/// copia de un referenciado por el mismo camino.
pub async fn restaurar_referenciado(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(entidad): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<GuardadoReferenciado>), AppError> {
    if let Err(error) = guarda(identidad.as_ref()) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "restore-reference",
            &entidad,
            "error",
        );
        return Err(error);
    }
    let peticion: RestaurarReferenciado = cuerpo(&bytes, "una restauración de referenciado")?;
    let resuelto = resolver_referenciado(&state, &entidad, &peticion.key, &peticion.value).await?;
    let objetivo = objetivo_referenciado(&resuelto);
    let resultado = pipeline(&state)
        .restaurar_referenciado(
            &resuelto,
            &peticion.backup_id,
            &peticion.base_fingerprint,
            actor(identidad.as_ref()),
        )
        .await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "restore-reference",
        &objetivo,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    if resultado.as_ref().is_ok_and(|guardado| !guardado.unchanged) {
        avisar_modelo(&state);
    }
    Ok((StatusCode::OK, ApiResponse::new(resultado?)))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};
    use serde_json::json;

    use crate::editor::generador::fake::FakeGenerador;
    use crate::test_support::{
        capturar_log, cookie_de_sesion_con_auth_time_hace, entorno_con_editor,
        entorno_oidc_con_editor, peticion, peticion_con_cabeceras, peticion_con_cookie,
        peticion_json, peticion_json_con_cookie,
    };

    const WEB: &str = "[Container]\nImage=docker.io/library/nginx:1.27\nLabel=podpot.stack=web\n";
    const WEB_NUEVA: &str =
        "[Container]\nImage=docker.io/library/nginx:1.28\nLabel=podpot.stack=web\n";

    fn escribir_web(entorno: &crate::test_support::Entorno) {
        std::fs::write(entorno.quadlet_dir().join("web.container"), WEB).expect("web");
    }

    /// Abrir devuelve texto, huella, copias y estado del generador;
    /// guardar válido copia y contesta la huella nueva, sin que el
    /// contenido aparezca en el registro de la acción.
    #[tokio::test]
    async fn abrir_y_guardar_por_la_api() {
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::valida())).await;
        escribir_web(&entorno);

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["content"], WEB);
        assert_eq!(cuerpo["data"]["kind"], "container");
        assert_eq!(cuerpo["data"]["generator"]["available"], true);
        assert_eq!(
            cuerpo["data"]["backups"].as_array().expect("copias").len(),
            0
        );
        let huella = cuerpo["data"]["fingerprint"].clone();

        let (registro, _guardia) = capturar_log();
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB_NUEVA, "base_fingerprint": huella}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["reloaded"], true);
        assert_eq!(cuerpo["data"]["unchanged"], false);
        assert!(cuerpo["data"]["backup_id"].is_string(), "{cuerpo}");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB_NUEVA
        );
        assert!(
            !registro.texto().contains("nginx:1.28"),
            "el contenido editado no va al registro"
        );

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/backups",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"].as_array().expect("copias").len(), 1);
        assert!(
            std::fs::read_dir(entorno.backup_dir())
                .expect("directorio de copias")
                .count()
                >= 2,
            "la copia y su manifiesto viven en el directorio de copias"
        );
    }

    /// Sin generador, abrir funciona y guardar bloquea con motivo y
    /// rutas buscadas, sin tocar el archivo.
    #[tokio::test]
    async fn sin_generador_la_api_bloquea_guardar() {
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::no_alcanzable())).await;
        escribir_web(&entorno);

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["generator"]["available"], false);
        let huella = cuerpo["data"]["fingerprint"].clone();

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB_NUEVA, "base_fingerprint": huella}),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "generator_unavailable");
        assert!(
            !cuerpo["error"]["details"]["searched_paths"]
                .as_array()
                .expect("buscadas")
                .is_empty(),
            "{cuerpo}"
        );
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB
        );
    }

    /// El generador rechaza: 422 con su salida en el detalle y el
    /// archivo intacto. El conflicto: 409 con lo que hay en disco.
    #[tokio::test]
    async fn rechazo_y_conflicto_llevan_detalle() {
        let entorno =
            entorno_con_editor(Arc::new(FakeGenerador::rechaza("error: clave inventada"))).await;
        escribir_web(&entorno);
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
        )
        .await;
        let huella = cuerpo["data"]["fingerprint"].clone();

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB_NUEVA, "base_fingerprint": huella}),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "generator_rejected");
        assert_eq!(
            cuerpo["error"]["details"]["generator_output"],
            "error: clave inventada"
        );

        // Conflicto: huella que no casa con el disco.
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::valida())).await;
        escribir_web(&entorno);
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
        )
        .await;
        let huella = cuerpo["data"]["fingerprint"].clone();
        std::fs::write(entorno.quadlet_dir().join("web.container"), WEB_NUEVA)
            .expect("cambio ajeno");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB, "base_fingerprint": huella}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "content_conflict");
        assert_eq!(cuerpo["error"]["details"]["current_content"], WEB_NUEVA);
        assert!(cuerpo["error"]["details"]["current_fingerprint"].is_object());
    }

    /// Guardar y restaurar exigen autenticación reciente; la Quadlet
    /// propia se edita validada con autenticación reciente y abrir
    /// dice que es la propia sin pedir reauth.
    #[tokio::test]
    async fn guardar_exige_reauth_y_la_propia_se_edita_validada() {
        let entorno = entorno_oidc_con_editor(
            Arc::new(FakeGenerador::valida()),
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir_web(&entorno);
        std::fs::write(entorno.quadlet_dir().join("podpot.container"), WEB).expect("propia");

        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let reciente = cookie_de_sesion_con_auth_time_hace(14 * 60);

        // Abrir con autenticación vieja sí: leer no es delicado.
        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
            &vieja,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let huella = cuerpo["data"]["fingerprint"].clone();

        // Guardar con autenticación vieja: reauth y archivo intacto.
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            &vieja,
            json!({"content": WEB_NUEVA, "base_fingerprint": huella}),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB
        );

        // La propia se abre marcada y se guarda validada con
        // autenticación reciente, sin aplicar hasta el reinicio.
        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/podpot.container/content",
            &reciente,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["protected"], true);
        let huella_propia = cuerpo["data"]["fingerprint"].clone();
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/podpot.container/content",
            &reciente,
            json!({"content": WEB_NUEVA, "base_fingerprint": huella_propia}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("podpot.container")).expect("leer"),
            WEB_NUEVA
        );
    }

    /// Crear por la API valida y no pisa; el estado del generador se
    /// consulta sin abrir ningún archivo.
    #[tokio::test]
    async fn crear_por_la_api_y_estado_del_generador() {
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::valida())).await;

        let (status, cuerpo) =
            peticion(&entorno.app(), Method::GET, "/api/v1/editor/generator").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["available"], true);

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB}),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{cuerpo}");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB_NUEVA}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "duplicate");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB
        );
    }

    /// Restaurar por la API vuelve el contenido y copia lo sustituido.
    #[tokio::test]
    async fn restaurar_por_la_api() {
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::valida())).await;
        escribir_web(&entorno);
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
        )
        .await;
        let huella = cuerpo["data"]["fingerprint"].clone();
        let (_, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": WEB_NUEVA, "base_fingerprint": huella}),
        )
        .await;
        let copia = cuerpo["data"]["backup_id"].clone();
        let huella_nueva = cuerpo["data"]["fingerprint"].clone();

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/quadlets/web.container/restore",
            json!({"backup_id": copia, "base_fingerprint": huella_nueva}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB
        );
    }

    /// Codifica un valor declarado para la consulta de la prueba.
    fn en_consulta(valor: &str) -> String {
        valor
            .replace('%', "%25")
            .replace('/', "%2F")
            .replace('=', "%3D")
            .replace('&', "%26")
            .replace('?', "%3F")
            .replace('#', "%23")
            .replace(' ', "%20")
    }

    /// Referenciado accesible y secreto: se abre y se guarda sin
    /// generador ni recarga, con copia y restauración, y su contenido
    /// no aparece en el registro. Lo no declarado se rechaza sin
    /// leerlo y lo fuera de montaje dice el montaje que falta.
    #[tokio::test]
    async fn referenciado_se_abre_guarda_y_restaura_sin_filtrar() {
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::no_alcanzable())).await;
        let casa = tempfile::tempdir().expect("temporal");
        let secreto = casa.path().join("auth.json");
        std::fs::write(&secreto, "{\"clave\":\"vieja-secreta\"}\n").expect("secreto");
        let declarado = secreto.display().to_string();
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            format!(
                "[Container]\nImage=nginx\nLabel=podpot.stack=web\nAuthFile={declarado}\nEnvironmentFile=/no-existe-podpot/web.env\n"
            ),
        )
        .expect("web");

        let ruta = format!(
            "/api/v1/editor/references/web.container/content?key=AuthFile&value={}",
            en_consulta(&declarado)
        );
        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, &ruta).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["content"], "{\"clave\":\"vieja-secreta\"}\n");
        assert_eq!(cuerpo["data"]["affected_cards"][0], "web");
        let huella = cuerpo["data"]["fingerprint"].clone();

        let (registro, _guardia) = capturar_log();
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/references/web.container/content",
            json!({
                "key": "AuthFile",
                "value": declarado,
                "content": "{\"clave\":\"nueva-secreta\"}\n",
                "base_fingerprint": huella
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["reloaded"], false);
        assert!(cuerpo["data"]["backup_id"].is_string(), "{cuerpo}");
        assert_eq!(
            std::fs::read_to_string(&secreto).expect("leer"),
            "{\"clave\":\"nueva-secreta\"}\n"
        );
        let texto_registro = registro.texto();
        assert!(
            !texto_registro.contains("vieja-secreta") && !texto_registro.contains("nueva-secreta"),
            "el contenido referenciado no va al registro"
        );
        let huella_nueva = cuerpo["data"]["fingerprint"].clone();
        let copia = cuerpo["data"]["backup_id"].clone();

        let ruta_copias = format!(
            "/api/v1/editor/references/web.container/backups?key=AuthFile&value={}",
            en_consulta(&declarado)
        );
        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, &ruta_copias).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"].as_array().expect("copias").len(), 1);

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/references/web.container/restore",
            json!({
                "key": "AuthFile",
                "value": declarado,
                "backup_id": copia,
                "base_fingerprint": huella_nueva
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(
            std::fs::read_to_string(&secreto).expect("leer"),
            "{\"clave\":\"vieja-secreta\"}\n"
        );

        // Ruta arbitraria existente pero no declarada: rechazada sin
        // leerla, aunque el archivo exista y sea accesible.
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/references/web.container/content?key=AuthFile&value=%2Fetc%2Fpasswd",
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reference_not_found");
        assert!(
            !cuerpo.to_string().contains("root:"),
            "lo no declarado no se lee: {cuerpo}"
        );

        // Fuera de montaje: no editable con el montaje exacto.
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/references/web.container/content?key=EnvironmentFile&value=%2Fno-existe-podpot%2Fweb.env",
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reference_not_editable");
        assert_eq!(
            cuerpo["error"]["details"]["missing_mount"],
            "Volume=/no-existe-podpot:/no-existe-podpot:rw"
        );
    }

    /// Abrir y guardar un referenciado piden reautenticación
    /// reciente: con la vieja no se enseña contenido ni se toca el
    /// disco; con la reciente se abre.
    #[tokio::test]
    async fn referenciado_exige_reauth_al_abrir_y_guardar() {
        let entorno = entorno_oidc_con_editor(Arc::new(FakeGenerador::valida()), &[]).await;
        let casa = tempfile::tempdir().expect("temporal");
        let secreto = casa.path().join("auth.json");
        std::fs::write(&secreto, "{\"clave\":\"secreta\"}\n").expect("secreto");
        let declarado = secreto.display().to_string();
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            format!("[Container]\nImage=nginx\nAuthFile={declarado}\n"),
        )
        .expect("web");
        let ruta = format!(
            "/api/v1/editor/references/web.container/content?key=AuthFile&value={}",
            en_consulta(&declarado)
        );
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let reciente = cookie_de_sesion_con_auth_time_hace(14 * 60);

        let (status, cuerpo) =
            peticion_con_cookie(&entorno.app(), Method::GET, &ruta, &vieja).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required");
        assert!(
            !cuerpo.to_string().contains("secreta"),
            "sin reauth no se enseña el secreto: {cuerpo}"
        );

        let (status, cuerpo) =
            peticion_con_cookie(&entorno.app(), Method::GET, &ruta, &reciente).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let huella = cuerpo["data"]["fingerprint"].clone();

        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/references/web.container/content",
            &vieja,
            json!({
                "key": "AuthFile",
                "value": declarado,
                "content": "{\"clave\":\"otra\"}\n",
                "base_fingerprint": huella
            }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required");
        assert_eq!(
            std::fs::read_to_string(&secreto).expect("leer"),
            "{\"clave\":\"secreta\"}\n"
        );
    }

    /// El límite de contenido es 1 MiB y el de cuerpo del editor deja
    /// pasar su JSON escapado; por encima del cuerpo, 413 con
    /// envoltura y sin tocar el disco.
    #[tokio::test]
    async fn limites_de_contenido_y_de_cuerpo() {
        let entorno = entorno_con_editor(Arc::new(FakeGenerador::valida())).await;
        escribir_web(&entorno);
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/editor/quadlets/web.container/content",
        )
        .await;
        let huella = cuerpo["data"]["fingerprint"].clone();

        // Contenido de más de 1 MiB: rechazo con tamaño y límite.
        let grande = "x".repeat(1024 * 1024 + 1);
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            json!({"content": grande, "base_fingerprint": huella.clone()}),
        )
        .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "content_too_large");
        assert_eq!(cuerpo["error"]["details"]["limit"], 1024 * 1024);

        // Cuerpo por encima del límite del editor: 413 de la capa.
        let enorme = "x".repeat(crate::api::security::LIMITE_CUERPO_EDITOR + 1);
        let (status, cuerpo) = peticion_con_cabeceras(
            &entorno.app(),
            Method::PUT,
            "/api/v1/editor/quadlets/web.container/content",
            &[
                ("host", "127.0.0.1:8080"),
                ("x-podpot-request", "1"),
                ("content-type", "application/json"),
            ],
            Some(enorme),
        )
        .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "payload_too_large");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container")).expect("leer"),
            WEB
        );
    }
}

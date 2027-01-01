//! El servidor HTTP de podpot.
//!
//! Todo lo que cuelga de `/api/v1/` responde con la misma envoltura: los datos
//! dentro de `data` y los fallos dentro de `error`.
//!
//! Fuera de `/api/v1/` está el panel: si la configuración apunta a un build
//! estático, se sirve desde ahí y **cualquier** ruta que no sea de la API cae al
//! `index.html` —la reserva que necesita una SPA, que resuelve sus rutas en el
//! cliente—. Sin panel, lo que no es de la API es un `404` con la envoltura.

pub mod acciones;
pub mod ajustes;
pub mod auth;
pub mod borrado;
pub mod build;
pub mod comprobacion;
pub mod consumo;
pub mod despliegue;
pub mod down;
pub mod editor;
pub mod health;
pub mod jobs;
pub mod limpieza;
pub mod logs;
pub mod modelo;
pub mod politica;
pub mod quadlets;
pub mod response;
pub mod security;
pub mod temporizador;
pub mod terminal;
pub mod update;
pub mod vuelta_atras;

use std::path::Path;

use axum::Router;
use axum::routing::{get, post};
use tower_http::services::{ServeDir, ServeFile};

use crate::auth::middleware::{self, SessionIdentity};
use crate::error::AppError;
use crate::state::AppState;

/// Registra una acción de negocio como evento estructurado de tracing.
///
/// Sin base de datos, el journal de la unidad es el registro: marca
/// legible de vuelta, actor `sub` si hay sesión, objetivo —fichero o
/// unidad—, acción y resultado, y la ventana en memoria que respalda
/// la vista de últimas acciones. Nunca contenido editado, secretos,
/// credenciales ni email o grupos completos: el `sub` basta para saber
/// quién, y lo demás no se apunta.
pub(crate) fn registrar_accion(
    identidad: Option<&SessionIdentity>,
    accion: &str,
    objetivo: &str,
    resultado: &str,
) {
    crate::acciones::registrar(
        identidad.map(|i| i.sub.as_str()).unwrap_or("sin-sesion"),
        accion,
        objetivo,
        resultado,
    );
}

/// Cancela a mano las observaciones vigentes de unos
/// servicios: parar o reiniciar durante la ventana deja la
/// vuelta atrás en manos de la persona, dicho en el registro.
pub(crate) fn cancelar_observacion_manual(
    state: &crate::state::AppState,
    identidad: Option<&SessionIdentity>,
    servicios: &[String],
) {
    let ahora = crate::comprobacion::ahora_ms();
    let hay_vigentes = crate::comprobacion::anotaciones(&state.estado_actualizaciones)
        .values()
        .any(|a| {
            servicios.contains(&a.service_id) && crate::comprobacion::observacion_vigente(a, ahora)
        });
    if !hay_vigentes {
        return;
    }
    let canceladas = crate::comprobacion::cancelar_observaciones(
        &state.estado_actualizaciones,
        servicios,
        ahora,
    );
    for servicio in &canceladas {
        registrar_accion(
            identidad,
            "rollback-observation-cancel",
            servicio,
            "cancelled",
        );
    }
    if !canceladas.is_empty() {
        state.despertar_vigilancia.notify_one();
        avisar_modelo(state);
    }
}

/// Avisa al canal del modelo de que debe reconstruir la instantánea.
///
/// Tras acciones y escrituras conocidas de podpot: el aviso no lleva
/// datos y quien escucha reconstruye entero, así la foto nueva sale
/// de las tres capas y no de un delta que pueda divergir.
pub(crate) fn avisar_modelo(state: &AppState) {
    let _ = state.avisos_modelo.send(());
}

/// El prefijo bajo el que vive toda la API.
///
/// Es lo que separa las dos mitades del router: por debajo, envoltura JSON; por
/// encima, el panel. Está aquí y no repetido en cada ruta porque es una sola
/// decisión.
const API_PREFIX: &str = "/api/v1";

/// El fichero al que se reserva una ruta de la SPA que no es un fichero.
const PANEL_INDEX: &str = "index.html";

/// Compone el router de la aplicación con su estado.
///
/// La superficie de `/api/v1/` se parte en dos mitades por **lista blanca**: una
/// pública —la salud y, en modo `Oidc`, las tres rutas públicas de autenticación (login, callback y logout)— y
/// una de negocio con el resto, a la que el *gate* de sesión se cuelga con
/// `route_layer` para que no alcance a las públicas. La lista blanca y no una
/// lista negra: así una ruta nueva queda del lado protegido por construcción, sin
/// que nadie tenga que acordarse de colgarle el *gate*.
///
/// Las dos trampas que el router cierra a mano son las de la envoltura única: una
/// ruta que no existe y un método que no está declarado contestan por defecto con
/// un cuerpo vacío, y el contrato exige la envoltura **también ahí**, así que las
/// dos se sustituyen por manejadores propios —y por eso la API va anidada: así su
/// `404` no se confunde con la reserva del panel—.
///
/// La acción va en la ruta —`…/{file}/{action}`— porque es lo que
/// la identifica: `start` sobre una unidad y `stop` sobre la misma unidad son dos
/// recursos distintos, y con la acción en el cuerpo cada petición tendría que
/// llevar uno para decir qué quiere.
pub fn router(state: AppState) -> Router {
    // La salud es lo único público en cualquier modo.
    let public = Router::new().route("/health", get(health::health));

    // La superficie de negocio se parte en lecturas, canales SSE,
    // terminal y mutaciones porque la capa de seguridad HTTP se cuelga
    // solo de las tres últimas —CSRF y Origin en mutaciones, Origin en
    // SSE y en el WebSocket— con
    // `route_layer`, como el *gate*: así no alcanza a los *fallbacks* y
    // el `404`/`405` con envoltura se preserva. Una ruta de mutación
    // nueva tiene que nacer en `mutaciones`, o nacerá sin guarda CSRF.
    // Todo cuelga de la mitad de negocio, y no de la pública, por
    // construcción: el *gate* la alcanza sin que nadie tenga que
    // acordarse.
    let lecturas = Router::new()
        .route("/model", get(modelo::instantanea))
        .route("/deployment", get(despliegue::obtener))
        .route("/actions", get(acciones::ultimas))
        .route("/settings", get(ajustes::obtener_ajustes))
        .route(
            "/auto-update/timer",
            get(temporizador::obtener_temporizador),
        )
        .route(
            "/auto-update/check",
            get(comprobacion::obtener_comprobacion),
        )
        .route("/jobs/{id}", get(jobs::obtener))
        .route("/quadlets/{name}", get(quadlets::leer))
        .route("/editor/generator", get(editor::estado_generador))
        .route("/editor/quadlets/{file}/content", get(editor::abrir))
        .route("/editor/quadlets/{file}/backups", get(editor::copias))
        .route(
            "/editor/references/{entity}/content",
            get(editor::abrir_referenciado),
        )
        .route(
            "/editor/references/{entity}/backups",
            get(editor::copias_referenciado),
        );

    // Los canales en vivo: el del modelo, el de trabajos, el de
    // logs por tarjeta y el de consumo. El SSE queda protegido por el mismo *gate* que el
    // resto: no hay ninguna excepción en el router.
    let canales = Router::new()
        .route("/model/stream", get(modelo::stream))
        .route("/jobs/stream", get(jobs::stream))
        .route("/model/cards/{id}/logs/stream", get(logs::stream))
        .route("/usage/stream", get(consumo::stream))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            security::mutacion_o_sse,
        ));

    // La terminal en su propia mitad: un WebSocket no puede
    // traer la cabecera CSRF, así que su guarda es la de los
    // canales —gate, Host, Origin— más la reautenticación
    // reciente que el manejador comprueba antes de aceptar.
    let terminal = Router::new()
        .route(
            "/model/entities/{file}/terminal/stream",
            get(terminal::stream),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            security::mutacion_o_sse,
        ));

    let mutaciones = Router::new()
        .route("/settings", axum::routing::put(ajustes::guardar_ajustes))
        .route(
            "/settings/language",
            axum::routing::put(ajustes::guardar_idioma),
        )
        .route(
            "/settings/default-auto-update/apply/plan",
            post(politica::plan_aplicar_defecto),
        )
        .route(
            "/settings/default-auto-update/apply",
            post(politica::ejecutar_aplicar_defecto),
        )
        .route(
            "/model/cards/{id}/auto-update/plan",
            post(politica::plan_tarjeta),
        )
        .route(
            "/model/cards/{id}/auto-update",
            post(politica::ejecutar_tarjeta),
        )
        .route(
            "/model/entities/{file}/auto-update/plan",
            post(politica::plan_servicio),
        )
        .route(
            "/model/entities/{file}/auto-update",
            post(politica::ejecutar_servicio),
        )
        .route(
            "/auto-update/timer/enable",
            post(temporizador::activar_temporizador),
        )
        .route(
            "/auto-update/timer/disable",
            post(temporizador::parar_temporizador),
        )
        .route(
            "/auto-update/timer/run",
            post(temporizador::lanzar_inmediata),
        )
        .route("/auto-update/check", post(comprobacion::comprobar_manual))
        .route(
            "/auto-update/self-version",
            post(comprobacion::comprobar_version),
        )
        .route("/auto-update/update/plan", post(update::plan_update_global))
        .route("/auto-update/update", post(update::ejecutar_update_global))
        .route(
            "/auto-update/timer/dry-run",
            post(comprobacion::comprobacion_en_seco),
        )
        .route(
            "/auto-update/timer/schedule",
            post(temporizador::cambiar_hora),
        )
        .route(
            "/auto-update/timer/schedule/remove",
            post(temporizador::quitar_hora_propia),
        )
        .route("/jobs/{id}/cancel", post(jobs::cancelar))
        .route("/cleanup/plan", post(limpieza::plan_limpieza))
        .route("/cleanup", post(limpieza::ejecutar_limpieza))
        .route("/model/cards/{id}/down/plan", post(down::plan_down))
        .route("/model/cards/{id}/down", post(down::ejecutar_down))
        .route(
            "/model/cards/{id}/build/plan",
            post(build::plan_build_tarjeta),
        )
        .route(
            "/model/cards/{id}/build",
            post(build::ejecutar_build_tarjeta),
        )
        .route("/model/cards/{id}/{action}", post(modelo::accionar_tarjeta))
        .route(
            "/model/entities/{file}/build/plan",
            post(build::plan_build_entidad),
        )
        .route(
            "/model/entities/{file}/build",
            post(build::ejecutar_build_entidad),
        )
        .route(
            "/model/cards/{id}/update/plan",
            post(update::plan_update_tarjeta),
        )
        .route(
            "/model/cards/{id}/update",
            post(update::ejecutar_update_tarjeta),
        )
        .route(
            "/model/entities/{file}/update/plan",
            post(update::plan_update_entidad),
        )
        .route(
            "/model/entities/{file}/update",
            post(update::ejecutar_update_entidad),
        )
        .route(
            "/model/entities/{file}/rollback/plan",
            post(vuelta_atras::plan_vuelta_atras),
        )
        .route(
            "/model/entities/{file}/rollback",
            post(vuelta_atras::ejecutar_vuelta_atras),
        )
        .route(
            "/model/entities/{file}/rollback/discard/plan",
            post(vuelta_atras::plan_descarte),
        )
        .route(
            "/model/entities/{file}/rollback/discard",
            post(vuelta_atras::ejecutar_descarte),
        )
        // El diagnóstico de terminal muta en apariencia
        // —sondea la shell con exec cortos— y lleva la
        // guarda CSRF de mutaciones, no la de canales.
        .route(
            "/model/entities/{file}/terminal/check",
            post(terminal::check),
        )
        .route(
            "/model/entities/{file}/{action}",
            post(modelo::accionar_entidad),
        )
        .route(
            "/editor/quadlets/{file}/content",
            axum::routing::put(editor::guardar).post(editor::crear),
        )
        .route("/editor/quadlets/{file}/restore", post(editor::restaurar))
        .route(
            "/editor/references/{entity}/content",
            axum::routing::put(editor::guardar_referenciado),
        )
        .route(
            "/editor/references/{entity}/restore",
            post(editor::restaurar_referenciado),
        )
        .route(
            "/editor/services/{file}/move/plan",
            post(editor::plan_mover),
        )
        .route("/editor/services/{file}/move", post(editor::mover))
        .route(
            "/editor/cards/{id}/rename/plan",
            post(editor::plan_renombrar),
        )
        .route("/editor/cards/{id}/rename", post(editor::renombrar))
        .route(
            "/editor/cards/{id}/delete/plan",
            post(borrado::plan_borrar_tarjeta),
        )
        .route("/editor/cards/{id}/delete", post(borrado::borrar_tarjeta))
        .route(
            "/editor/entities/{file}/delete/plan",
            post(borrado::plan_borrar_entidad),
        )
        .route(
            "/editor/entities/{file}/delete",
            post(borrado::borrar_entidad),
        )
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            security::mutacion_o_sse,
        ));

    let negocio = lecturas.merge(canales).merge(terminal).merge(mutaciones);

    // Con proveedor, el flujo de entrada es público y las rutas de sesión, de
    // negocio; sin él, ni unas ni otras se declaran —contestan el `404` de la
    // casa— y no se monta ninguna capa. El logout es público e idempotente:
    // cerrar sesión sin sesión no es un error, así que no pasa por el *gate*.
    let (public, negocio) = match &state.auth {
        Some(_) => (
            public
                .route("/auth/login", get(auth::login))
                .route("/auth/callback", get(auth::callback))
                // El logout es público pero muta: lleva la guarda CSRF
                // igual que el resto de mutaciones, o una página ajena
                // podría cerrar la sesión de quien la visita.
                .merge(
                    Router::new()
                        .route("/auth/logout", post(auth::logout))
                        .route_layer(axum::middleware::from_fn_with_state(
                            state.clone(),
                            security::mutacion_o_sse,
                        )),
                ),
            negocio.route("/auth/session", get(auth::session)),
        ),
        None => (public, negocio),
    };

    // El *gate* se cuelga **sólo** de la mitad de negocio. `route_layer` y no
    // `layer`: así no alcanza a los *fallbacks* de ruta —un `404` de una ruta
    // inexistente no puede volverse un `401`—, que es justo lo que la API
    // necesita.
    let negocio = match &state.auth {
        Some(_) => negocio.route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::gate,
        )),
        None => negocio,
    };

    // El orden de estas dos líneas del `method_not_allowed_fallback` respecto al
    // `route_layer` de arriba es **semántico**, no cosmético: `method_not_allowed_fallback`
    // sustituye el *fallback* por defecto del `MethodRouter`, y sólo lo sustituye si
    // sigue siendo el de por defecto.
    //
    // Declarado aquí —*después* de colgar la capa—, sustituye un *fallback* que ya
    // estaba envuelto por otro que nunca vio el *gate* —el envoltorio conserva la
    // variante «por defecto», y por eso la sustitución posterior lo pisa—: un método
    // no declarado sobre una ruta de negocio contesta `405` **sin** haber exigido
    // sesión. Es lo que pide el diseño de este change —«un método no permitido da
    // `405`, no `401`»— y lo que preserva el contrato de la casa: la partición no
    // cambia el comportamiento del `405`.
    //
    // Declarado *antes* —sobre `negocio`, antes del `route_layer`— la capa lo
    // envolvería y el *gate* decidiría antes que el enrutado por método, con lo que
    // un método no declarado contestaría `401`. Es la elección de kesto, que prefiere
    // no revelar a quien no ha entrado qué métodos existen; aquí se descarta a
    // propósito porque el contrato de `api-shell` fija el `405` con su envoltura.
    //
    // Medido, no supuesto: invertir las dos líneas pone en rojo
    // `el_405_se_preserva_sin_sesion` —`left: 401, right: 405`—, que es el candado
    // de esta decisión.
    let api = public
        .merge(negocio)
        .fallback(ruta_inexistente)
        .method_not_allowed_fallback(metodo_no_permitido);

    let app = Router::new().nest(API_PREFIX, api);

    // El fallback del router es lo que atiende todo lo que no es de la API: con
    // panel, sus ficheros (y el `index.html` para lo que no sea fichero); sin
    // panel, el `404` de la casa.
    // La capa global de seguridad envuelve todo —API, panel y
    // *fallbacks*—: Host permitido, cuerpo de la API acotado y
    // cabeceras en toda respuesta.
    match state.config.static_dir.as_deref() {
        Some(dir) => app.fallback_service(panel(dir)),
        None => app.fallback(ruta_inexistente),
    }
    .layer(axum::middleware::from_fn_with_state(
        state.clone(),
        security::global,
    ))
    .with_state(state)
}

/// El servicio del panel: el build estático, con reserva a `index.html`.
///
/// `ServeDir` sirve el fichero que corresponde a la ruta —y el `index.html` del
/// directorio cuando la ruta es un directorio—; lo que **no** encuentra lo
/// contesta su servicio de reserva, que es el `index.html` de la raíz. Ésa es la
/// reserva SPA: una ruta como `/unidades/1` no es un fichero, y el panel la
/// resuelve en el cliente.
///
/// Se usa `fallback` y no `not_found_service` porque la reserva SPA es una
/// **respuesta buena** (el `index.html` con su `200`), no un `404` con cuerpo de
/// otro: `not_found_service` forzaría el `404` sobre la reserva y el navegador
/// trataría de cargar el `index.html` como si faltase.
fn panel(dir: &Path) -> ServeDir<ServeFile> {
    ServeDir::new(dir).fallback(ServeFile::new(dir.join(PANEL_INDEX)))
}

/// El `404` de la casa: una ruta que no existe, con la envoltura de error.
async fn ruta_inexistente() -> AppError {
    AppError::NotFound("la ruta solicitada no existe".to_owned())
}

/// El `405` de la casa: la ruta existe pero el método no está declarado.
async fn metodo_no_permitido() -> AppError {
    AppError::MethodNotAllowed("el método no está permitido en esta ruta".to_owned())
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode, header};

    use crate::test_support::proveedor_falso::ProveedorFalso;
    use crate::test_support::{
        EMAIL, SECRETO, SUB, ahora_en_segundos, body_json, cookie_de_sesion,
        cookie_de_sesion_con_caducidad, entorno, entorno_con_panel, entorno_oidc,
        entorno_oidc_con_emisor, header_texto, peticion, peticion_con_cookie, peticion_cruda,
        peticion_cruda_con_cookie, peticion_texto, valor_de_cookie,
    };

    /// Un directorio de panel con un `index.html` reconocible, para las pruebas
    /// que necesitan uno. Se devuelve el `TempDir` para que viva hasta el final:
    /// soltarlo borraría el directorio que se está sirviendo.
    fn panel_de_prueba() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");

        std::fs::write(
            dir.path().join("index.html"),
            "<!doctype html><title>podpot</title>",
        )
        .expect("el index del panel de prueba se tiene que poder escribir");

        dir
    }

    /// Escenario «Salud disponible»: sin autenticación, `200`, estado y
    /// modo, sin versión ni bind.
    #[tokio::test]
    async fn la_ruta_de_salud_esta_viva_y_es_minima() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/health").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["status"], "ok");
        assert_eq!(cuerpo["data"]["auth_mode"], "disabled");
        assert!(cuerpo["data"].get("version").is_none(), "{cuerpo}");
        assert!(cuerpo["data"].get("bind_address").is_none(), "{cuerpo}");
    }

    /// Escenario «Recurso desconocido»: también en los errores, la envoltura.
    #[tokio::test]
    async fn una_ruta_inexistente_da_404_con_la_envoltura() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/no-existe").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(
            cuerpo["error"]["code"].as_str().is_some(),
            "el 404 tiene que traer la envoltura de error: {cuerpo}"
        );
        assert!(
            cuerpo["error"]["message"].as_str().is_some(),
            "el 404 tiene que explicar el motivo: {cuerpo}"
        );
    }

    /// Escenario «Método no permitido»: `405` con la misma envoltura.
    #[tokio::test]
    async fn un_metodo_no_permitido_sobre_una_ruta_existente_da_405() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, "/api/v1/health").await;

        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// Escenario «Panel en la raíz»: con panel configurado, `/` sirve el
    /// `index.html` del build.
    #[tokio::test]
    async fn la_raiz_sirve_el_index_del_panel() {
        let panel = panel_de_prueba();
        let entorno = entorno_con_panel(panel.path()).await;

        let (status, cuerpo) = peticion_texto(&entorno.app(), Method::GET, "/").await;

        assert_eq!(status, StatusCode::OK);
        assert!(
            cuerpo.contains("podpot"),
            "la raíz tiene que servir el index del panel: {cuerpo}"
        );
    }

    /// Escenario «Ruta de la SPA»: una ruta que no es un fichero del build cae al
    /// `index.html`, que es lo que necesita una SPA que resuelve en el cliente.
    #[tokio::test]
    async fn una_ruta_de_la_spa_cae_al_index() {
        let panel = panel_de_prueba();
        let entorno = entorno_con_panel(panel.path()).await;

        let (status, cuerpo) = peticion_texto(&entorno.app(), Method::GET, "/unidades/1").await;

        assert_eq!(status, StatusCode::OK);
        assert!(
            cuerpo.contains("podpot"),
            "una ruta desconocida tiene que caer al index del panel: {cuerpo}"
        );
    }

    /// El panel no se come a la API: con panel configurado, un recurso de la API
    /// que no existe sigue dando el `404` de la casa con su envoltura.
    #[tokio::test]
    async fn el_panel_no_se_come_el_404_de_la_api() {
        let panel = panel_de_prueba();
        let entorno = entorno_con_panel(panel.path()).await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/no-existe").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
    }

    /// Y tampoco su `405`: el método no declarado de una ruta de la API sigue
    /// saliendo con la envoltura, no con el `index.html`.
    #[tokio::test]
    async fn el_panel_no_se_come_el_405_de_la_api() {
        let panel = panel_de_prueba();
        let entorno = entorno_con_panel(panel.path()).await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, "/api/v1/health").await;

        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// Escenario «Sin panel»: sin `PODPOT_STATIC_DIR` la aplicación arranca sólo
    /// como API, y lo que no es de la API es el `404` de la casa.
    #[tokio::test]
    async fn sin_panel_lo_que_no_es_de_la_api_da_404() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
    }

    // --- La partición de la superficie: el *gate* de sesión -------------------

    /// Escenario «Petición sin sesión»: en modo `oidc`, una ruta de negocio sin
    /// cookie contesta `401` con la envoltura, **sin** redirigir y sin HTML.
    #[tokio::test]
    async fn sin_sesion_una_ruta_de_negocio_da_401_envuelto() {
        let entorno = entorno_oidc().await;

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
        assert!(
            header_texto(&respuesta, header::LOCATION).is_none(),
            "el rechazo no puede ser una redirección: es una API"
        );
        assert!(
            header_texto(&respuesta, header::CONTENT_TYPE)
                .is_some_and(|tipo| tipo.starts_with("application/json")),
            "el rechazo tiene que ser JSON, no HTML"
        );

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "unauthorized");
        assert!(
            cuerpo["error"]["message"].as_str().is_some(),
            "el 401 tiene que explicar el motivo: {cuerpo}"
        );
    }

    /// Escenario «Rutas públicas»: la salud, el login, el callback y el logout se atienden
    /// sin exigir sesión.
    #[tokio::test]
    async fn las_rutas_publicas_se_atienden_sin_sesion() {
        let proveedor = ProveedorFalso::servir().await;
        let entorno = entorno_oidc_con_emisor(&proveedor.issuer).await;

        let (salud, _) = peticion(&entorno.app(), Method::GET, "/api/v1/health").await;
        assert_eq!(salud, StatusCode::OK, "la salud es pública");

        let login = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/auth/login").await;
        assert_eq!(
            login.status(),
            StatusCode::FOUND,
            "el login redirige al proveedor sin exigir sesión"
        );

        let (callback, _) = peticion(&entorno.app(), Method::GET, "/api/v1/auth/callback").await;
        assert_eq!(
            callback,
            StatusCode::BAD_REQUEST,
            "el callback sin parámetros se atiende —y se queja del flujo—, no del gate"
        );

        let (logout, _) = peticion(&entorno.app(), Method::POST, "/api/v1/auth/logout").await;
        assert_eq!(
            logout,
            StatusCode::OK,
            "el cierre también es público: sin sesión responde 200, no 401"
        );
    }

    /// Escenario «Con sesión»: con cookie válida, la superficie de negocio se
    /// atiende con normalidad.
    #[tokio::test]
    async fn con_sesion_la_superficie_de_negocio_se_atiende() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/model",
            &cookie_de_sesion(),
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert!(
            cuerpo["data"].is_object(),
            "la instantánea del modelo va dentro de data: {cuerpo}"
        );
    }

    /// El `405` de un método no declarado se **preserva**: la partición no lo
    /// convierte en `401`. Es la decisión de este repositorio —el contrato de la
    /// casa manda `405` con la envoltura— y diverge a propósito de kesto, donde
    /// el `401` sale antes que el enrutado por método.
    #[tokio::test]
    async fn el_405_se_preserva_sin_sesion() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, "/api/v1/model").await;

        assert_eq!(
            status,
            StatusCode::METHOD_NOT_ALLOWED,
            "un método no declarado no puede volverse un 401"
        );
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
    }

    /// Y una ruta inexistente sigue siendo `404`, no `401`: `route_layer` no
    /// envuelve el *fallback* que resuelve las rutas no declaradas.
    #[tokio::test]
    async fn el_404_de_una_ruta_inexistente_no_se_vuelve_401() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/no-existe").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
    }

    /// Escenario «Modo deshabilitado no protege»: sin proveedor no se monta el
    /// *gate* y la superficie sigue accesible sin sesión.
    #[tokio::test]
    async fn en_disabled_la_superficie_sigue_accesible() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::OK);
        assert!(cuerpo["data"].is_object());
    }

    /// Y en `disabled` las rutas de sesión **no se declaran**: contestan el `404`
    /// de la casa, que es la forma de decir que ahí no hay autenticación.
    #[tokio::test]
    async fn en_disabled_las_rutas_de_sesion_no_existen() {
        let entorno = entorno().await;

        for ruta in ["/api/v1/auth/login", "/api/v1/auth/callback"] {
            let (status, cuerpo) = peticion(&entorno.app(), Method::GET, ruta).await;

            assert_eq!(status, StatusCode::NOT_FOUND, "{ruta}");
            assert_eq!(cuerpo["error"]["code"], "not_found");
        }

        let (status, _) = peticion(&entorno.app(), Method::POST, "/api/v1/auth/logout").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    // --- La salud anuncia el modo -------------------------------------------

    /// Escenario «Modo OIDC anunciado»: la salud publica `auth_mode`.
    #[tokio::test]
    async fn la_salud_publica_el_modo_oidc() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/health").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["auth_mode"], "oidc");
    }

    /// Escenario «Modo deshabilitado por defecto»: sin variables, la salud lo
    /// dice.
    #[tokio::test]
    async fn la_salud_publica_el_modo_deshabilitado() {
        let entorno = entorno().await;

        let (_, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/health").await;

        assert_eq!(cuerpo["data"]["auth_mode"], "disabled");
    }

    // --- El canal en vivo, bajo el mismo *gate* ------------------------------

    /// Escenario «Stream sin sesión»: `401` con la envoltura y **sin** abrir el
    /// flujo de eventos.
    #[tokio::test]
    async fn el_stream_sin_sesion_da_401_y_no_abre_el_flujo() {
        let entorno = entorno_oidc().await;

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/model/stream").await;

        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);

        let tipo = header_texto(&respuesta, header::CONTENT_TYPE).unwrap_or_default();
        assert!(
            !tipo.starts_with("text/event-stream"),
            "sin sesión no puede abrirse el flujo: {tipo}"
        );

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "unauthorized");
    }

    /// Escenario «Stream con sesión»: con cookie válida el flujo se abre.
    #[tokio::test]
    async fn el_stream_con_sesion_abre_el_flujo() {
        let entorno = entorno_oidc().await;

        let respuesta = peticion_cruda_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/stream",
            &cookie_de_sesion(),
        )
        .await;

        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::CONTENT_TYPE)
                .is_some_and(|tipo| tipo.starts_with("text/event-stream")),
            "con sesión el flujo debe abrirse"
        );
    }

    /// Escenario «Stream con sesión próxima a caducar»: el flujo se abre igual y
    /// la respuesta reemite la sesión en `Set-Cookie`.
    #[tokio::test]
    async fn el_stream_con_sesion_proxima_a_caducar_se_renueva() {
        let entorno = entorno_oidc().await;

        let respuesta = peticion_cruda_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/stream",
            &cookie_de_sesion_con_caducidad(ahora_en_segundos() + 3600),
        )
        .await;

        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::CONTENT_TYPE)
                .is_some_and(|tipo| tipo.starts_with("text/event-stream")),
            "con sesión el flujo debe abrirse"
        );
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_some(),
            "una sesión próxima a caducar tiene que renovarse también en el stream"
        );
    }

    /// Y en `disabled` el flujo sigue abierto sin sesión: no hay capa que lo
    /// cierre.
    #[tokio::test]
    async fn en_disabled_el_stream_sigue_abierto_sin_sesion() {
        let entorno = entorno().await;

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/model/stream").await;

        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::CONTENT_TYPE)
                .is_some_and(|tipo| tipo.starts_with("text/event-stream"))
        );
    }

    // --- La renovación deslizante de la sesión --------------------------------

    /// Una sesión con poco tiempo por delante se reemite en la misma respuesta:
    /// `200`, con `Set-Cookie` de la misma identidad y una vida nueva.
    #[tokio::test]
    async fn la_sesion_proxima_a_caducar_se_renueva() {
        let entorno = entorno_oidc().await;
        let exp_original = ahora_en_segundos() + 3600;
        let cookie = cookie_de_sesion_con_caducidad(exp_original);

        let respuesta =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, "/api/v1/model", &cookie).await;

        assert_eq!(
            respuesta.status(),
            StatusCode::OK,
            "una sesión todavía vigente tiene que dejar pasar la petición"
        );

        let set_cookie = header_texto(&respuesta, header::SET_COOKIE)
            .expect("una sesión próxima a caducar tiene que renovarse con Set-Cookie");

        let token = valor_de_cookie(&set_cookie, crate::auth::session::SESSION_COOKIE_NAME)
            .expect("la Set-Cookie de la renovación tiene que traer el token");

        let claims = crate::auth::session::verify(
            &crate::secret::SecretString::new(SECRETO.to_owned()),
            &token,
        )
        .expect("el token renovado tiene que verificar con el secreto de la sesión");

        assert_eq!(claims.sub, SUB, "la renovación conserva la identidad");
        assert_eq!(claims.email, EMAIL, "la renovación conserva la identidad");
        assert!(
            claims.exp > exp_original,
            "la renovación tiene que alargar la vida: {} no es mayor que {exp_original}",
            claims.exp
        );

        for atributo in ["Max-Age=604800", "Path=/", "HttpOnly", "SameSite=Strict"] {
            assert!(
                set_cookie.contains(atributo),
                "la Set-Cookie renovada no trae {atributo}: {set_cookie}"
            );
        }

        let cuerpo = body_json(respuesta).await;
        assert!(
            cuerpo["data"].is_object(),
            "la renovación no puede cambiar el cuerpo: sigue siendo la envoltura con data: {cuerpo}"
        );
    }

    /// Una cookie con firma inválida no se renueva y da `401`: el *gate* la
    /// rechaza antes de que la renovación llegue a mirarla.
    #[tokio::test]
    async fn una_cookie_con_firma_invalida_no_se_renueva_y_da_401() {
        let entorno = entorno_oidc().await;
        let token = crate::auth::session::issue(
            &crate::secret::SecretString::new(
                "otro-secreto-de-pruebas-con-longitud-suficiente".to_owned(),
            ),
            crate::test_support::identidad_de_prueba(),
        )
        .expect("la emisión con otro secreto no puede fallar");
        let cookie = format!("{}={token}", crate::auth::session::SESSION_COOKIE_NAME);

        let respuesta =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, "/api/v1/model", &cookie).await;

        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_none(),
            "una firma inválida no puede renovarse"
        );

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "unauthorized");
    }

    /// La cookie que devuelve la renovación sirve para la petición siguiente: la
    /// sesión no se interrumpe al renovarse.
    #[tokio::test]
    async fn la_sesion_renovada_sirve_para_la_siguiente_peticion() {
        let entorno = entorno_oidc().await;
        let cookie = cookie_de_sesion_con_caducidad(ahora_en_segundos() + 3600);

        let primera =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, "/api/v1/model", &cookie).await;

        assert_eq!(primera.status(), StatusCode::OK);

        let set_cookie = header_texto(&primera, header::SET_COOKIE)
            .expect("la primera petición tiene que renovar la sesión");
        let token = valor_de_cookie(&set_cookie, crate::auth::session::SESSION_COOKIE_NAME)
            .expect("la Set-Cookie de la renovación tiene que traer el token");
        let cookie_renovada = format!("{}={token}", crate::auth::session::SESSION_COOKIE_NAME);

        let (status, _) = peticion_con_cookie(
            &entorno.app(),
            Method::GET,
            "/api/v1/model",
            &cookie_renovada,
        )
        .await;

        assert_eq!(
            status,
            StatusCode::OK,
            "la cookie renovada tiene que valer para la siguiente petición"
        );
    }

    /// Una sesión recién emitida no se renueva: no hay nada que alargar.
    #[tokio::test]
    async fn la_sesion_reciente_no_se_renueva() {
        let entorno = entorno_oidc().await;
        let cookie = cookie_de_sesion_con_caducidad(ahora_en_segundos() + 604_800 - 60);

        let respuesta =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, "/api/v1/model", &cookie).await;

        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_none(),
            "una sesión con toda su vida por delante no se renueva"
        );
    }

    /// Una sesión caducada no se renueva: el *gate* la rechaza con `401` y sin
    /// `Set-Cookie`.
    #[tokio::test]
    async fn la_sesion_caducada_no_se_renueva_y_da_401() {
        let entorno = entorno_oidc().await;
        let cookie = cookie_de_sesion_con_caducidad(ahora_en_segundos() - 1);

        let respuesta =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, "/api/v1/model", &cookie).await;

        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_none(),
            "una sesión caducada no puede renovarse"
        );

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["error"]["code"], "unauthorized");
    }

    /// La ruta de sesión también renueva: contesta la identidad y, si la sesión
    /// está dentro de la ventana, la reemite en `Set-Cookie`.
    #[tokio::test]
    async fn la_ruta_de_sesion_tambien_se_renueva() {
        let entorno = entorno_oidc().await;
        let cookie = cookie_de_sesion_con_caducidad(ahora_en_segundos() + 3600);

        let respuesta =
            peticion_cruda_con_cookie(&entorno.app(), Method::GET, "/api/v1/auth/session", &cookie)
                .await;

        assert_eq!(respuesta.status(), StatusCode::OK);
        assert!(
            header_texto(&respuesta, header::SET_COOKIE).is_some(),
            "la ruta de sesión tiene que renovar una sesión próxima a caducar"
        );

        let cuerpo = body_json(respuesta).await;
        assert_eq!(cuerpo["data"]["sub"], SUB);
        assert_eq!(cuerpo["data"]["email"], EMAIL);
    }
}

//! Las rutas de lectura y borrado de quadlets.
//!
//! `GET /api/v1/quadlets/{name}` lee la definición de una quadlet
//! existente por su nombre de fichero para la ficha de inspección, y
//! `DELETE` sobre la misma ruta borra el fichero. Crear y editar ya
//! no viven aquí: son texto entero por la API de contenido del
//! editor, y la vía tipada de escritura murió con el formulario.
//! Ninguna ruta renombra.
//!
//! El borrado es acción delicada: la Quadlet propia está protegida y
//! exige autenticación reciente, antes de tocar el fichero. El
//! borrado por capas llega en el PR 5 de la fase 2.

use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use serde::Serialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::error::AppError;
use crate::quadlet::{Quadlet, QuadletDraft, QuadletKind, service};
use crate::state::AppState;
use crate::systemd::UnitName;

/// Lo que devuelve un borrado correcto.
///
/// Lleva el nombre de fichero, el de unidad y el tipo, y **no** la ruta
/// escrita: dónde vive la quadlet es un detalle del sistema de ficheros
/// del usuario y la API no lo publica.
#[derive(Debug, Serialize)]
pub struct QuadletOutcome {
    /// El nombre del fichero borrado (`web.container`).
    file_name: String,
    /// El nombre de la unidad que systemd genera (`web.service`).
    unit_name: UnitName,
    /// El tipo de quadlet borrada.
    kind: QuadletKind,
}

impl From<Quadlet> for QuadletOutcome {
    fn from(quadlet: Quadlet) -> Self {
        Self {
            file_name: quadlet.file_name,
            unit_name: quadlet.unit_name,
            kind: quadlet.kind,
        }
    }
}

/// Las guardas de borrar una Quadlet.
///
/// Primero la identidad propia —absoluta: ni reautenticando se borra
/// la Quadlet de podpot; editarla validada sí se permite por el
/// editor— y después la autenticación reciente, que es lo que
/// convierte el rechazo en un step-up y no en un callejón.
fn guarda_de_borrado(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    nombre: &str,
    verbo: &str,
) -> Result<(), AppError> {
    if state.config.es_quadlet_propia(nombre) {
        return Err(AppError::ProtectedUnit(format!(
            "esta es la Quadlet de podpot y no se puede {verbo} desde el panel"
        )));
    }

    exigir_autenticacion_reciente(identidad.map(|Extension(i)| i))
}

/// `GET /api/v1/quadlets/{name}` — lee una quadlet existente.
///
/// El nombre de la ruta es el **nombre de fichero** (`web.container`),
/// igual que en el borrado. La respuesta es el objeto plano de campos
/// —`name`, `kind` y los suyos— para la ficha de inspección. Los
/// opcionales ausentes no viajan y el contenido del fichero nunca se
/// publica por esta ruta: el texto entero vive en la API del editor.
pub async fn leer(
    State(state): State<AppState>,
    Path(nombre): Path<String>,
) -> Result<(StatusCode, ApiResponse<QuadletDraft>), AppError> {
    let draft = service::leer(&state.config.quadlet_dir, &nombre).await?;

    Ok((StatusCode::OK, ApiResponse::new(draft)))
}

/// `DELETE /api/v1/quadlets/{name}` — borra una quadlet existente.
///
/// Acción delicada: exige autenticación reciente (`reauth_required` si
/// no) y la Quadlet propia está protegida (`protected_unit`).
///
/// El nombre de la ruta es el nombre de fichero y también la
/// identidad: no hay cuerpo, porque el recurso ya está en la ruta. Un
/// `200` con la misma envoltura confirma el nombre de fichero borrado.
pub async fn borrar(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
) -> Result<(StatusCode, ApiResponse<QuadletOutcome>), AppError> {
    // Propia protegida y borrado delicado con autenticación
    // reciente, antes de tocar el fichero.
    let guarda = guarda_de_borrado(&state, identidad.as_ref(), &nombre, "borrar");
    if let Err(error) = guarda {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "delete",
            &nombre,
            "error",
        );
        return Err(error);
    }

    let resultado =
        service::borrar(&state.config.quadlet_dir, state.systemd.as_ref(), &nombre).await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "delete",
        &nombre,
        if resultado.is_ok() { "ok" } else { "error" },
    );
    let quadlet = resultado?;
    avisar_modelo(&state);

    Ok((StatusCode::OK, ApiResponse::new(quadlet.into())))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};
    use serde_json::json;

    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{
        EMISOR_CAIDO, cookie_de_sesion_con_auth_time_hace, entorno, entorno_oidc_con_extra,
        peticion, peticion_con_cookie, peticion_texto,
    };

    /// La vía tipada de escritura murió: `POST /api/v1/quadlets` ya
    /// no existe y contesta el `404` de la casa con su envoltura.
    #[tokio::test]
    async fn la_ruta_tipada_de_creacion_ya_no_existe() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, "/api/v1/quadlets").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
    }

    /// Prepara el directorio dejando un fichero `web.container` con contenido
    /// reconocible.
    fn con_fichero(dir: &std::path::Path) {
        std::fs::write(dir.join("web.container"), "[Container]\nImage=vieja\n")
            .expect("el fichero de prueba se escribe");
    }

    /// Escenario «Borrado correcto»: `200` con `{data}` confirmando el nombre de
    /// fichero borrado, y el fichero desaparece.
    #[tokio::test]
    async fn borrar_una_quadlet_existente_da_200() {
        let entorno = entorno().await;
        con_fichero(entorno.quadlet_dir());

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::DELETE,
            "/api/v1/quadlets/web.container",
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["file_name"], "web.container");
        assert_eq!(cuerpo["data"]["unit_name"], "web.service");
        assert!(
            !entorno.quadlet_dir().join("web.container").exists(),
            "el fichero tenía que desaparecer"
        );
    }

    /// Escenario «Lectura correcta»: `200` con `{data}` —el tipo y los campos—,
    /// con la misma forma plana que el cuerpo de la creación para poder precargar
    /// la ficha de inspección. El contenido del fichero **no** viaja por aquí.
    #[tokio::test]
    async fn leer_una_quadlet_existente_da_200() {
        let entorno = entorno().await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nContainerName=web\n",
        )
        .expect("el fichero de prueba se escribe");

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/quadlets/web.container",
        )
        .await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(cuerpo["data"]["name"], "web");
        assert_eq!(cuerpo["data"]["kind"], "container");
        assert_eq!(cuerpo["data"]["image"], "nginx");
        assert_eq!(cuerpo["data"]["container_name"], "web");
        assert!(
            cuerpo["data"].get("content").is_none(),
            "la lectura no puede volcar el fichero: {cuerpo}"
        );
        assert!(
            cuerpo.get("error").is_none(),
            "una lectura correcta no puede traer error: {cuerpo}"
        );
    }

    /// Y un campo opcional ausente **no** viaja: la respuesta es un objeto plano
    /// sin `null` inventados.
    #[tokio::test]
    async fn leer_una_quadlet_sin_opcionales_no_los_inventa() {
        let entorno = entorno().await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\n",
        )
        .expect("el fichero de prueba se escribe");

        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/quadlets/web.container",
        )
        .await;

        assert!(
            cuerpo["data"].get("container_name").is_none(),
            "un opcional ausente no puede viajar como `null`: {cuerpo}"
        );
        assert_eq!(cuerpo["data"]["publish_ports"], json!([]));
    }

    /// Escenario «Recurso desconocido»: leer una quadlet que no existe es `404`
    /// con la envoltura y sin datos.
    #[tokio::test]
    async fn leer_algo_que_no_existe_da_404() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/quadlets/nada.container",
        )
        .await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
        assert!(cuerpo.get("data").is_none());
    }

    /// Y un nombre que no es de una quadlet da `400` con el código que toca.
    #[tokio::test]
    async fn leer_un_nombre_invalido_da_400() {
        let entorno = entorno().await;

        let (status, cuerpo) =
            peticion(&entorno.app(), Method::GET, "/api/v1/quadlets/web.desktop").await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(cuerpo["error"]["code"], "invalid_kind");
    }

    /// Escenario «Nombre codificado»: el nombre se decodifica **antes** de
    /// validarse, así que un intento de salir del directorio —`%2e%2e%2fetc` es
    /// `../etc`— llega al mismo validador de siempre y no pasa: la identidad de
    /// una quadlet exige un stem que empiece por letra o número y sin barras. La
    /// respuesta es `400` y el directorio de quadlets **no** se toca.
    #[tokio::test]
    async fn un_nombre_codificado_que_intenta_escapar_da_400_sin_tocar_el_disco() {
        let entorno = entorno().await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=secreta\n",
        )
        .expect("el fichero de prueba se escribe");

        let casos = [
            "/api/v1/quadlets/%2e%2e%2fetc",           // ../etc
            "/api/v1/quadlets/%2fetc%2fpasswd",        // /etc/passwd
            "/api/v1/quadlets/..%2f..%2fetc%2fpasswd", // ../../etc/passwd
            "/api/v1/quadlets/%2e%2e%2fweb.container", // ../web.container
            "/api/v1/quadlets/web%2f..%2f..%2fetc",    // web/../../etc
        ];

        for uri in casos {
            let (status, cuerpo) = peticion(&entorno.app(), Method::GET, uri).await;

            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "{uri} no dio un 400: {cuerpo}"
            );
            assert!(
                matches!(
                    cuerpo["error"]["code"].as_str(),
                    Some("invalid_name" | "invalid_kind")
                ),
                "{uri} dio un código inesperado: {cuerpo}"
            );
            assert!(
                cuerpo.get("data").is_none(),
                "{uri} devolvió datos de un fichero de fuera: {cuerpo}"
            );
            assert!(
                !cuerpo.to_string().contains("secreta"),
                "{uri} filtró el contenido de una quadlet: {cuerpo}"
            );
        }

        assert_eq!(
            std::fs::read_dir(entorno.quadlet_dir())
                .expect("el directorio se puede leer")
                .count(),
            1,
            "un nombre codificado no puede crear ni borrar nada"
        );
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container"))
                .expect("el fichero sigue ahí"),
            "[Container]\nImage=secreta\n",
            "el fichero de dentro se tocó"
        );
    }

    /// Y el nombre codificado que **sí** es admisible se decodifica y se trata
    /// como el de siempre: `nada%2econtainer` es `nada.container`, así que si no
    /// existe la respuesta es el `404` normal —la codificación no es una puerta
    /// lateral ni un `400` por el camino—.
    #[tokio::test]
    async fn un_nombre_codificado_admisible_da_404_si_no_existe() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/quadlets/nada%2econtainer",
        )
        .await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
        assert!(cuerpo.get("data").is_none());
    }

    /// Escenario «Fallbacks preservados en las rutas de lectura y borrado»: un
    /// método que no esté declarado sobre `/api/v1/quadlets/{name}` da `405` con
    /// la envoltura —incluido el fallback del panel—. `GET` y `DELETE`
    /// están declarados; el `PATCH` tipado murió con el formulario.
    #[tokio::test]
    async fn un_metodo_no_permitido_sobre_quadlets_name_da_405() {
        let entorno = entorno().await;

        for metodo in [Method::POST, Method::PUT, Method::PATCH] {
            let (status, cuerpo) = peticion(
                &entorno.app(),
                metodo.clone(),
                "/api/v1/quadlets/web.container",
            )
            .await;

            assert_eq!(
                status,
                StatusCode::METHOD_NOT_ALLOWED,
                "{metodo} sobre la ruta de una quadlet tendría que dar 405"
            );
            assert_eq!(cuerpo["error"]["code"], "method_not_allowed");

            // Y el fallback del panel no se come la ruta nueva.
            let (status, _) =
                peticion_texto(&entorno.app(), metodo, "/api/v1/quadlets/web.container").await;
            assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        }
    }

    /// Y una ruta de la API que no existe sigue dando el `404` de la casa, con su
    /// envoltura, incluso colgando de la ruta de las quadlets.
    #[tokio::test]
    async fn una_ruta_inexistente_bajo_quadlets_da_404() {
        let entorno = entorno().await;

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/quadlets/web.container/extra",
        )
        .await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(cuerpo["error"]["code"], "not_found");
    }

    /// Escenario «Acción delicada con autenticación vieja»: borrar
    /// con `auth_time` de 16 minutos da `reauth_required` sin tocar
    /// el fichero; con 14 minutos ejecuta.
    #[tokio::test]
    async fn borrar_exige_autenticacion_reciente() {
        let entorno =
            entorno_oidc_con_extra(Arc::new(FakeSystemd::demo()), EMISOR_CAIDO, &[]).await;
        con_fichero(entorno.quadlet_dir());
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let reciente = cookie_de_sesion_con_auth_time_hace(14 * 60);

        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::DELETE,
            "/api/v1/quadlets/web.container",
            &vieja,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "reauth_required");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("web.container"))
                .expect("el fichero sigue"),
            "[Container]\nImage=vieja\n",
            "sin step-up no se toca el fichero"
        );

        let (status, _) = peticion_con_cookie(
            &entorno.app(),
            Method::DELETE,
            "/api/v1/quadlets/web.container",
            &reciente,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "con 14 minutos el borrado ejecuta");
        assert!(!entorno.quadlet_dir().join("web.container").exists());
    }

    /// Escenario «Quadlet propia protegida»: ni con autenticación
    /// reciente se borra la Quadlet declarada de podpot. Editarla
    /// validada sí se permite, por la API del editor.
    #[tokio::test]
    async fn la_quadlet_propia_no_se_borra() {
        let entorno = entorno_oidc_con_extra(
            Arc::new(FakeSystemd::demo()),
            EMISOR_CAIDO,
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("podpot.container"),
            "[Container]\nImage=podpot\n",
        )
        .expect("la quadlet propia se escribe");
        let reciente = cookie_de_sesion_con_auth_time_hace(60);

        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::DELETE,
            "/api/v1/quadlets/podpot.container",
            &reciente,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(cuerpo["error"]["code"], "protected_unit");
        assert_eq!(
            std::fs::read_to_string(entorno.quadlet_dir().join("podpot.container"))
                .expect("la quadlet propia sigue"),
            "[Container]\nImage=podpot\n"
        );
    }
}

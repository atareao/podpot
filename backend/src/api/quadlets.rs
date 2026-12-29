//! La ruta de lectura de quadlets.
//!
//! `GET /api/v1/quadlets/{name}` lee la definición de una quadlet
//! existente por su nombre de fichero para la ficha de inspección.
//! Crear y editar son texto entero por la API de contenido del
//! editor, y borrar es el borrado por capas de
//! [`crate::api::borrado`]: el `DELETE` genérico que solo se llevaba
//! el fichero murió en el PR 5 de la fase 2. Ninguna ruta renombra.

use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::api::response::ApiResponse;
use crate::error::AppError;
use crate::quadlet::{DefinicionLeida, service};
use crate::state::AppState;

/// `GET /api/v1/quadlets/{name}` — lee una quadlet existente.
///
/// El nombre de la ruta es el **nombre de fichero** (`web.container`).
/// La respuesta es el objeto plano de campos
/// —`name`, `kind` y los suyos— para la ficha de inspección. Los
/// opcionales ausentes no viajan y el contenido del fichero nunca se
/// publica por esta ruta: el texto entero vive en la API del editor.
pub async fn leer(
    State(state): State<AppState>,
    Path(nombre): Path<String>,
) -> Result<(StatusCode, ApiResponse<DefinicionLeida>), AppError> {
    let draft = service::leer(&state.config.quadlet_dir, &nombre).await?;

    Ok((StatusCode::OK, ApiResponse::new(draft)))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::json;

    use crate::test_support::{entorno, peticion, peticion_texto};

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

    /// El `DELETE` genérico murió con el borrado por capas: sobre la
    /// ruta de lectura contesta el `405` de la casa y no toca nada.
    #[tokio::test]
    async fn el_delete_generico_ya_no_existe() {
        let entorno = entorno().await;
        con_fichero(entorno.quadlet_dir());

        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::DELETE,
            "/api/v1/quadlets/web.container",
        )
        .await;

        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(cuerpo["error"]["code"], "method_not_allowed");
        assert!(
            entorno.quadlet_dir().join("web.container").exists(),
            "el fichero sigue ahí"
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
            "un nombre codificado no puede crear nada"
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

    /// Escenario «Fallbacks preservados en la ruta de lectura»: un
    /// método que no esté declarado sobre `/api/v1/quadlets/{name}` da `405` con
    /// la envoltura —incluido el fallback del panel—. Solo `GET` está
    /// declarado; el `DELETE` genérico murió con el borrado por capas.
    #[tokio::test]
    async fn un_metodo_no_permitido_sobre_quadlets_name_da_405() {
        let entorno = entorno().await;

        for metodo in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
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
}

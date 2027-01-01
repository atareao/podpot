//! La lectura de despliegue: generador, identidad y SELinux.
//!
//! Alimenta la zona de despliegue de la pantalla principal.
//! Resuelve la identidad contra una foto fresca —la misma
//! construcción del modelo, que además la recuerda para las
//! guardas que no construyen foto— y contrasta la versión
//! del generador montado con la del servidor Podman: si
//! difieren en mayor o menor, el aviso lo dice en llano.

use axum::extract::State;
use serde::Serialize;

use super::response::ApiResponse;
use crate::despliegue::{EstadoSelinux, IdentidadResuelta, aviso_diferencia_versiones, selinux};
use crate::editor::generador::EstadoGenerador;
use crate::error::AppError;
use crate::state::AppState;

/// El despliegue tal como lo enseña la zona del panel.
#[derive(Debug, Serialize)]
pub struct Despliegue {
    /// El generador que juzga al guardar, con su versión.
    pub generator: EstadoGenerador,
    /// La versión del servidor Podman, si se pudo leer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub podman_version: Option<String>,
    /// El aviso si generador y servidor difieren en mayor
    /// o menor; sin alguna versión no se inventa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_warning: Option<String>,
    /// La identidad propia resuelta contra la foto fresca.
    pub self_identity: IdentidadResuelta,
    /// El modo SELinux leído y su diagnóstico.
    pub selinux: EstadoSelinux,
}

/// `GET /api/v1/deployment` — de negocio, tras el gate.
pub async fn obtener(State(state): State<AppState>) -> Result<ApiResponse<Despliegue>, AppError> {
    let foto = super::modelo::construir(&state).await;
    let generator = state.generador.estado();
    let podman_version = state.inventario.version().await;
    let version_warning =
        aviso_diferencia_versiones(generator.version.as_deref(), podman_version.as_deref());

    Ok(ApiResponse::new(Despliegue {
        generator,
        podman_version,
        version_warning,
        self_identity: foto.self_identity,
        selinux: selinux(),
    }))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};

    use crate::editor::generador::fake::FakeGenerador;
    use crate::podman::fake::FakeInventario;
    use crate::podman::{ContenedorReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};
    use crate::test_support::{entorno_con_despliegue, peticion};

    fn cargada(unidad: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(unidad).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(archivo),
        }
    }

    fn inventario_propio() -> Inventario {
        Inventario {
            contenedores: vec![ContenedorReal {
                id: "abc123abc123def456".to_owned(),
                nombre: "systemd-podpot".to_owned(),
                estado: "running".to_owned(),
                etiquetas: BTreeMap::from([(
                    "PODMAN_SYSTEMD_UNIT".to_owned(),
                    "podpot.service".to_owned(),
                )]),
                ..ContenedorReal::default()
            }],
            ..Inventario::default()
        }
    }

    /// Sin declaración, la detección protege la propia y la
    /// lectura de despliegue dice quién manda y avisa si el
    /// generador difiere del servidor en menor.
    #[tokio::test]
    async fn detectada_protege_y_versiones_distintas_avisan() {
        let entorno = entorno_con_despliegue(
            Arc::new(FakeSystemd::con([cargada(
                "podpot.service",
                "podpot.container",
            )])),
            Arc::new(FakeInventario::con(inventario_propio()).con_version("5.4.2")),
            Arc::new(FakeGenerador::con_version("5.5.0")),
            &[("PODPOT_TEST_OWN_CONTAINER_ID", "abc123abc123def456")],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("podpot.container"),
            "[Container]\nImage=podpot\n",
        )
        .expect("fixture");
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\n",
        )
        .expect("fixture");

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/deployment").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["self_identity"]["status"], "detected");
        assert_eq!(cuerpo["data"]["self_identity"]["source"], "detected");
        assert_eq!(cuerpo["data"]["generator"]["version"], "5.5.0");
        assert_eq!(cuerpo["data"]["podman_version"], "5.4.2");
        assert!(
            cuerpo["data"]["version_warning"]
                .as_str()
                .is_some_and(|aviso| aviso.contains("difieren")),
            "{cuerpo}"
        );
        assert!(cuerpo["data"]["selinux"]["status"].is_string(), "{cuerpo}");

        // La propia detectada no se para desde el panel y la
        // ajena no queda bloqueada por error.
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot.container/stop",
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert_eq!(cuerpo["data"]["results"][0]["code"], "protected_unit");

        let (_, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;
        let servicios = cuerpo["data"]["services"].as_array().expect("servicios");
        let web = servicios
            .iter()
            .find(|servicio| servicio["id"] == "web.container")
            .expect("web");
        assert_eq!(web["protected"], false, "{cuerpo}");
    }

    /// Declarada y detectada en contradicción: conflicto
    /// enseñado y unión protegida.
    #[tokio::test]
    async fn contradiccion_protege_la_union() {
        let entorno = entorno_con_despliegue(
            Arc::new(FakeSystemd::con([
                cargada("podpot.service", "podpot.container"),
                cargada("viejo.service", "viejo.container"),
            ])),
            Arc::new(FakeInventario::con(inventario_propio())),
            Arc::new(FakeGenerador::valida()),
            &[
                ("PODPOT_TEST_OWN_CONTAINER_ID", "abc123abc123def456"),
                ("PODPOT_SELF_UNIT", "viejo.service"),
                ("PODPOT_SELF_QUADLET", "viejo.container"),
            ],
        )
        .await;
        for nombre in ["podpot.container", "viejo.container"] {
            std::fs::write(
                entorno.quadlet_dir().join(nombre),
                "[Container]\nImage=nginx\n",
            )
            .expect("fixture");
        }

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/deployment").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["self_identity"]["status"], "conflict");
        assert_eq!(
            cuerpo["data"]["self_identity"]["protected"]
                .as_array()
                .expect("protegidas")
                .len(),
            2,
            "{cuerpo}"
        );

        for archivo in ["podpot.container", "viejo.container"] {
            let (_, cuerpo) = peticion(
                &entorno.app(),
                Method::POST,
                &format!("/api/v1/model/entities/{archivo}/stop"),
            )
            .await;
            assert_eq!(cuerpo["data"]["outcome"], "blocked", "{archivo}: {cuerpo}");
            assert_eq!(cuerpo["data"]["results"][0]["code"], "protected_unit");
        }
    }
}

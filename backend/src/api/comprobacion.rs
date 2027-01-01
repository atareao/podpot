//! Las rutas de comprobación sin descargar.
//!
//! Comprobar es trabajo en segundo plano con clave de
//! exclusión global: una casa con muchos registros tarda
//! lo suyo y el panel sigue el resultado por el canal de
//! trabajos y la lista anotada. Sin reautenticación: no
//! descarga, no ejecuta unidades y no reinicia nada. La
//! en seco del temporizador es el mismo trabajo acotado
//! a políticas efectivas, sin duplicar el motor.

use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::SessionIdentity;
use crate::comprobacion::{VistaComprobacion, ahora_ms, anotar, comprobar, vista_anotada};
use crate::error::AppError;
use crate::modelo;
use crate::state::AppState;
use crate::trabajos::{ElementoTrabajo, NuevoTrabajo, Trabajo};

/// `GET /api/v1/auto-update/check`
pub async fn obtener_comprobacion(
    State(state): State<AppState>,
) -> Result<ApiResponse<VistaComprobacion>, AppError> {
    Ok(ApiResponse::new(vista_anotada(
        &state.estado_actualizaciones,
    )))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CuerpoVacio {}

fn cuerpo_vacio(cuerpo: &Bytes) -> Result<(), AppError> {
    if cuerpo.is_empty() {
        return Ok(());
    }
    serde_json::from_slice::<CuerpoVacio>(cuerpo).map_err(|_| {
        AppError::BadRequest(
            "el cuerpo no admite campos: comprobar no acepta destinos del cliente".to_owned(),
        )
    })?;
    Ok(())
}

/// `POST /api/v1/auto-update/check`
pub async fn comprobar_manual(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<(StatusCode, ApiResponse<Trabajo>), AppError> {
    cuerpo_vacio(&cuerpo)?;
    let identidad = identidad.map(|Extension(identidad)| identidad);
    Ok((
        StatusCode::ACCEPTED,
        ApiResponse::new(lanzar(&state, identidad, false).await),
    ))
}

/// `POST /api/v1/auto-update/timer/dry-run`
pub async fn comprobacion_en_seco(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<(StatusCode, ApiResponse<Trabajo>), AppError> {
    cuerpo_vacio(&cuerpo)?;
    let identidad = identidad.map(|Extension(identidad)| identidad);
    Ok((
        StatusCode::ACCEPTED,
        ApiResponse::new(lanzar(&state, identidad, true).await),
    ))
}

/// Nace el trabajo con los elementos de la foto y al
/// ejecutar re-resuelve: lo que cambió en cola se
/// comprueba como está, no como estaba.
async fn lanzar(state: &AppState, identidad: Option<SessionIdentity>, en_seco: bool) -> Trabajo {
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let elementos: Vec<ElementoTrabajo> = foto
        .services
        .iter()
        .filter(|servicio| {
            !en_seco
                || matches!(
                    servicio.auto_update_policy.effective.as_deref(),
                    Some("registry") | Some("local")
                )
        })
        .map(|servicio| {
            ElementoTrabajo::pendiente(servicio.id.clone(), servicio.systemd.expected_unit.clone())
        })
        .collect();
    let tarjetas: Vec<String> = foto
        .cards
        .iter()
        .map(|tarjeta| tarjeta.id.clone())
        .collect();
    let actor = identidad
        .as_ref()
        .map(|identidad| identidad.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let nuevo = NuevoTrabajo {
        kind: "update-check".to_owned(),
        actor,
        target_type: "auto-update".to_owned(),
        target_id: if en_seco {
            "timer-dry-run".to_owned()
        } else {
            "check".to_owned()
        },
        card_ids: tarjetas,
        claves: vec!["update-check".to_owned()],
        elementos,
    };
    let estado_app = state.clone();
    state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            let foto = modelo::construir(
                &estado_app.config,
                estado_app.systemd.as_ref(),
                estado_app.inventario.as_ref(),
            )
            .await;
            let inventario = estado_app.inventario.inventario().await.ok();
            let resultados = comprobar(
                &foto,
                inventario.as_ref(),
                estado_app.comprobador.as_ref(),
                estado_app.config.home_dir.as_deref(),
                estado_app.config.runtime_dir.as_deref(),
                en_seco,
                ahora_ms(),
            )
            .await;
            for resultado in &resultados {
                let mut elemento = ElementoTrabajo::pendiente(
                    resultado.service_id.clone(),
                    resultado.unit.clone(),
                );
                elemento.status = if resultado.status == "not_checkable" {
                    "error".to_owned()
                } else {
                    "ok".to_owned()
                };
                elemento.code = resultado.code.clone();
                elemento.message = Some(format!(
                    "{}: {}",
                    match resultado.status.as_str() {
                        "available" => "actualización disponible",
                        "up_to_date" => "al día",
                        _ => "no comprobable",
                    },
                    resultado.message
                ));
                control.elemento_terminado(elemento);
            }
            let ultima = anotar(
                &estado_app.estado_actualizaciones,
                if en_seco { "dry_run" } else { "manual" },
                &resultados,
                ahora_ms(),
            );
            control.linea(
                None,
                &format!(
                    "comprobación {}: {} disponibles, {} al día, {} no comprobables{}; no se descargó nada",
                    if en_seco { "en seco" } else { "manual" },
                    ultima.available,
                    ultima.up_to_date,
                    ultima.not_checkable,
                    if ultima.annotated {
                        ""
                    } else {
                        " (sin anotar en el estado)"
                    }
                ),
            );
            // Una línea de resumen en el registro, nunca
            // una por servicio ni credencial alguna.
            registrar_accion(
                identidad.as_ref(),
                if en_seco {
                    "update-check-dry-run"
                } else {
                    "update-check"
                },
                &format!(
                    "{} disponibles, {} al día, {} no comprobables",
                    ultima.available, ultima.up_to_date, ultima.not_checkable
                ),
                if ultima.annotated { "ok" } else { "failed" },
            );
            avisar_modelo(&estado_app);
        })
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::comprobacion::fake::FakeComprobador;
    use crate::podman::fake::FakeInventario;
    use crate::podman::{ContenedorReal, ImagenReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{Entorno, entorno_con_comprobacion, peticion_json};

    const NUEVO: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const VIEJO: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const REDIS: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    const REDIS_NUEVO: &str =
        "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
    const FIJADO: &str = "sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

    fn imagen(id: &str, etiqueta: &str, digests: Vec<String>) -> ImagenReal {
        ImagenReal {
            id: id.to_owned(),
            etiquetas_repo: vec![etiqueta.to_owned()],
            digests,
            padre_id: None,
            creado_en_ms: None,
            tamano_bytes: None,
            tamano_virtual_bytes: None,
            tamano_compartido_bytes: None,
            etiquetas: BTreeMap::new(),
            contenedores: None,
            dangling: None,
            solo_lectura: false,
        }
    }

    fn contenedor(id: &str, nombre: &str, imagen_id: &str, unidad: &str) -> ContenedorReal {
        let mut etiquetas = BTreeMap::new();
        etiquetas.insert("PODMAN_SYSTEMD_UNIT".to_owned(), unidad.to_owned());
        ContenedorReal {
            id: id.to_owned(),
            nombre: nombre.to_owned(),
            estado: "running".to_owned(),
            imagen: None,
            imagen_id: Some(imagen_id.to_owned()),
            etiquetas,
            creado_en_ms: None,
            volumenes_usados: Vec::new(),
            redes_usadas: Vec::new(),
            uso_conocido: true,
            es_infra: false,
        }
    }

    async fn casa() -> (Entorno, Arc<FakeComprobador>) {
        let comprobador = Arc::new(
            FakeComprobador::new()
                .con_digest("docker.io/library/nginx:latest", NUEVO)
                .con_digest("docker.io/library/redis:latest", REDIS_NUEVO),
        );
        let mut web = contenedor("c-web", "systemd-web", "img-web", "web.service");
        web.etiquetas
            .insert("io.containers.autoupdate".to_owned(), "registry".to_owned());
        let inventario = Inventario {
            contenedores: vec![
                web,
                contenedor("c-otra", "systemd-otra", "img-web", "otra.service"),
                contenedor("c-local", "systemd-local", "img-local-1", "local.service"),
                contenedor(
                    "c-build",
                    "systemd-construida",
                    "img-build-1",
                    "construida.service",
                ),
                contenedor("c-foto", "systemd-foto", "img-redis-1", "foto.service"),
            ],
            volumenes: Vec::new(),
            redes: Vec::new(),
            imagenes: vec![
                imagen(
                    "img-web",
                    "docker.io/library/nginx:latest",
                    vec![format!("docker.io/library/nginx@{VIEJO}")],
                ),
                imagen("img-local-1", "localhost/app:vieja", Vec::new()),
                imagen("img-local-2", "localhost/app:latest", Vec::new()),
                imagen("img-build-1", "localhost/app:vieja", Vec::new()),
                imagen("img-build-2", "localhost/app:build", Vec::new()),
                imagen(
                    "img-redis-1",
                    "docker.io/library/redis:vieja",
                    vec![format!("docker.io/library/redis@{VIEJO}")],
                ),
                imagen(
                    "img-redis-2",
                    "docker.io/library/redis:latest",
                    vec![format!("docker.io/library/redis@{REDIS}")],
                ),
            ],
        };
        let entorno = entorno_con_comprobacion(
            Arc::new(FakeSystemd::new()),
            Arc::new(FakeInventario::con(inventario)),
            comprobador.clone(),
        )
        .await;
        let dir = entorno.quadlet_dir().to_path_buf();
        for (nombre, texto) in [
            (
                "web.container",
                "[Container]\nImage=docker.io/library/nginx:latest\nAutoUpdate=registry\nLabel=podpot.stack=web\n",
            ),
            (
                "otra.container",
                "[Container]\nImage=docker.io/library/nginx:latest\nLabel=podpot.stack=web\n",
            ),
            (
                "local.container",
                "[Container]\nImage=localhost/app:latest\nLabel=podpot.stack=local\n",
            ),
            ("app.build", "[Build]\nImageTag=localhost/app:build\n"),
            (
                "construida.container",
                "[Container]\nImage=app.build\nLabel=podpot.stack=build\n",
            ),
            (
                "foto.image",
                "[Image]\nImage=docker.io/library/redis:latest\n",
            ),
            (
                "foto.container",
                "[Container]\nImage=foto.image\nLabel=podpot.stack=foto\n",
            ),
            (
                "corto.container",
                "[Container]\nImage=nginx:latest\nLabel=podpot.stack=corto\n",
            ),
            (
                "privado.container",
                "[Container]\nImage=registro.example.test/app:latest\nAuthFile=/fuera/auth.json\nLabel=podpot.stack=privado\n",
            ),
        ] {
            std::fs::write(dir.join(nombre), texto).expect("fixture");
        }
        std::fs::write(
            dir.join("fijado.container"),
            format!(
                "[Container]\nImage=docker.io/library/busybox@{FIJADO}\nLabel=podpot.stack=fijado\n"
            ),
        )
        .expect("fixture fijado");
        (entorno, comprobador)
    }

    async fn esperar_trabajo(entorno: &Entorno, id: &str) -> Value {
        for _ in 0..200 {
            let (status, cuerpo) = peticion_json(
                &entorno.app(),
                Method::GET,
                &format!("/api/v1/jobs/{id}"),
                json!({}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{cuerpo}");
            let estado = cuerpo["data"]["state"].as_str().unwrap_or_default();
            if estado.starts_with("completed") || estado == "failed" {
                return cuerpo["data"].clone();
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("el trabajo no terminó");
    }

    async fn comprobar_y_esperar(entorno: &Entorno, ruta: &str) -> Value {
        let (status, cuerpo) = peticion_json(&entorno.app(), Method::POST, ruta, json!({})).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert_eq!(cuerpo["data"]["kind"], "update-check");
        let id = cuerpo["data"]["id"].as_str().expect("id").to_owned();
        esperar_trabajo(entorno, &id).await
    }

    fn por_servicio<'a>(lista: &'a Value, servicio: &str) -> &'a Value {
        lista
            .as_array()
            .expect("lista")
            .iter()
            .find(|r| r["service_id"] == servicio)
            .unwrap_or_else(|| panic!("sin {servicio} en {lista}"))
    }

    /// La casa entera: registro, local, build, image,
    /// corto, fijado y AuthFile no alcanzable, sin
    /// descargar y con fuentes deduplicadas.
    #[tokio::test]
    async fn comprobar_lista_cada_via_sin_descargar() {
        let (entorno, comprobador) = casa().await;
        let trabajo = comprobar_y_esperar(&entorno, "/api/v1/auto-update/check").await;
        assert_eq!(trabajo["state"], "completed_with_failures", "{trabajo}");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::GET,
            "/api/v1/auto-update/check",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let datos = &cuerpo["data"];
        assert_eq!(datos["last_check"]["origin"], "manual");
        assert_eq!(datos["last_check"]["annotated"], true);
        let lista = &datos["services"];
        assert_eq!(
            por_servicio(lista, "web.container")["status"],
            "available",
            "{lista}"
        );
        assert_eq!(por_servicio(lista, "web.container")["code"], "new_digest");
        assert_eq!(por_servicio(lista, "otra.container")["status"], "available");
        assert_eq!(
            por_servicio(lista, "local.container")["status"],
            "available"
        );
        assert_eq!(
            por_servicio(lista, "construida.container")["status"],
            "available"
        );
        assert_eq!(por_servicio(lista, "foto.container")["status"], "available");
        assert_eq!(
            por_servicio(lista, "foto.container")["code"],
            "in_registry_not_downloaded"
        );
        assert_eq!(por_servicio(lista, "corto.container")["code"], "short_name");
        assert_eq!(
            por_servicio(lista, "fijado.container")["code"],
            "pinned_digest"
        );
        assert_eq!(
            por_servicio(lista, "privado.container")["code"],
            "auth_file_unreachable"
        );
        assert!(
            por_servicio(lista, "privado.container")["remedy"]
                .as_str()
                .expect("salida")
                .contains("Volume="),
            "{lista}"
        );
        // nginx se pidió una vez para dos servicios.
        let pedidos = comprobador.pedidos();
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.contains("library/nginx"))
                .count(),
            1,
            "{pedidos:?}"
        );

        // La marca vive en tarjeta y servicio.
        let (status, cuerpo) =
            peticion_json(&entorno.app(), Method::GET, "/api/v1/model", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let servicios = &cuerpo["data"]["services"];
        let web = servicios
            .as_array()
            .expect("servicios")
            .iter()
            .find(|s| s["id"] == "web.container")
            .expect("web");
        assert_eq!(web["update_available"], true);
        let tarjetas = &cuerpo["data"]["cards"];
        let tarjeta_web = tarjetas
            .as_array()
            .expect("tarjetas")
            .iter()
            .find(|t| t["id"] == "label:web")
            .expect("tarjeta web");
        assert_eq!(
            tarjeta_web["update_available_services"]
                .as_array()
                .expect("disponibles")
                .len(),
            2
        );

        // Cambiar la imagen declarada caduca la marca.
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=docker.io/library/nginx:1.27\nAutoUpdate=registry\nLabel=podpot.stack=web\n",
        )
        .expect("editar fixture");
        let (_status, cuerpo) =
            peticion_json(&entorno.app(), Method::GET, "/api/v1/model", json!({})).await;
        let web = cuerpo["data"]["services"]
            .as_array()
            .expect("servicios")
            .iter()
            .find(|s| s["id"] == "web.container")
            .expect("web");
        assert_eq!(web["update_available"], false);
    }

    /// La en seco solo mira políticas efectivas.
    #[tokio::test]
    async fn en_seco_solo_politicas_efectivas() {
        let (entorno, comprobador) = casa().await;
        comprobar_y_esperar(&entorno, "/api/v1/auto-update/timer/dry-run").await;
        let (_status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::GET,
            "/api/v1/auto-update/check",
            json!({}),
        )
        .await;
        let datos = &cuerpo["data"];
        assert_eq!(datos["last_check"]["origin"], "dry_run");
        let lista = datos["services"].as_array().expect("lista");
        assert_eq!(lista.len(), 1, "{datos}");
        assert_eq!(lista[0]["service_id"], "web.container");
        assert_eq!(comprobador.pedidos().len(), 1);
    }

    /// Cuerpo con campos: 400 y nada se comprueba.
    #[tokio::test]
    async fn cuerpo_con_campos_no_comprueba() {
        let (entorno, comprobador) = casa().await;
        let (status, _cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/check",
            json!({"unit": "web.service"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(comprobador.pedidos().is_empty());
    }
}

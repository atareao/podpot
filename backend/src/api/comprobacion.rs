//! Las rutas de comprobación sin descargar.
//!
//! Comprobar es trabajo en segundo plano con clave de
//! exclusión global: una casa con muchos registros tarda
//! lo suyo y el panel sigue el resultado por el canal de
//! trabajos y la lista anotada. Sin reautenticación: no
//! descarga, no ejecuta unidades y no reinicia nada. La
//! en seco del temporizador es el mismo trabajo acotado
//! a políticas efectivas y la periódica el mismo trabajo
//! con actor `podpot`, coordinada con el nativo la noche
//! que este dispara: sin duplicar motor ni noche.

use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::SessionIdentity;
use crate::comprobacion::{
    AlcanceComprobacion, EstadoPeriodica, VistaComprobacion, VistaVersionPodpot, ahora_ms,
    alcance_incluye, anotaciones, anotar_con_omitidos, comprobar, comprobar_version_propia,
    marcar_digest_avisado, vista_anotada,
};
use crate::error::AppError;
use crate::modelo;
use crate::periodica::{misma_noche, proxima_debida};
use crate::state::AppState;
use crate::trabajos::{ElementoTrabajo, NuevoTrabajo, Trabajo};
use crate::webhook::{EventoWebhook, enviar_con_reintento};

/// `GET /api/v1/auto-update/check`
pub async fn obtener_comprobacion(
    State(state): State<AppState>,
) -> Result<ApiResponse<VistaComprobacion>, AppError> {
    let mut vista = vista_anotada(&state.estado_actualizaciones);
    let ajustes = state.ajustes.actuales();
    let omitidas = vista
        .last_check
        .as_ref()
        .map(|ultima| ultima.skipped_services.clone())
        .unwrap_or_default();
    let proxima = state.periodica.proxima().or_else(|| {
        proxima_debida(
            &ajustes,
            vista.last_check.as_ref().map(|ultima| ultima.checked_at_ms),
            ahora_ms(),
            &state.periodica.zona(),
        )
    });
    for anterior in &mut vista.previous_images {
        anterior.protection_until_ms =
            crate::comprobacion::proteccion_hasta_ms(anterior, ajustes.rollback_retention_days);
    }
    let anotadas = anotaciones(&state.estado_actualizaciones);
    for resultado in &mut vista.services {
        if let Some(anotacion) = anotadas.get(&resultado.service_id)
            && crate::comprobacion::bloqueo_vigente(anotacion, ahora_ms())
        {
            resultado.reverted = true;
            resultado.rollback_blocked_until_ms = anotacion.rollback_blocked_until_ms;
            if resultado.status == "available" {
                resultado.status = "not_checkable".to_owned();
                resultado.code = Some("rollback_blocked".to_owned());
            }
        }
    }
    vista.periodic = Some(EstadoPeriodica {
        frequency: ajustes.check_frequency.as_str().to_owned(),
        time: ajustes.check_time.clone(),
        next_check_at_ms: proxima,
        timezone: state.periodica.zona().nombre().to_owned(),
        skipped_services: omitidas,
    });
    Ok(ApiResponse::new(vista))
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

/// De dónde nace una comprobación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OrigenComprobacion {
    Manual,
    EnSeco,
    Periodica,
}

impl OrigenComprobacion {
    fn como_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::EnSeco => "dry_run",
            Self::Periodica => "periodic",
        }
    }

    fn en_llano(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::EnSeco => "en seco",
            Self::Periodica => "periódica",
        }
    }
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
        ApiResponse::new(lanzar(&state, identidad, OrigenComprobacion::Manual, None).await),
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
        ApiResponse::new(lanzar(&state, identidad, OrigenComprobacion::EnSeco, None).await),
    ))
}

/// `POST /api/v1/auto-update/self-version`
///
/// Versión de podpot solo al pulsar: una fuente con
/// plazo acotado y respuesta directa, sin trabajo, sin
/// anotar en estado y sin reautenticación. El cuerpo no
/// admite destinos: el registro sale de la imagen
/// declarada de la propia resuelta contra la foto.
pub async fn comprobar_version(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaVersionPodpot>, AppError> {
    cuerpo_vacio(&cuerpo)?;
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let vista = comprobar_version_propia(&foto, state.comprobador.as_ref()).await;
    registrar_accion(
        identidad.as_ref().map(|Extension(identidad)| identidad),
        "self-version-check",
        vista.service_id.as_deref().unwrap_or("podpot"),
        &vista.status,
    );
    Ok(ApiResponse::new(vista))
}

/// Lanza la periódica debida: la llama el planificador,
/// con actor `podpot` y coordinación al ejecutar.
pub(crate) async fn lanzar_periodica(state: &AppState, debida_ms: i64) -> Trabajo {
    lanzar(state, None, OrigenComprobacion::Periodica, Some(debida_ms)).await
}

/// Nace el trabajo con los elementos de la foto y al
/// ejecutar re-resuelve: lo que cambió en cola se
/// comprueba como está, no como estaba.
async fn lanzar(
    state: &AppState,
    identidad: Option<SessionIdentity>,
    origen: OrigenComprobacion,
    debida_ms: Option<i64>,
) -> Trabajo {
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
            origen != OrigenComprobacion::EnSeco
                || alcance_incluye(AlcanceComprobacion::SoloEfectivas, servicio)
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
    let actor = match origen {
        OrigenComprobacion::Periodica => "podpot".to_owned(),
        _ => identidad
            .as_ref()
            .map(|identidad| identidad.sub.clone())
            .unwrap_or_else(|| "sin-sesion".to_owned()),
    };
    let nuevo = NuevoTrabajo {
        kind: "update-check".to_owned(),
        actor,
        target_type: "auto-update".to_owned(),
        target_id: match origen {
            OrigenComprobacion::EnSeco => "timer-dry-run".to_owned(),
            OrigenComprobacion::Periodica => "periodic".to_owned(),
            OrigenComprobacion::Manual => "check".to_owned(),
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
            // Coordinación: la noche que el nativo dispara,
            // las políticas efectivas las mira él y la
            // periódica las anota omitidas; la manual y la
            // en seco no se excluyen de nada.
            let mut alcance = match origen {
                OrigenComprobacion::EnSeco => AlcanceComprobacion::SoloEfectivas,
                _ => AlcanceComprobacion::Todos,
            };
            let mut omitidos: Vec<String> = Vec::new();
            if origen == OrigenComprobacion::Periodica
                && let Some(debida) = debida_ms
                && let Ok(temporizador) = estado_app.systemd.temporizador().await
                && temporizador.timer.activa()
                && let Some(proximo) = temporizador.next_elapse_at_ms
                && misma_noche(debida, proximo, &estado_app.periodica.zona())
            {
                alcance = AlcanceComprobacion::SinEfectivas;
                omitidos = foto
                    .services
                    .iter()
                    .filter(|servicio| {
                        alcance_incluye(AlcanceComprobacion::SoloEfectivas, servicio)
                    })
                    .map(|servicio| servicio.id.clone())
                    .collect();
            }
            let avisados_antes = anotaciones(&estado_app.estado_actualizaciones);
            let inventario = estado_app.inventario.inventario().await.ok();
            let resultados = comprobar(
                &foto,
                inventario.as_ref(),
                estado_app.comprobador.as_ref(),
                estado_app.config.home_dir.as_deref(),
                estado_app.config.runtime_dir.as_deref(),
                alcance,
                ahora_ms(),
                &avisados_antes,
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
            for omitido in &omitidos {
                let unidad = foto
                    .services
                    .iter()
                    .find(|servicio| &servicio.id == omitido)
                    .map(|servicio| servicio.systemd.expected_unit.clone())
                    .unwrap_or_default();
                let mut elemento = ElementoTrabajo::pendiente(omitido.clone(), unidad);
                elemento.status = "skipped".to_owned();
                elemento.code = Some("skipped_native_timer".to_owned());
                elemento.message = Some(
                    "omitida por temporizador nativo: su política efectiva la aplica Podman esta noche"
                        .to_owned(),
                );
                control.elemento_terminado(elemento);
            }
            let ultima = anotar_con_omitidos(
                &estado_app.estado_actualizaciones,
                origen.como_str(),
                &resultados,
                &omitidos,
                ahora_ms(),
            );
            control.linea(
                None,
                &format!(
                    "comprobación {}: {} disponibles, {} al día, {} no comprobables, {} omitidas por temporizador nativo{}; no se descargó nada",
                    origen.en_llano(),
                    ultima.available,
                    ultima.up_to_date,
                    ultima.not_checkable,
                    ultima.skipped,
                    if ultima.annotated {
                        ""
                    } else {
                        " (sin anotar en el estado)"
                    }
                ),
            );
            // Una línea de resumen en el registro, nunca
            // una por servicio ni credencial alguna. La
            // periódica firma podpot.
            let resumen = format!(
                "{} disponibles, {} al día, {} no comprobables, {} omitidas por temporizador nativo",
                ultima.available, ultima.up_to_date, ultima.not_checkable, ultima.skipped
            );
            let desenlace = if ultima.annotated { "ok" } else { "failed" };
            match origen {
                OrigenComprobacion::Periodica => {
                    crate::acciones::registrar(
                        "podpot",
                        "update-check-periodic",
                        &resumen,
                        desenlace,
                    );
                }
                OrigenComprobacion::EnSeco => {
                    registrar_accion(
                        identidad.as_ref(),
                        "update-check-dry-run",
                        &resumen,
                        desenlace,
                    );
                }
                OrigenComprobacion::Manual => {
                    registrar_accion(identidad.as_ref(), "update-check", &resumen, desenlace);
                }
            }
            // Webhook de disponible: una vez por digest
            // nuevo, solo si Ajustes lo activa, hay URL y
            // la comprobación quedó anotada; la en seco no
            // tiene efectos y no avisa.
            if origen != OrigenComprobacion::EnSeco
                && ultima.annotated
                && estado_app.ajustes.actuales().webhook_update_available
                && let Some(avisador) = estado_app.webhook.actual()
            {
                for resultado in resultados
                    .iter()
                    .filter(|resultado| resultado.status == "available")
                {
                    let Some(digest) = resultado
                        .remote_digest
                        .clone()
                        .or_else(|| resultado.resolved_image_id.clone())
                    else {
                        continue;
                    };
                    let ya_avisado = avisados_antes
                        .get(&resultado.service_id)
                        .and_then(|anotacion| anotacion.notified_digest.as_deref())
                        == Some(digest.as_str());
                    if ya_avisado {
                        continue;
                    }
                    let evento = EventoWebhook::disponible(
                        resultado.card_id.clone(),
                        resultado.card_name.clone(),
                        resultado.service_id.clone(),
                        resultado.unit.clone(),
                        resultado.declared_image.clone(),
                        digest.clone(),
                        ahora_ms(),
                    );
                    if enviar_con_reintento(avisador.as_ref(), &evento).await {
                        marcar_digest_avisado(
                            &estado_app.estado_actualizaciones,
                            &resultado.service_id,
                            &digest,
                        );
                    }
                }
            }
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

    use crate::comprobacion::ErrorComprobacion;
    use crate::comprobacion::fake::FakeComprobador;
    use crate::podman::fake::FakeInventario;
    use crate::podman::{ContenedorReal, ImagenReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{
        Entorno, entorno_con_comprobacion, entorno_con_comprobacion_y_vars, peticion_json,
    };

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

    async fn casa() -> (Entorno, Arc<FakeComprobador>, Arc<FakeSystemd>) {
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
        let systemd = Arc::new(FakeSystemd::new());
        let entorno = entorno_con_comprobacion(
            systemd.clone(),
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
        (entorno, comprobador, systemd)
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
        let (entorno, comprobador, _systemd) = casa().await;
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
        let (entorno, comprobador, _systemd) = casa().await;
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
        let (entorno, comprobador, _systemd) = casa().await;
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
    /// La periódica la noche del nativo omite políticas
    /// efectivas, comprueba el resto y firma podpot.
    #[tokio::test]
    async fn periodica_coordina_con_el_temporizador() {
        let (entorno, _comprobador, systemd) = casa().await;
        entorno
            .state()
            .periodica
            .fijar_zona(crate::periodica::ZonaHoraria::utc());
        let debida = 1_798_000_000_000i64; // 2026-12-23 04:26 UTC
        let mut temporizador = systemd.temporizador_actual();
        temporizador.timer.exists = true;
        temporizador.timer.active_state = Some(crate::systemd::ActiveState::Active);
        temporizador.next_elapse_at_ms = Some(debida + 3_600_000);
        systemd.fijar_temporizador(temporizador);

        let trabajo = super::lanzar_periodica(entorno.state(), debida).await;
        assert_eq!(trabajo.actor, "podpot");
        let terminado = esperar_trabajo(&entorno, &trabajo.id).await;
        let omitido = terminado["elements"]
            .as_array()
            .expect("elementos")
            .iter()
            .find(|e| e["id"] == "web.container")
            .expect("web omitida");
        assert_eq!(omitido["status"], "skipped", "{terminado}");
        assert_eq!(omitido["code"], "skipped_native_timer", "{terminado}");

        let (_status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::GET,
            "/api/v1/auto-update/check",
            json!({}),
        )
        .await;
        let datos = &cuerpo["data"];
        assert_eq!(datos["last_check"]["origin"], "periodic", "{datos}");
        assert_eq!(datos["last_check"]["skipped"], 1, "{datos}");
        assert_eq!(
            datos["last_check"]["skipped_services"][0], "web.container",
            "{datos}"
        );
        assert_eq!(datos["periodic"]["frequency"], "daily", "{datos}");
        assert_eq!(
            datos["periodic"]["skipped_services"][0], "web.container",
            "{datos}"
        );
        // Los sin política sí se comprobaron.
        assert_eq!(
            por_servicio(&datos["services"], "otra.container")["status"],
            "available",
            "{datos}"
        );
        let ventana = crate::acciones::ventana();
        assert!(
            ventana.iter().any(|entrada| {
                entrada.actor == "podpot" && entrada.action == "update-check-periodic"
            }),
            "la periódica firma podpot en el registro"
        );
    }

    /// Webhook de disponible: una vez por digest nuevo.
    #[tokio::test]
    async fn webhook_de_disponible_una_vez_por_digest() {
        let (entorno, _comprobador, _systemd) = casa().await;
        let mut ajustes = entorno.state().ajustes.actuales();
        ajustes.webhook_update_available = true;
        ajustes.webhook =
            crate::ajustes::WebhookAjuste::Url("https://example.test/hook".to_owned());
        entorno
            .state()
            .ajustes
            .guardar(ajustes, None)
            .expect("guardar ajustes");
        let webhook = Arc::new(crate::webhook::fake::FakeWebhook::new());
        entorno.state().webhook.fijar(Some(webhook.clone()));

        comprobar_y_esperar(&entorno, "/api/v1/auto-update/check").await;
        let primeros = webhook.intentos().len();
        assert!(primeros > 0, "avisa de los disponibles");
        assert!(
            webhook
                .intentos()
                .iter()
                .all(|evento| evento.event == "update_available" && evento.remote_digest.is_some()),
            "claves de disponible"
        );
        comprobar_y_esperar(&entorno, "/api/v1/auto-update/check").await;
        assert_eq!(
            webhook.intentos().len(),
            primeros,
            "mismo digest no repite aviso"
        );
    }

    /// Casa con la propia declarada y su imagen en el
    /// inventario, para el botón de versión.
    async fn casa_propia(comprobador: Arc<FakeComprobador>, declarada: &str) -> Entorno {
        let inventario = Inventario {
            contenedores: vec![contenedor(
                "c-podpot",
                "systemd-podpot",
                "img-podpot",
                "podpot.service",
            )],
            volumenes: Vec::new(),
            redes: Vec::new(),
            imagenes: vec![imagen(
                "img-podpot",
                "ghcr.io/atareao/podpot:0.3.1",
                vec![format!("ghcr.io/atareao/podpot@{VIEJO}")],
            )],
        };
        let entorno = entorno_con_comprobacion_y_vars(
            Arc::new(FakeSystemd::new()),
            Arc::new(FakeInventario::con(inventario)),
            comprobador,
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("podpot.container"),
            format!("[Container]\nImage={declarada}\n"),
        )
        .expect("fixture propia");
        entorno
    }

    async fn pedir_version(entorno: &Entorno) -> Value {
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/self-version",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        cuerpo["data"].clone()
    }

    /// Hay versión nueva: digest de latest distinto y
    /// etiqueta semántica mayor, preguntando a latest
    /// aunque la declarada fije una versión.
    #[tokio::test]
    async fn version_nueva_de_podpot() {
        let comprobador = Arc::new(
            FakeComprobador::new()
                .con_digest("ghcr.io/atareao/podpot:latest", NUEVO)
                .con_etiquetas(
                    "ghcr.io/atareao/podpot:latest",
                    &["latest", "0.3.1", "0.4.0", "v0.4.1", "dev"],
                ),
        );
        let entorno = casa_propia(comprobador.clone(), "ghcr.io/atareao/podpot:0.3.1").await;
        let datos = pedir_version(&entorno).await;
        assert_eq!(datos["status"], "available", "{datos}");
        assert_eq!(datos["current_version"], "0.3.1", "{datos}");
        assert_eq!(datos["available_version"], "0.4.1", "{datos}");
        assert_eq!(datos["current_digest"], VIEJO, "{datos}");
        assert_eq!(datos["available_digest"], NUEVO, "{datos}");
        assert_eq!(
            comprobador.pedidos(),
            vec![
                "ghcr.io/atareao/podpot:latest".to_owned(),
                "ghcr.io/atareao/podpot#tags".to_owned(),
            ]
        );
        let ventana = crate::acciones::ventana();
        assert!(
            ventana.iter().any(|entrada| {
                entrada.action == "self-version-check" && entrada.result == "available"
            }),
            "la comprobación de versión se registra con resumen"
        );
    }

    /// Al día: el digest de latest casa con el que corre.
    #[tokio::test]
    async fn version_de_podpot_al_dia() {
        let comprobador = Arc::new(
            FakeComprobador::new()
                .con_digest("ghcr.io/atareao/podpot:latest", VIEJO)
                .con_etiquetas("ghcr.io/atareao/podpot:latest", &["latest", "0.3.1"]),
        );
        let entorno = casa_propia(comprobador, "ghcr.io/atareao/podpot:latest").await;
        let datos = pedir_version(&entorno).await;
        assert_eq!(datos["status"], "up_to_date", "{datos}");
        assert!(datos.get("available_version").is_none(), "{datos}");
    }

    /// Fijada por digest: la comparación es contra ese
    /// digest y latest manda en la pregunta.
    #[tokio::test]
    async fn version_de_podpot_fijada_por_digest() {
        let comprobador = Arc::new(
            FakeComprobador::new()
                .con_digest("ghcr.io/atareao/podpot:latest", NUEVO)
                .con_etiquetas("ghcr.io/atareao/podpot:latest", &["latest", "0.4.0"]),
        );
        let declarada = format!("ghcr.io/atareao/podpot@{VIEJO}");
        let entorno = casa_propia(comprobador, &declarada).await;
        let datos = pedir_version(&entorno).await;
        assert_eq!(datos["status"], "available", "{datos}");
        assert_eq!(datos["available_version"], "0.4.0", "{datos}");
        assert_eq!(datos["current_digest"], VIEJO, "{datos}");
    }

    /// Registro caído y límite de ritmo: clasificados,
    /// sin listar etiquetas ni reintentar solo.
    #[tokio::test]
    async fn version_de_podpot_registro_caido_y_limite() {
        for (code, message) in [
            ("registry_unavailable", "no se pudo hablar con el registro"),
            ("rate_limited", "el registro limita el ritmo"),
        ] {
            let comprobador = Arc::new(FakeComprobador::new().con_error(
                "ghcr.io/atareao/podpot:latest",
                ErrorComprobacion {
                    code: code.to_owned(),
                    message: message.to_owned(),
                    remedy: None,
                    retry_after_secs: None,
                },
            ));
            let entorno = casa_propia(comprobador.clone(), "ghcr.io/atareao/podpot:latest").await;
            let datos = pedir_version(&entorno).await;
            assert_eq!(datos["status"], "not_checkable", "{datos}");
            assert_eq!(datos["code"], code, "{datos}");
            assert_eq!(comprobador.pedidos().len(), 1, "sin segunda llamada");
        }
    }

    /// Sin propia identificada no se llama a ningún
    /// registro, y el cuerpo no admite destinos.
    #[tokio::test]
    async fn version_sin_propia_no_llama_y_cuerpo_cerrado() {
        let (entorno, comprobador, _systemd) = casa().await;
        let datos = pedir_version(&entorno).await;
        assert_eq!(datos["status"], "not_checkable", "{datos}");
        assert_eq!(datos["code"], "self_not_identified", "{datos}");
        assert!(comprobador.pedidos().is_empty());

        let comprobador = Arc::new(FakeComprobador::new());
        let entorno = casa_propia(comprobador.clone(), "ghcr.io/atareao/podpot:latest").await;
        let (status, _cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/self-version",
            json!({"registry": "ghcr.io"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(comprobador.pedidos().is_empty());
    }
}

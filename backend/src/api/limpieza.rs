//! Las rutas de limpieza protegida.
//!
//! `POST /api/v1/cleanup/plan` enseña la lista exacta de
//! huérfanos contra una foto reconstruida sin tocar nada, y
//! `POST /api/v1/cleanup` ejecuta solo la selección
//! confirmada como trabajo de acción con parcial dicho.
//! Reautenticación delicada también en el plan, nombre
//! escrito por cada volumen comprobado en servidor y
//! re-resolución antes de crear el trabajo y al arrancar:
//! lo que dejó de ser huérfano no se borra y el parcial lo
//! dice, sin forzar y sin tumbar el resto.
//!
//! El trabajo no tiene tarjeta dueña: su salida vive en el
//! trabajo, sin fingir una tarjeta ni mezclarse en logs
//! ajenos. Cada elemento se registra con categoría,
//! identidad y resultado, nunca con contenido.

use std::collections::BTreeSet;

use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::comprobacion::{ahora_ms, anotaciones, proteccion_vigente};
use crate::error::AppError;
use crate::limpieza::{
    CATEGORIAS, ElementoLimpieza, PlanLimpieza, ProteccionActualizaciones,
    calcular_plan_con_proteccion,
};
use crate::modelo::construir_para_limpieza;
use crate::podman::{ObjetoBorrado, PodmanError};
use crate::state::AppState;
use crate::trabajos::{ControlTrabajo, ElementoTrabajo, NuevoTrabajo};

/// Un elemento confirmado por quien limpia.
#[derive(Debug, Clone, Deserialize)]
pub struct Seleccionado {
    /// Categoría del plan.
    pub category: String,
    /// Identidad dentro de la categoría.
    pub id: String,
    /// Nombre escrito para un volumen, exacto.
    #[serde(default)]
    pub typed_name: Option<String>,
}

/// El cuerpo confirmado de la ejecución.
#[derive(Debug, Clone, Deserialize)]
pub struct ConfirmarLimpieza {
    /// La selección exacta, elemento a elemento.
    pub selection: Vec<Seleccionado>,
}

fn guarda(identidad: Option<&Extension<SessionIdentity>>, accion: &str) -> Result<(), AppError> {
    if let Err(error) = exigir_autenticacion_reciente(identidad.map(|Extension(i)| i)) {
        registrar_accion(identidad.map(|Extension(i)| i), accion, "cleanup", "error");
        return Err(error);
    }
    Ok(())
}

async fn plan_reconstruido(state: &AppState) -> (PlanLimpieza, Vec<String>) {
    let foto = construir_para_limpieza(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let tarjetas: Vec<String> = foto
        .instantanea
        .cards
        .iter()
        .map(|tarjeta| tarjeta.id.clone())
        .collect();
    let mut proteccion = ProteccionActualizaciones {
        ilegible: state.estado_actualizaciones.ilegible(),
        ..ProteccionActualizaciones::default()
    };
    // Solo protege la anotación vigente: descartada o
    // caducada, anterior y candidata vuelven a ser
    // huérfanas ofrecibles si nada más las protege.
    let plazo = state.ajustes.actuales().rollback_retention_days;
    let ahora = ahora_ms();
    for anotacion in anotaciones(&state.estado_actualizaciones)
        .values()
        .filter(|anotacion| proteccion_vigente(anotacion, plazo, ahora))
    {
        if let Some(id) = &anotacion.previous_image_id {
            proteccion.ids.insert(id.clone());
        }
        if let Some(id) = &anotacion.candidate_image_id {
            proteccion.ids.insert(id.clone());
        }
        if let Some(digest) = &anotacion.previous_image_digest {
            proteccion.digests.insert(digest.clone());
        }
        if let Some(digest) = &anotacion.candidate_digest {
            proteccion.digests.insert(digest.clone());
        }
        for digest in &anotacion.previous_repo_digests {
            proteccion.digests.insert(digest.clone());
        }
    }
    (calcular_plan_con_proteccion(&foto, &proteccion), tarjetas)
}

/// `POST /api/v1/cleanup/plan` — la lista exacta, sin tocar nada.
pub async fn plan_limpieza(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
) -> Result<ApiResponse<PlanLimpieza>, AppError> {
    guarda(identidad.as_ref(), "cleanup-plan")?;
    let (plan, _) = plan_reconstruido(&state).await;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "cleanup-plan",
        "cleanup",
        if plan.executable { "ok" } else { "blocked" },
    );
    Ok(ApiResponse::new(plan))
}

fn cuerpo(bytes: &[u8]) -> Result<ConfirmarLimpieza, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        AppError::BadRequest(format!(
            "el cuerpo de la limpieza no es la selección confirmada esperada: {causa}"
        ))
    })
}

/// Ordena la selección por categoría y orden confirmado, y
/// resuelve cada elemento contra el plan reconstruido.
fn resolver_seleccion(
    confirmado: &ConfirmarLimpieza,
    plan: &PlanLimpieza,
) -> Result<Vec<ElementoLimpieza>, AppError> {
    if confirmado.selection.is_empty() {
        return Err(AppError::CleanupPlanChanged(
            "la selección está vacía: no se ejecuta una limpieza sin elementos confirmados"
                .to_owned(),
        ));
    }
    let mut vistos: BTreeSet<(String, String)> = BTreeSet::new();
    for seleccionado in &confirmado.selection {
        if !CATEGORIAS.contains(&seleccionado.category.as_str()) {
            return Err(AppError::CleanupPlanChanged(format!(
                "la categoría {} no existe en el plan de limpieza",
                seleccionado.category
            )));
        }
        if !vistos.insert((seleccionado.category.clone(), seleccionado.id.clone())) {
            return Err(AppError::CleanupPlanChanged(format!(
                "la selección repite {} de {}: cada elemento confirmado es un elemento listado",
                seleccionado.id, seleccionado.category
            )));
        }
        if seleccionado.category == "volumes"
            && seleccionado.typed_name.as_deref() != Some(seleccionado.id.as_str())
        {
            return Err(AppError::CleanupPlanChanged(format!(
                "el volumen {} exige escribir su nombre exacto para confirmar que se pierden sus datos",
                seleccionado.id
            )));
        }
    }
    if !plan.executable {
        let motivos: Vec<&str> = plan.blockers.iter().map(|b| b.message.as_str()).collect();
        return Err(AppError::CleanupBlocked(format!(
            "la limpieza bloqueó por foto incompleta y no se tocó nada: {}",
            motivos.join("; ")
        )));
    }
    let mut ordenados: Vec<ElementoLimpieza> = Vec::new();
    for categoria in CATEGORIAS {
        for seleccionado in confirmado
            .selection
            .iter()
            .filter(|s| s.category == categoria)
        {
            match plan.elemento(categoria, &seleccionado.id) {
                Some(elemento) => ordenados.push(elemento.clone()),
                None => {
                    return Err(AppError::CleanupPlanChanged(format!(
                        "{} de {} ya no es huérfano elegible desde el plan: no se ejecutó nada, pide el plan de nuevo",
                        seleccionado.id, categoria
                    )));
                }
            }
        }
    }
    Ok(ordenados)
}

fn elemento_de_trabajo(elemento: &ElementoLimpieza) -> ElementoTrabajo {
    ElementoTrabajo::pendiente(
        format!("{}/{}", elemento.category, elemento.id),
        &elemento.name,
    )
}

async fn ejecutar_elemento(
    state: &AppState,
    control: &ControlTrabajo,
    identidad: Option<&SessionIdentity>,
    elemento: &ElementoLimpieza,
    plan_fresco: Option<&PlanLimpieza>,
) {
    let pendiente = elemento_de_trabajo(elemento);
    let mut resultado = pendiente.clone();
    control.elemento_en_curso(&pendiente);
    control.linea(
        Some(&pendiente.id),
        &format!("limpiando {} {}…", elemento.category, elemento.name),
    );

    let sigue_huerfano = plan_fresco
        .map(|plan| plan.elemento(&elemento.category, &elemento.id).is_some())
        .unwrap_or(true);
    let foto_bloqueada = plan_fresco.is_some_and(|plan| !plan.executable);

    if foto_bloqueada || !sigue_huerfano {
        resultado.status = "error".to_owned();
        resultado.code = Some("cleanup_item_no_longer_orphan".to_owned());
        resultado.message = Some(
            "dejó de ser huérfano elegible o la foto ya no es completa: no se borró".to_owned(),
        );
    } else {
        let (clase, nombre) = elemento.destino_de_borrado();
        match state.borrado_podman.borrar_objeto(clase, &nombre).await {
            Ok(ObjetoBorrado::Borrado) => {
                resultado.status = "ok".to_owned();
                resultado.message = Some("borrado sin forzar".to_owned());
            }
            Ok(ObjetoBorrado::YaAusente) => {
                resultado.status = "ok".to_owned();
                resultado.message = Some("ya no estaba".to_owned());
            }
            Err(PodmanError::Rechazado { mensaje }) => {
                resultado.status = "error".to_owned();
                resultado.code = Some("cleanup_refused".to_owned());
                resultado.message = Some(mensaje);
            }
            Err(otro) => {
                resultado.status = "error".to_owned();
                resultado.code = Some("podman_unavailable".to_owned());
                resultado.message = Some(otro.to_string());
            }
        }
    }
    control.linea(
        Some(&pendiente.id),
        resultado.message.as_deref().unwrap_or(&resultado.status),
    );
    registrar_accion(
        identidad,
        "cleanup",
        &format!("{}/{}", elemento.category, elemento.id),
        &resultado.status,
    );
    control.elemento_terminado(resultado);
}

/// `POST /api/v1/cleanup` — ejecuta lo confirmado como
/// trabajo y contesta `202` con el trabajo.
pub async fn ejecutar_limpieza(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    guarda(identidad.as_ref(), "cleanup")?;
    let confirmado = cuerpo(&bytes)?;
    let (plan, tarjetas) = plan_reconstruido(&state).await;
    let elementos = match resolver_seleccion(&confirmado, &plan) {
        Ok(elementos) => elementos,
        Err(error) => {
            registrar_accion(
                identidad.as_ref().map(|Extension(i)| i),
                "cleanup",
                "cleanup",
                "blocked",
            );
            return Err(error);
        }
    };

    let actor = identidad
        .as_ref()
        .map(|Extension(i)| i.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let identidad_del_trabajo = identidad.map(|Extension(i)| i);
    let mut claves: Vec<String> = vec!["cleanup".to_owned()];
    for tarjeta in &tarjetas {
        claves.push(format!("card:{tarjeta}"));
    }
    let nuevo = NuevoTrabajo {
        kind: "cleanup".to_owned(),
        actor,
        target_type: "cleanup".to_owned(),
        target_id: "cleanup".to_owned(),
        card_ids: Vec::new(),
        claves,
        elementos: elementos.iter().map(elemento_de_trabajo).collect(),
    };
    let identidad_aceptada = identidad_del_trabajo.clone();
    let estado = state.clone();
    let trabajo = state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            // Si esperó en cola, re-resuelve al arrancar.
            let (plan_fresco, _) = plan_reconstruido(&estado).await;
            for elemento in &elementos {
                ejecutar_elemento(
                    &estado,
                    &control,
                    identidad_del_trabajo.as_ref(),
                    elemento,
                    Some(&plan_fresco),
                )
                .await;
            }
            control.linea(
                None,
                "limpieza terminada: resultado por elemento en el trabajo",
            );
            avisar_modelo(&estado);
        })
    });
    registrar_accion(
        identidad_aceptada.as_ref(),
        "cleanup",
        "cleanup",
        "accepted",
    );
    Ok(ApiResponse::new(trabajo)
        .con_estado(StatusCode::ACCEPTED)
        .into_response())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::podman::fake::{FakeBorrado, FakeInventario};
    use crate::podman::{
        ClaseObjeto, ContenedorReal, ImagenReal, Inventario, RedReal, VolumenReal,
    };
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{
        Entorno, cookie_de_sesion_con_auth_time_hace, entorno_con_borrado,
        entorno_oidc_con_borrado, peticion_json, peticion_json_con_cookie,
    };

    async fn casa() -> (Entorno, Arc<FakeBorrado>) {
        let inventario = Inventario {
            contenedores: vec![ContenedorReal {
                id: "c-parado".to_owned(),
                nombre: "suelto".to_owned(),
                estado: "exited".to_owned(),
                imagen_id: Some("sha256:actual".to_owned()),
                uso_conocido: true,
                ..Default::default()
            }],
            volumenes: vec![
                VolumenReal {
                    nombre: "datos".to_owned(),
                    ..Default::default()
                },
                VolumenReal {
                    nombre: "huerfano".to_owned(),
                    ..Default::default()
                },
            ],
            redes: vec![RedReal {
                id: Some("red-suelta".to_owned()),
                nombre: "suelta".to_owned(),
                ..Default::default()
            }],
            imagenes: vec![
                ImagenReal {
                    id: "sha256:actual".to_owned(),
                    etiquetas_repo: vec!["nginx:latest".to_owned()],
                    tamano_bytes: Some(2048),
                    ..Default::default()
                },
                ImagenReal {
                    id: "sha256:vieja".to_owned(),
                    etiquetas_repo: vec!["nginx:1.26".to_owned()],
                    tamano_bytes: Some(1024),
                    ..Default::default()
                },
            ],
        };
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            Arc::new(FakeSystemd::con([])),
            Arc::new(FakeInventario::con(inventario)),
            borrador.clone(),
            &[],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\nVolume=datos:/data\n",
        )
        .expect("fixture");
        (entorno, borrador)
    }

    async fn plan(entorno: &Entorno) -> (StatusCode, Value) {
        peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/cleanup/plan",
            json!({}),
        )
        .await
    }

    async fn esperar(entorno: &Entorno, id: &str) -> Value {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let trabajo = entorno.state().trabajos.obtener(id).expect("está");
                if trabajo.state.terminado() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("el trabajo termina");
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::GET,
            &format!("/api/v1/jobs/{id}"),
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        cuerpo
    }

    #[tokio::test]
    async fn plan_ofrece_solo_huerfanos_y_ejecuta_con_parcial() {
        let (entorno, borrador) = casa().await;
        let (status, cuerpo) = plan(&entorno).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        let categorias = plan["categories"].as_array().expect("categorías");
        let ids = |categoria: &str| -> Vec<&str> {
            categorias
                .iter()
                .find(|c| c["id"] == categoria)
                .expect("categoría")["items"]
                .as_array()
                .expect("items")
                .iter()
                .filter_map(|i| i["id"].as_str())
                .collect()
        };
        assert_eq!(ids("containers"), ["c-parado"]);
        assert_eq!(ids("images"), ["sha256:vieja"]);
        assert_eq!(ids("volumes"), ["huerfano"]);
        assert_eq!(ids("networks"), ["suelta"]);

        // Volumen sin nombre escrito: bloquea sin tocar nada.
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/cleanup",
            json!({"selection": [{"category": "volumes", "id": "huerfano"}]}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "cleanup_plan_changed");
        assert!(borrador.pedidos().is_empty());

        borrador.rechazar("sha256:vieja");
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/cleanup",
            json!({"selection": [
                {"category": "images", "id": "sha256:vieja"},
                {"category": "volumes", "id": "huerfano", "typed_name": "huerfano"}
            ]}),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert_eq!(cuerpo["data"]["kind"], "cleanup");
        assert_eq!(cuerpo["data"]["target_type"], "cleanup");
        assert_eq!(cuerpo["data"]["card_ids"].as_array().map(Vec::len), Some(0));
        let id = cuerpo["data"]["id"].as_str().expect("id").to_owned();
        let cuerpo = esperar(&entorno, &id).await;
        assert_eq!(
            cuerpo["data"]["state"], "completed_with_failures",
            "{cuerpo}"
        );
        let elementos = cuerpo["data"]["elements"].as_array().expect("elementos");
        assert_eq!(elementos[0]["status"], "error");
        assert_eq!(elementos[0]["code"], "cleanup_refused");
        assert_eq!(elementos[1]["status"], "ok");
        assert_eq!(
            borrador.pedidos(),
            [
                (ClaseObjeto::Imagen, "sha256:vieja".to_owned()),
                (ClaseObjeto::Volumen, "huerfano".to_owned())
            ]
        );
    }

    #[tokio::test]
    async fn reauth_vieja_bloquea_plan_y_ejecucion() {
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_oidc_con_borrado(
            Arc::new(FakeSystemd::con([])),
            Arc::new(FakeInventario::con(Inventario::default())),
            borrador,
            &[],
        )
        .await;
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/cleanup/plan",
            &vieja,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required");
    }
}

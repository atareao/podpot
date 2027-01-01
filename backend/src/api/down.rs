//! Las rutas de Down con lista exacta.
//!
//! `POST /api/v1/model/cards/{id}/down/plan` resuelve el plan
//! contra el modelo reconstruido sin tocar nada y
//! `POST /api/v1/model/cards/{id}/down` ejecuta solo las listas
//! confirmadas, en el molde del borrado por capas: si la
//! membresía cambió desde el plan, bloquea sin ejecutar y dice
//! qué cambió. La ejecución es un trabajo de acción en orden
//! fijo: parar los contenedores con resultado por servicio y,
//! solo con todos parados, retirar sin forzado las redes que
//! ninguna otra tarjeta usa. Volúmenes, imágenes y archivos se
//! conservan siempre y el plan los lista como conservados.
//!
//! Reautenticación delicada también en el plan: enseña el
//! objetivo y es la antesala de retirar una red. Cada capa se
//! registra en el journal con actor, tarjeta, acción y
//! resultado, nunca con contenido ni secretos, y la salida se
//! mezcla en el flujo de la tarjeta como el resto de acciones.

use std::collections::BTreeMap;

use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::api::borrado::{BloqueoDelPlan, Conservado, exige_parada, objeto_de, quien_usa};
use crate::api::modelo::{construir, fallo_publicable, unidades_de_tarjeta};
use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, cancelar_observacion_manual, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::error::AppError;
use crate::modelo::{InstantaneaModelo, Recurso, Servicio};
use crate::podman::{ClaseObjeto, ObjetoBorrado, PodmanError};
use crate::state::AppState;
use crate::systemd::{UnitAction, UnitName};
use crate::trabajos::{ControlTrabajo, ElementoTrabajo, NuevoTrabajo};

/// Un servicio de la tarjeta dentro del plan de Down.
#[derive(Debug, Clone, Serialize)]
pub struct ServicioDelDown {
    /// Archivo del servicio.
    pub service_id: String,
    /// Unidad que se pararía, si corre.
    pub unit: String,
    /// Si hay que pararlo: ya parado no se acciona.
    pub running: bool,
    /// Estado activo de su unidad, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_state: Option<String>,
}

/// Una red que Down retiraría tras parar la tarjeta.
#[derive(Debug, Clone, Serialize)]
pub struct RedARetirar {
    /// Archivo `.network` que la declara.
    pub id: String,
    /// Unidad de la red, que no se para como paso aparte.
    pub unit: String,
    /// Nombre o id real que se retiraría por Podman.
    pub name: String,
    /// Si la red real existe ahora.
    pub present: bool,
    /// Si la tarjeta solo la nombra por nombre crudo.
    pub by_name: bool,
}

/// Una red que Down respeta, con su motivo.
#[derive(Debug, Clone, Serialize)]
pub struct RedRespetada {
    /// Archivo `.network`, si la declara un Quadlet descubierto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Nombre de la red respetada.
    pub name: String,
    /// Tarjetas o recursos con los que se comparte, si es por uso.
    pub shared_with: Vec<String>,
    /// Si la tarjeta la nombra por nombre crudo.
    pub by_name: bool,
    /// Código estable del motivo.
    pub code: String,
    /// Motivo en lenguaje llano.
    pub message: String,
}

/// El plan exacto de un Down, antes de tocar nada.
#[derive(Debug, Clone, Serialize)]
pub struct PlanDeDown {
    /// `card`: Down solo existe por tarjeta.
    pub target_type: String,
    /// Identidad de la tarjeta.
    pub target_id: String,
    /// Nombre visible de la tarjeta.
    pub target_name: String,
    /// Todos los servicios de la tarjeta, corriendo o no.
    pub services: Vec<ServicioDelDown>,
    /// Redes que se retirarían con todos parados.
    pub networks_to_remove: Vec<RedARetirar>,
    /// Redes que se respetan, con motivo y con quién.
    pub networks_preserved: Vec<RedRespetada>,
    /// Volúmenes, imágenes y builds que se conservan.
    pub preserved: Vec<Conservado>,
    /// Archivos Quadlet que se conservan, servicios y recursos.
    pub preserved_files: Vec<String>,
    /// Bloqueos del preflight: con alguno, ejecutar no toca nada.
    pub blockers: Vec<BloqueoDelPlan>,
    /// Si el plan se puede ejecutar tal cual se enseña.
    pub executable: bool,
}

/// Las listas confirmadas que la ejecución devuelve.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmarDown {
    services: Vec<String>,
    networks_to_remove: Vec<String>,
    networks_preserved: Vec<String>,
    preserved: Vec<String>,
}

/// Lo resuelto contra el modelo para planificar o ejecutar.
struct Resolucion {
    plan: PlanDeDown,
    unidades: Vec<crate::registros::UnidadDeTarjeta>,
}

/// Códigos de discrepancia que impiden bajar con seguridad.
const CODIGOS_QUE_BLOQUEAN: &[&str] = &[
    "name_conflict",
    "ambiguous_reference",
    "broken_reference",
    "unsupported_reference",
    "invalid_file",
];

/// La guarda delicada de plan y ejecución, registrada si bloquea.
fn guarda(
    identidad: Option<&Extension<SessionIdentity>>,
    accion: &str,
    objetivo: &str,
) -> Result<(), AppError> {
    if let Err(error) = exigir_autenticacion_reciente(identidad.map(|Extension(i)| i)) {
        registrar_accion(identidad.map(|Extension(i)| i), accion, objetivo, "error");
        return Err(error);
    }
    Ok(())
}

/// Deserializa un cuerpo sin citar el valor recibido.
fn cuerpo(bytes: &[u8]) -> Result<ConfirmarDown, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo de Down rechazado");
        AppError::BadRequest("el cuerpo no es una confirmación de Down válida".to_owned())
    })
}

/// Bloqueos de un servicio que se quiere bajar.
///
/// Un archivo inválido o con referencia bloqueada no da una
/// lista de redes fiable, la capa systemd caída no deja saber
/// si corre y un contenedor vivo con la unidad no activa no se
/// para a ciegas. La unidad no cargada con el contenedor parado
/// no bloquea: no hay nada que parar y la red puede retirarse.
fn bloqueos_de_servicio(servicio: &Servicio) -> Vec<BloqueoDelPlan> {
    let mut bloqueos = Vec::new();
    let marca = servicio
        .discrepancies
        .iter()
        .find(|d| CODIGOS_QUE_BLOQUEAN.contains(&d.code.as_str()));
    if !servicio.file.valid || marca.is_some() {
        bloqueos.push(match marca {
            Some(marca) => BloqueoDelPlan {
                code: marca.code.clone(),
                message: marca.message.clone(),
                file_name: Some(servicio.id.clone()),
                used_by: Vec::new(),
            },
            None => BloqueoDelPlan {
                code: "invalid_file".to_owned(),
                message: format!(
                    "{} no parsea sin errores: la lista de redes no es fiable",
                    servicio.id
                ),
                file_name: Some(servicio.id.clone()),
                used_by: Vec::new(),
            },
        });
        return bloqueos;
    }
    match servicio.systemd.loaded {
        None => bloqueos.push(BloqueoDelPlan {
            code: "layer_unavailable".to_owned(),
            message: "la capa systemd no respondió: no se baja sin saber si corre".to_owned(),
            file_name: Some(servicio.id.clone()),
            used_by: Vec::new(),
        }),
        Some(_) => {
            let corre = servicio.podman.present == Some(true)
                && servicio.podman.state.as_deref() == Some("running");
            let cargada_de_aqui = servicio.systemd.loaded == Some(true)
                && servicio.systemd.origin_matches != Some(false);
            if corre && !exige_parada(servicio) {
                bloqueos.push(BloqueoDelPlan {
                    code: "container_alive_unit_not_active".to_owned(),
                    message: format!(
                        "el contenedor de {} sigue vivo pero su unidad no está activa: \
                         resuélvelo antes de bajar la tarjeta",
                        servicio.id
                    ),
                    file_name: Some(servicio.id.clone()),
                    used_by: Vec::new(),
                });
            } else if exige_parada(servicio) && !cargada_de_aqui {
                bloqueos.push(BloqueoDelPlan {
                    code: "unit_not_loaded".to_owned(),
                    message: format!(
                        "la unidad {} está activa pero no cargada desde {}: \
                         no se para a ciegas",
                        servicio.systemd.expected_unit, servicio.id
                    ),
                    file_name: Some(servicio.id.clone()),
                    used_by: Vec::new(),
                });
            }
        }
    }
    bloqueos
}

/// Si un recurso de red está bloqueado para retirar su objeto.
fn red_bloqueada(recurso: &Recurso) -> bool {
    !recurso.file.valid
        || recurso
            .discrepancies
            .iter()
            .any(|d| CODIGOS_QUE_BLOQUEAN.contains(&d.code.as_str()))
}

/// Resuelve una tarjeta contra el modelo para bajarla.
fn resolver(
    state: &AppState,
    foto: &InstantaneaModelo,
    card_id: &str,
) -> Result<Resolucion, AppError> {
    let tarjeta = foto
        .cards
        .iter()
        .find(|tarjeta| tarjeta.id == card_id)
        .ok_or_else(|| AppError::NotFound(format!("la tarjeta `{card_id}` no existe")))?
        .clone();
    let servicios: Vec<Servicio> = tarjeta
        .service_ids
        .iter()
        .filter_map(|id| foto.services.iter().find(|s| &s.id == id).cloned())
        .collect();
    let ids_de_la_tarjeta: Vec<&str> = servicios.iter().map(|s| s.id.as_str()).collect();

    let mut bloqueos = Vec::new();
    if tarjeta.protected
        || servicios
            .iter()
            .any(|s| s.protected || state.identidad_actual().es_quadlet_propia(&s.id))
    {
        bloqueos.push(BloqueoDelPlan {
            code: "protected_unit".to_owned(),
            message: "esta es la tarjeta de podpot y no se puede bajar desde el panel".to_owned(),
            file_name: None,
            used_by: Vec::new(),
        });
    }
    for servicio in &servicios {
        bloqueos.extend(bloqueos_de_servicio(servicio));
    }

    // Candidatas a retirar: redes declaradas con `Network=` que
    // resuelven a un recurso descubierto. El resto de redes
    // nombradas se respeta con su motivo, sin bloquear la parada.
    let mut candidatas: BTreeMap<String, bool> = BTreeMap::new();
    let mut por_dependencia: Vec<String> = Vec::new();
    let mut respetadas: Vec<RedRespetada> = Vec::new();
    let mut respetar = |red: RedRespetada| {
        let clave = red.id.clone().unwrap_or_else(|| red.name.clone());
        if !respetadas
            .iter()
            .any(|otra| otra.id.clone().unwrap_or_else(|| otra.name.clone()) == clave)
        {
            respetadas.push(red);
        }
    };
    for servicio in &servicios {
        for referencia in &servicio.references {
            if referencia.key == "Network" {
                match &referencia.target_id {
                    Some(destino) => {
                        let entrada = candidatas.entry(destino.clone()).or_insert(true);
                        if !referencia.by_name {
                            *entrada = false;
                        }
                    }
                    None => {
                        let nombre = referencia
                            .target_name
                            .clone()
                            .unwrap_or_else(|| referencia.value.clone());
                        let (code, message) = match referencia.resolution.as_str() {
                            "system" => (
                                "system_network",
                                format!(
                                    "la red {nombre} es del sistema o por defecto: no se retira"
                                ),
                            ),
                            "external" => (
                                "external_network",
                                format!("la red {nombre} no la declara ningún Quadlet: se respeta"),
                            ),
                            _ => (
                                "unresolved_network",
                                format!(
                                    "la red {nombre} no se resuelve contra el modelo: se respeta"
                                ),
                            ),
                        };
                        respetar(RedRespetada {
                            id: None,
                            name: nombre,
                            shared_with: Vec::new(),
                            by_name: referencia.by_name,
                            code: code.to_owned(),
                            message,
                        });
                    }
                }
            } else if referencia.kind == "unit_dependency"
                && let Some(destino) = &referencia.target_id
                && foto
                    .resources
                    .iter()
                    .any(|r| &r.id == destino && r.kind == "network")
                && !por_dependencia.contains(destino)
            {
                por_dependencia.push(destino.clone());
            }
        }
    }
    for destino in por_dependencia {
        if candidatas.contains_key(&destino) {
            continue;
        }
        if let Some(recurso) = foto.resources.iter().find(|r| r.id == destino) {
            respetar(RedRespetada {
                id: Some(recurso.id.clone()),
                name: objeto_de(recurso).name,
                shared_with: Vec::new(),
                by_name: false,
                code: "unit_dependency_network".to_owned(),
                message: format!(
                    "{} solo se alcanza por dependencia de unidad: no es la red del \
                     contenedor y no se retira",
                    recurso.id
                ),
            });
        }
    }

    let mut a_retirar: Vec<RedARetirar> = Vec::new();
    for (destino, solo_por_nombre) in candidatas {
        let Some(recurso) = foto.resources.iter().find(|r| r.id == destino) else {
            continue;
        };
        let otros: Vec<_> = quien_usa(foto, &destino)
            .into_iter()
            .filter(|uso| !ids_de_la_tarjeta.contains(&uso.entity_id.as_str()))
            .collect();
        if !otros.is_empty() {
            let mut compartida_con: Vec<String> = Vec::new();
            for uso in &otros {
                let quien = uso
                    .card_name
                    .clone()
                    .unwrap_or_else(|| uso.entity_id.clone());
                if !compartida_con.contains(&quien) {
                    compartida_con.push(quien);
                }
            }
            respetar(RedRespetada {
                id: Some(recurso.id.clone()),
                name: objeto_de(recurso).name,
                shared_with: compartida_con.clone(),
                by_name: solo_por_nombre,
                code: "shared_network".to_owned(),
                message: format!(
                    "{} se comparte con {}: se respeta",
                    recurso.id,
                    compartida_con.join(", ")
                ),
            });
            continue;
        }
        if red_bloqueada(recurso) {
            respetar(RedRespetada {
                id: Some(recurso.id.clone()),
                name: objeto_de(recurso).name,
                shared_with: Vec::new(),
                by_name: solo_por_nombre,
                code: "network_blocked".to_owned(),
                message: format!(
                    "{} está bloqueada por una discrepancia: retirar podría llevarse \
                     la red equivocada y se respeta",
                    recurso.id
                ),
            });
            continue;
        }
        match recurso.podman.present {
            None => bloqueos.push(BloqueoDelPlan {
                code: "layer_unavailable".to_owned(),
                message: format!(
                    "la capa Podman no respondió: no se sabe si la red de {} existe \
                     ni con qué nombre retirarla",
                    recurso.id
                ),
                file_name: Some(recurso.id.clone()),
                used_by: Vec::new(),
            }),
            Some(presente) => a_retirar.push(RedARetirar {
                id: recurso.id.clone(),
                unit: recurso.systemd.expected_unit.clone(),
                name: objeto_de(recurso).name,
                present: presente,
                by_name: solo_por_nombre,
            }),
        }
    }
    a_retirar.sort_by(|a, b| a.id.cmp(&b.id));
    respetadas.sort_by(|a, b| {
        a.id.clone()
            .unwrap_or_else(|| a.name.clone())
            .cmp(&b.id.clone().unwrap_or_else(|| b.name.clone()))
    });

    // Lo conservado: recursos que no son red, imágenes de
    // registro declaradas sin recurso que las respalde y todos
    // los archivos de la tarjeta y sus recursos.
    let mut conservados: Vec<Conservado> = tarjeta
        .resource_ids
        .iter()
        .filter_map(|id| foto.resources.iter().find(|r| &r.id == id))
        .filter(|recurso| recurso.kind != "network")
        .map(|recurso| Conservado {
            id: recurso.id.clone(),
            kind: recurso.kind.clone(),
            shared: recurso.shared,
            shared_with: recurso.shared_with.clone(),
        })
        .collect();
    for servicio in &servicios {
        let con_recurso = servicio
            .references
            .iter()
            .any(|r| r.key == "Image" && r.target_id.is_some());
        if !con_recurso
            && let Some(imagen) = &servicio.image
            && !conservados.iter().any(|c| &c.id == imagen)
        {
            conservados.push(Conservado {
                id: imagen.clone(),
                kind: "registry_image".to_owned(),
                shared: false,
                shared_with: Vec::new(),
            });
        }
    }
    conservados.sort_by(|a, b| a.id.cmp(&b.id));
    let mut archivos: Vec<String> = tarjeta.service_ids.clone();
    for id in &tarjeta.resource_ids {
        if !archivos.contains(id) {
            archivos.push(id.clone());
        }
    }

    let plan = PlanDeDown {
        target_type: "card".to_owned(),
        target_id: tarjeta.id.clone(),
        target_name: tarjeta.name.clone(),
        services: servicios
            .iter()
            .map(|servicio| ServicioDelDown {
                service_id: servicio.id.clone(),
                unit: servicio.systemd.expected_unit.clone(),
                running: exige_parada(servicio),
                active_state: servicio.systemd.active_state.clone(),
            })
            .collect(),
        networks_to_remove: a_retirar,
        networks_preserved: respetadas,
        preserved: conservados,
        preserved_files: archivos,
        executable: bloqueos.is_empty(),
        blockers: bloqueos,
    };
    Ok(Resolucion {
        unidades: unidades_de_tarjeta(foto, &tarjeta.id),
        plan,
    })
}

/// Las claves comparables de las listas del plan.
fn claves_del_plan(plan: &PlanDeDown) -> (Vec<String>, Vec<String>, Vec<String>, Vec<String>) {
    let mut servicios: Vec<String> = plan.services.iter().map(|s| s.service_id.clone()).collect();
    let mut retirar: Vec<String> = plan
        .networks_to_remove
        .iter()
        .map(|r| r.id.clone())
        .collect();
    let mut respetadas: Vec<String> = plan
        .networks_preserved
        .iter()
        .map(|r| r.id.clone().unwrap_or_else(|| r.name.clone()))
        .collect();
    let mut conservados: Vec<String> = plan.preserved.iter().map(|c| c.id.clone()).collect();
    servicios.sort();
    retirar.sort();
    respetadas.sort();
    conservados.sort();
    (servicios, retirar, respetadas, conservados)
}

/// Qué cambió entre lo confirmado y lo re-resuelto, dicho entero.
fn cambios(confirmado: &ConfirmarDown, plan: &PlanDeDown) -> Vec<String> {
    let (servicios, retirar, respetadas, conservados) = claves_del_plan(plan);
    let mut cambios = Vec::new();
    let mut comparar = |que: &str, antes: &[String], ahora: &[String]| {
        let mut antes: Vec<String> = antes.to_vec();
        antes.sort();
        if antes != ahora {
            cambios.push(format!(
                "{que}: confirmado [{}], ahora [{}]",
                antes.join(", "),
                ahora.join(", ")
            ));
        }
    };
    comparar("servicios", &confirmado.services, &servicios);
    comparar("redes a retirar", &confirmado.networks_to_remove, &retirar);
    comparar(
        "redes respetadas",
        &confirmado.networks_preserved,
        &respetadas,
    );
    comparar("conservados", &confirmado.preserved, &conservados);
    cambios
}

/// Publica una línea de Down en el trabajo y en el flujo.
fn publicar_linea(
    state: &AppState,
    control: &ControlTrabajo,
    tarjeta: &str,
    unidades: &[crate::registros::UnidadDeTarjeta],
    elemento: Option<&str>,
    texto: &str,
) {
    control.linea(elemento, texto);
    state
        .registros
        .publicar_accion(tarjeta, unidades, elemento, texto);
}

/// `POST /api/v1/model/cards/{id}/down/plan` — el plan exacto.
pub async fn plan_down(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
) -> Result<ApiResponse<PlanDeDown>, AppError> {
    guarda(identidad.as_ref(), "down-plan", &id)?;
    let foto = construir(&state).await;
    let resolucion = resolver(&state, &foto, &id)?;
    registrar_accion(
        identidad.as_ref().map(|Extension(i)| i),
        "down-plan",
        &id,
        if resolucion.plan.executable {
            "ok"
        } else {
            "blocked"
        },
    );
    Ok(ApiResponse::new(resolucion.plan))
}

/// `POST /api/v1/model/cards/{id}/down` — ejecuta lo confirmado
/// como trabajo en orden fijo y contesta `202` con el trabajo.
pub async fn ejecutar_down(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    guarda(identidad.as_ref(), "down", &id)?;
    let confirmado = cuerpo(&bytes)?;
    let foto = construir(&state).await;
    let resolucion = resolver(&state, &foto, &id)?;
    let plan = resolucion.plan.clone();

    let cambios = cambios(&confirmado, &plan);
    if !cambios.is_empty() {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "down",
            &id,
            "blocked",
        );
        return Err(AppError::DownPlanChanged(format!(
            "la membresía cambió desde el plan y no se ejecutó nada: {}; \
             pide el plan de nuevo y confirma la lista nueva",
            cambios.join("; ")
        )));
    }
    if !plan.blockers.is_empty() {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "down",
            &id,
            "blocked",
        );
        if plan.blockers.iter().any(|b| b.code == "protected_unit") {
            return Err(AppError::ProtectedUnit(
                "esta es la tarjeta de podpot y no se puede bajar desde el panel".to_owned(),
            ));
        }
        let motivos: Vec<&str> = plan.blockers.iter().map(|b| b.message.as_str()).collect();
        return Err(AppError::DownBlocked(format!(
            "Down bloqueado sin tocar nada: {}",
            motivos.join("; ")
        )));
    }

    let identidad = identidad.map(|Extension(i)| i);
    cancelar_observacion_manual(
        &state,
        identidad.as_ref(),
        &plan
            .services
            .iter()
            .map(|servicio| servicio.service_id.clone())
            .collect::<Vec<_>>(),
    );
    let actor = identidad
        .as_ref()
        .map(|identidad| identidad.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let mut claves = vec![format!("card:{id}")];
    claves.extend(
        plan.networks_to_remove
            .iter()
            .map(|red| format!("entity:{}", red.id)),
    );
    let mut elementos: Vec<ElementoTrabajo> = plan
        .services
        .iter()
        .map(|servicio| ElementoTrabajo::pendiente(&servicio.service_id, &servicio.unit))
        .collect();
    elementos.extend(
        plan.networks_to_remove
            .iter()
            .map(|red| ElementoTrabajo::pendiente(&red.id, &red.unit)),
    );
    let nuevo = NuevoTrabajo {
        kind: "down".to_owned(),
        actor,
        target_type: "card".to_owned(),
        target_id: id.clone(),
        card_ids: vec![id.clone()],
        claves,
        elementos,
    };
    let identidad_del_trabajo = identidad.clone();
    let estado = state.clone();
    let tarjeta = id.clone();
    let unidades = resolucion.unidades;
    let trabajo = state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            publicar_linea(
                &estado,
                &control,
                &tarjeta,
                &unidades,
                None,
                &format!("bajando la tarjeta {} (Down)", plan.target_name),
            );
            for red in &plan.networks_preserved {
                publicar_linea(
                    &estado,
                    &control,
                    &tarjeta,
                    &unidades,
                    None,
                    &format!("red respetada: {}", red.message),
                );
            }
            if !plan.preserved.is_empty() {
                let nombres: Vec<&str> = plan.preserved.iter().map(|c| c.id.as_str()).collect();
                publicar_linea(
                    &estado,
                    &control,
                    &tarjeta,
                    &unidades,
                    None,
                    &format!(
                        "conservado sin tocar: {} y los archivos Quadlet",
                        nombres.join(", ")
                    ),
                );
            }

            // Primera capa: parar los contenedores, resultado por
            // servicio y sin detenerse en el fallo de uno.
            let mut algo_vivo = false;
            for servicio in &plan.services {
                let pendiente = ElementoTrabajo::pendiente(&servicio.service_id, &servicio.unit);
                let mut resultado = pendiente.clone();
                if servicio.running {
                    control.elemento_en_curso(&pendiente);
                    publicar_linea(
                        &estado,
                        &control,
                        &tarjeta,
                        &unidades,
                        Some(&servicio.service_id),
                        &format!("parando {}", servicio.service_id),
                    );
                    match UnitName::parse(&servicio.unit) {
                        Ok(unidad) => {
                            match estado.systemd.action(&unidad, UnitAction::Stop).await {
                                Ok(estado_unidad) => {
                                    resultado.status = "ok".to_owned();
                                    resultado.active_state =
                                        Some(estado_unidad.active_state.as_str().to_owned());
                                    publicar_linea(
                                        &estado,
                                        &control,
                                        &tarjeta,
                                        &unidades,
                                        Some(&servicio.service_id),
                                        &format!("{} parado", servicio.service_id),
                                    );
                                }
                                Err(error) => {
                                    let (code, message) = fallo_publicable(&error, &servicio.unit);
                                    resultado.status = "error".to_owned();
                                    resultado.code = Some(code);
                                    resultado.message = Some(message.clone());
                                    algo_vivo = true;
                                    publicar_linea(
                                        &estado,
                                        &control,
                                        &tarjeta,
                                        &unidades,
                                        Some(&servicio.service_id),
                                        &format!(
                                            "{} no se pudo parar: {message}",
                                            servicio.service_id
                                        ),
                                    );
                                }
                            }
                        }
                        Err(error) => {
                            let (code, message) = fallo_publicable(&error, &servicio.unit);
                            resultado.status = "error".to_owned();
                            resultado.code = Some(code);
                            resultado.message = Some(message);
                            algo_vivo = true;
                        }
                    }
                } else {
                    resultado.status = "ok".to_owned();
                    resultado.active_state = servicio.active_state.clone();
                    resultado.message = Some("ya estaba parado".to_owned());
                    publicar_linea(
                        &estado,
                        &control,
                        &tarjeta,
                        &unidades,
                        Some(&servicio.service_id),
                        &format!("{} ya estaba parado", servicio.service_id),
                    );
                }
                registrar_accion(
                    identidad_del_trabajo.as_ref(),
                    "down",
                    &format!("{tarjeta}/{}", resultado.id),
                    &resultado.status,
                );
                control.elemento_terminado(resultado);
            }
            // Segunda capa: retirar las redes solo con todos
            // parados, sin forzado y parcial dicho por capas.
            let mut retiradas = 0usize;
            let mut no_retiradas = 0usize;
            for red in &plan.networks_to_remove {
                let pendiente = ElementoTrabajo::pendiente(&red.id, &red.unit);
                let mut resultado = pendiente.clone();
                if algo_vivo {
                    resultado.status = "skipped".to_owned();
                    resultado.code = Some("not_removed_service_alive".to_owned());
                    resultado.message =
                        Some("no se retiró: un servicio de la tarjeta quedó vivo".to_owned());
                    no_retiradas += 1;
                    publicar_linea(
                        &estado,
                        &control,
                        &tarjeta,
                        &unidades,
                        Some(&red.id),
                        &format!("la red {} no se retiró: algo quedó vivo", red.id),
                    );
                } else if !red.present {
                    resultado.status = "ok".to_owned();
                    resultado.message = Some("la red ya no existía".to_owned());
                    retiradas += 1;
                    publicar_linea(
                        &estado,
                        &control,
                        &tarjeta,
                        &unidades,
                        Some(&red.id),
                        &format!("la red {} ya no existía", red.id),
                    );
                } else {
                    control.elemento_en_curso(&pendiente);
                    publicar_linea(
                        &estado,
                        &control,
                        &tarjeta,
                        &unidades,
                        Some(&red.id),
                        &format!("retirando la red {} ({})", red.id, red.name),
                    );
                    match estado
                        .borrado_podman
                        .borrar_objeto(ClaseObjeto::Red, &red.name)
                        .await
                    {
                        Ok(ObjetoBorrado::Borrado) => {
                            resultado.status = "ok".to_owned();
                            retiradas += 1;
                            publicar_linea(
                                &estado,
                                &control,
                                &tarjeta,
                                &unidades,
                                Some(&red.id),
                                &format!(
                                    "red {} retirada; vuelve sola al arrancar la tarjeta",
                                    red.id
                                ),
                            );
                        }
                        Ok(ObjetoBorrado::YaAusente) => {
                            resultado.status = "ok".to_owned();
                            resultado.message = Some("la red ya no existía".to_owned());
                            retiradas += 1;
                            publicar_linea(
                                &estado,
                                &control,
                                &tarjeta,
                                &unidades,
                                Some(&red.id),
                                &format!("la red {} ya no existía", red.id),
                            );
                        }
                        Err(PodmanError::Rechazado { mensaje }) => {
                            resultado.status = "error".to_owned();
                            resultado.code = Some("network_removal_refused".to_owned());
                            resultado.message = Some(mensaje.clone());
                            no_retiradas += 1;
                            publicar_linea(
                                &estado,
                                &control,
                                &tarjeta,
                                &unidades,
                                Some(&red.id),
                                &format!(
                                    "Podman se negó a retirar la red {} sin forzar: {mensaje}",
                                    red.id
                                ),
                            );
                        }
                        Err(_) => {
                            resultado.status = "error".to_owned();
                            resultado.code = Some("podman_unavailable".to_owned());
                            resultado.message =
                                Some("la API de Podman no respondió al retirar la red".to_owned());
                            no_retiradas += 1;
                            publicar_linea(
                                &estado,
                                &control,
                                &tarjeta,
                                &unidades,
                                Some(&red.id),
                                &format!(
                                    "la red {} no se pudo retirar: Podman no respondió",
                                    red.id
                                ),
                            );
                        }
                    }
                }
                registrar_accion(
                    identidad_del_trabajo.as_ref(),
                    "down",
                    &format!("{tarjeta}/{}", resultado.id),
                    &resultado.status,
                );
                control.elemento_terminado(resultado);
            }

            publicar_linea(
                &estado,
                &control,
                &tarjeta,
                &unidades,
                None,
                &if algo_vivo {
                    format!(
                        "Down de {} quedó a medias: algo quedó vivo y ninguna red se retiró",
                        plan.target_name
                    )
                } else if no_retiradas > 0 {
                    format!(
                        "Down de {} quedó a medias: contenedores parados, \
                         {retiradas} red(es) retirada(s) y {no_retiradas} sin retirar",
                        plan.target_name
                    )
                } else {
                    format!(
                        "Down de {} hecho: contenedores parados y red propia retirada; \
                         volúmenes, imágenes y archivos conservados",
                        plan.target_name
                    )
                },
            );
            avisar_modelo(&estado);
        })
    });
    registrar_accion(identidad.as_ref(), "down", &id, "accepted");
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
    use crate::podman::{ClaseObjeto, ContenedorReal, Inventario, RedReal, VolumenReal};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus,
    };
    use crate::test_support::{
        Entorno, cookie_de_sesion_con_auth_time_hace, entorno_con_borrado,
        entorno_oidc_con_borrado, peticion_json, peticion_json_con_cookie,
    };

    /// Una unidad generada desde su archivo, activa o inactiva.
    fn unidad(nombre: &str, archivo: &str, activa: bool) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(nombre).expect("nombre válido"),
            active_state: if activa {
                ActiveState::Active
            } else {
                ActiveState::Inactive
            },
            sub_state: if activa { "running" } else { "dead" }.to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(archivo),
        }
    }

    /// Un contenedor en marcha con su nombre systemd.
    fn contenedor(nombre: &str) -> ContenedorReal {
        ContenedorReal {
            id: format!("id-{nombre}"),
            nombre: nombre.to_owned(),
            estado: "running".to_owned(),
            ..ContenedorReal::default()
        }
    }

    /// Escribe un archivo en la raíz del entorno.
    fn escribir(entorno: &Entorno, nombre: &str, contenido: &str) {
        std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
    }

    /// La casa base: tarjeta web con dos servicios, red propia y
    /// volumen, todo en marcha.
    async fn casa() -> (Entorno, Arc<FakeSystemd>, Arc<FakeBorrado>) {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", true),
            unidad("app-network.service", "app.network", true),
            unidad("datos-volume.service", "datos.volume", true),
        ]));
        let inventario = Inventario {
            contenedores: vec![contenedor("systemd-web"), contenedor("systemd-db")],
            volumenes: vec![VolumenReal {
                nombre: "systemd-datos".to_owned(),
                ..VolumenReal::default()
            }],
            redes: vec![RedReal {
                id: Some("red-1".to_owned()),
                nombre: "systemd-app".to_owned(),
                ..RedReal::default()
            }],
            ..Inventario::default()
        };
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(inventario)),
            borrador.clone(),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\nNetwork=app.network\nVolume=datos.volume:/data\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nLabel=podpot.stack=web\nNetwork=app.network\n",
        );
        escribir(&entorno, "app.network", "[Network]\n");
        escribir(&entorno, "datos.volume", "[Volume]\n");
        (entorno, systemd, borrador)
    }

    /// Pide el plan de Down de una tarjeta.
    async fn plan(entorno: &Entorno, tarjeta: &str) -> (StatusCode, Value) {
        peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/model/cards/{tarjeta}/down/plan"),
            json!({}),
        )
        .await
    }

    /// El cuerpo confirmado que sale de un plan enseñado.
    fn confirmado(plan: &Value) -> Value {
        let claves = |lista: &Value, campo: &str| -> Vec<Value> {
            lista
                .as_array()
                .expect("lista del plan")
                .iter()
                .map(|elemento| {
                    elemento[campo]
                        .as_str()
                        .or_else(|| elemento["name"].as_str())
                        .map(|valor| json!(valor))
                        .expect("clave del plan")
                })
                .collect()
        };
        json!({
            "services": claves(&plan["services"], "service_id"),
            "networks_to_remove": claves(&plan["networks_to_remove"], "id"),
            "networks_preserved": claves(&plan["networks_preserved"], "id"),
            "preserved": claves(&plan["preserved"], "id"),
        })
    }

    /// Ejecuta el Down confirmado y espera el trabajo por condición.
    async fn ejecutar_y_esperar(entorno: &Entorno, tarjeta: &str, plan: &Value) -> Value {
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/model/cards/{tarjeta}/down"),
            confirmado(plan),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert_eq!(cuerpo["data"]["kind"], "down", "{cuerpo}");
        let id = cuerpo["data"]["id"].as_str().expect("id").to_owned();
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let trabajo = entorno.state().trabajos.obtener(&id).expect("está");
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

    /// Down para la tarjeta, retira solo su red y conserva
    /// volumen, imágenes y archivos, con la lista exacta antes.
    #[tokio::test]
    async fn down_retira_la_red_propia_y_conserva_lo_demas() {
        let (entorno, systemd, borrador) = casa().await;

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["services"].as_array().map(Vec::len), Some(2));
        assert_eq!(plan["networks_to_remove"][0]["id"], "app.network");
        assert_eq!(plan["networks_to_remove"][0]["present"], true);
        assert_eq!(plan["networks_preserved"].as_array().map(Vec::len), Some(0));
        let conservados: Vec<&str> = plan["preserved"]
            .as_array()
            .expect("conservados")
            .iter()
            .filter_map(|c| c["id"].as_str())
            .collect();
        assert_eq!(conservados, ["datos.volume", "nginx", "postgres"]);
        assert!(
            plan["preserved_files"]
                .as_array()
                .expect("archivos")
                .iter()
                .any(|f| f == "app.network"),
            "el archivo de la red se conserva: {plan}"
        );

        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(cuerpo["data"]["state"], "completed", "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert!(
            cuerpo["data"]["elements"]
                .as_array()
                .expect("elementos")
                .iter()
                .all(|e| e["status"] == "ok"),
            "{cuerpo}"
        );
        assert_eq!(
            borrador.pedidos(),
            [(ClaseObjeto::Red, "red-1".to_owned())],
            "solo la red real se retiró"
        );
        let paradas = systemd.acciones_ejecutadas();
        assert_eq!(paradas.len(), 2, "{paradas:?}");
        assert!(
            paradas
                .iter()
                .all(|(_, accion)| *accion == UnitAction::Stop),
            "{paradas:?}"
        );
        for archivo in [
            "web.container",
            "db.container",
            "app.network",
            "datos.volume",
        ] {
            assert!(
                entorno.quadlet_dir().join(archivo).exists(),
                "{archivo} se conserva"
            );
        }
    }

    /// Una red compartida se respeta y el plan dice con quién.
    #[tokio::test]
    async fn la_red_compartida_se_respeta_diciendo_con_quien() {
        let (entorno, systemd, borrador) = casa().await;
        escribir(
            &entorno,
            "solo.container",
            "[Container]\nImage=redis\nLabel=podpot.stack=otra\nNetwork=app.network\n",
        );
        let _ = systemd;

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(
            plan["networks_to_remove"].as_array().map(Vec::len),
            Some(0),
            "{plan}"
        );
        assert_eq!(plan["networks_preserved"][0]["id"], "app.network");
        assert_eq!(plan["networks_preserved"][0]["code"], "shared_network");
        assert_eq!(plan["networks_preserved"][0]["shared_with"][0], "otra");

        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert!(borrador.pedidos().is_empty(), "la compartida no se tocó");
    }

    /// La red externa sin archivo y la de sistema se respetan.
    #[tokio::test]
    async fn la_red_externa_y_la_de_sistema_se_respetan() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            true,
        )]));
        let inventario = Inventario {
            contenedores: vec![contenedor("systemd-web")],
            redes: vec![RedReal {
                id: Some("red-externa".to_owned()),
                nombre: "externa".to_owned(),
                ..RedReal::default()
            }],
            ..Inventario::default()
        };
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            systemd,
            Arc::new(FakeInventario::con(inventario)),
            borrador.clone(),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\nNetwork=host\nNetwork=externa\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(
            plan["networks_to_remove"].as_array().map(Vec::len),
            Some(0),
            "{plan}"
        );
        let codigos: Vec<&str> = plan["networks_preserved"]
            .as_array()
            .expect("respetadas")
            .iter()
            .filter_map(|r| r["code"].as_str())
            .collect();
        assert_eq!(codigos, ["external_network", "system_network"], "{plan}");

        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert!(borrador.pedidos().is_empty());
    }

    /// Si un servicio no para, no se retira ninguna red y el
    /// parcial lista qué quedó vivo.
    #[tokio::test]
    async fn si_un_servicio_no_para_no_se_retira_la_red() {
        let (entorno, systemd, borrador) = casa().await;
        systemd.fallar_al_accionar("web.service");

        let (_, cuerpo) = plan(&entorno, "label%3Aweb").await;
        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(cuerpo["data"]["outcome"], "partial", "{cuerpo}");
        let elementos = cuerpo["data"]["elements"].as_array().expect("elementos");
        let web = elementos
            .iter()
            .find(|e| e["id"] == "web.container")
            .expect("web");
        assert_eq!(web["status"], "error", "{cuerpo}");
        let red = elementos
            .iter()
            .find(|e| e["id"] == "app.network")
            .expect("red");
        assert_eq!(red["status"], "skipped", "{cuerpo}");
        assert_eq!(red["code"], "not_removed_service_alive", "{cuerpo}");
        assert!(borrador.pedidos().is_empty(), "ninguna red se retiró");
    }

    /// Si Podman se niega porque algo ajeno retiene la red, el
    /// resultado lo dice por capas sin forzar.
    #[tokio::test]
    async fn la_negativa_de_podman_se_dice_por_capas() {
        let (entorno, _systemd, borrador) = casa().await;
        borrador.rechazar("red-1");

        let (_, cuerpo) = plan(&entorno, "label%3Aweb").await;
        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(cuerpo["data"]["outcome"], "partial", "{cuerpo}");
        let red = cuerpo["data"]["elements"]
            .as_array()
            .expect("elementos")
            .iter()
            .find(|e| e["id"] == "app.network")
            .expect("red")
            .clone();
        assert_eq!(red["status"], "error", "{cuerpo}");
        assert_eq!(red["code"], "network_removal_refused", "{cuerpo}");
        assert!(
            red["message"].as_str().expect("motivo").contains("en uso"),
            "{red}"
        );
    }

    /// La membresía que cambia desde el plan bloquea sin ejecutar.
    #[tokio::test]
    async fn el_plan_cambiado_bloquea_sin_ejecutar() {
        let (entorno, systemd, borrador) = casa().await;
        let (_, cuerpo) = plan(&entorno, "label%3Aweb").await;
        let plan = cuerpo["data"].clone();
        escribir(
            &entorno,
            "cache.container",
            "[Container]\nImage=redis\nLabel=podpot.stack=web\nNetwork=app.network\n",
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/down",
            confirmado(&plan),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "down_plan_changed", "{cuerpo}");
        assert!(systemd.acciones_ejecutadas().is_empty());
        assert!(borrador.pedidos().is_empty());
    }

    /// La tarjeta ya parada sigue retirando su red sin accionar
    /// unidades que ya estaban paradas.
    #[tokio::test]
    async fn la_tarjeta_ya_parada_retira_su_red() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", false),
            unidad("app-network.service", "app.network", false),
        ]));
        let inventario = Inventario {
            redes: vec![RedReal {
                id: Some("red-1".to_owned()),
                nombre: "systemd-app".to_owned(),
                ..RedReal::default()
            }],
            ..Inventario::default()
        };
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(inventario)),
            borrador.clone(),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\nNetwork=app.network\n",
        );
        escribir(&entorno, "app.network", "[Network]\n");

        let (_, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(cuerpo["data"]["services"][0]["running"], false, "{cuerpo}");
        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert!(systemd.acciones_ejecutadas().is_empty());
        assert_eq!(borrador.pedidos(), [(ClaseObjeto::Red, "red-1".to_owned())]);
    }

    /// La tarjeta propia no ofrece Down ejecutable.
    #[tokio::test]
    async fn la_tarjeta_propia_no_se_baja() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "podpot.service",
            "podpot.container",
            true,
        )]));
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            systemd,
            Arc::new(FakeInventario::con(Inventario::default())),
            borrador,
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(&entorno, "podpot.container", "[Container]\nImage=podpot\n");

        let (status, cuerpo) = plan(&entorno, "own%3Apodpot.container").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], false, "{cuerpo}");
        assert_eq!(cuerpo["data"]["blockers"][0]["code"], "protected_unit");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/own%3Apodpot.container/down",
            confirmado(&cuerpo["data"]),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "protected_unit", "{cuerpo}");
    }

    /// Reautenticación reciente también en el plan, siempre.
    #[tokio::test]
    async fn la_reautenticacion_se_pide_tambien_en_el_plan() {
        let (entorno_base, systemd, borrador) = casa().await;
        drop(entorno_base);
        let entorno = entorno_oidc_con_borrado(
            systemd,
            Arc::new(FakeInventario::con(Inventario::default())),
            borrador,
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );

        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/down/plan",
            &vieja,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required", "{cuerpo}");

        let reciente = cookie_de_sesion_con_auth_time_hace(60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/down/plan",
            &reciente,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
    }

    /// Una tarjeta desconocida contesta `404` sin plan.
    #[tokio::test]
    async fn la_tarjeta_desconocida_da_404() {
        let (entorno, _systemd, _borrador) = casa().await;
        let (status, cuerpo) = plan(&entorno, "label%3Anope").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
    }
}

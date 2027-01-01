//! Las rutas del borrado por capas.
//!
//! `POST /api/v1/editor/cards/{id}/delete/plan` y `.../delete` para
//! la tarjeta, `POST /api/v1/editor/entities/{file}/delete/plan` y
//! `.../delete` para servicio y recurso. Plan y ejecución se
//! resuelven contra el modelo reconstruido: la API no acepta una
//! lista libre de archivos ni un nombre libre de objeto real.
//!
//! El orden de capas es el contrato: preflight entero, parar los
//! contenedores en marcha con el Stop existente, copias previas de
//! todos los archivos, borrar los archivos, una sola recarga y, solo
//! con casilla expresa, borrar el objeto real por el puerto de
//! Podman sin forzado. El borrado normal conserva volúmenes, redes
//! e imágenes. Down vive en su propio módulo y reutiliza de aquí el
//! grafo de uso y el objeto real; el borrado no retira redes
//! de tarjeta.
//!
//! Reautenticación delicada también en el plan: enseña archivos,
//! unidades y objetos reales y es la antesala de la acción. Cada
//! capa se registra en el journal con actor, objetivo y resultado,
//! nunca con contenido.

use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::editor::{ArchivoDelPlan, EditorError, GuardadoSeguro, UsoQueBloquea};
use crate::error::AppError;
use crate::modelo::{self, InstantaneaModelo, Recurso, Servicio};
use crate::podman::{ClaseObjeto, ObjetoBorrado, PodmanError};
use crate::state::AppState;
use crate::systemd::{UnitAction, UnitName};

/// El cuerpo de ejecutar un borrado: las huellas enseñadas y, en
/// recurso, la casilla de objeto real y el nombre escrito.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EjecutarBorrado {
    files: Vec<ArchivoDelPlan>,
    #[serde(default)]
    delete_real_object: bool,
    #[serde(default)]
    typed_name: Option<String>,
}

/// Una unidad que el plan pararía antes de borrar.
#[derive(Debug, Clone, Serialize)]
pub struct UnidadAParar {
    /// Archivo del servicio.
    pub service_id: String,
    /// Unidad que se pararía con el Stop existente.
    pub unit: String,
}

/// Un recurso que el borrado conserva, dicho como tal.
#[derive(Debug, Clone, Serialize)]
pub struct Conservado {
    /// Archivo del recurso conservado.
    pub id: String,
    /// Tipo: `volume`, `network`, `image` o `build`.
    pub kind: String,
    /// Si lo comparten varias tarjetas.
    pub shared: bool,
    /// Tarjetas que lo usan, si es compartido.
    pub shared_with: Vec<String>,
}

/// El objeto real de un recurso, resuelto contra el modelo.
#[derive(Debug, Clone, Serialize)]
pub struct ObjetoRealDelPlan {
    /// `volume`, `network` o `image`.
    pub kind: String,
    /// Nombre o id real que se borraría con la casilla.
    pub name: String,
    /// Si existe; `null` cuando la capa Podman no respondió.
    pub present: Option<bool>,
    /// Si borrarlo exige escribir su nombre exacto: el volumen.
    pub requires_typed_name: bool,
    /// Si la imagen coincide con varias y no se elige en silencio.
    pub ambiguous: bool,
}

/// Un bloqueo del preflight, con quién usa el recurso si es por uso.
#[derive(Debug, Clone, Serialize)]
pub struct BloqueoDelPlan {
    /// Código estable del bloqueo.
    pub code: String,
    /// Motivo en lenguaje llano.
    pub message: String,
    /// Archivo que bloquea, si es uno concreto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Quién usa el recurso, si el bloqueo es por referencia.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used_by: Vec<UsoQueBloquea>,
}

/// El plan exacto de un borrado, antes de tocar nada.
#[derive(Debug, Clone, Serialize)]
pub struct PlanDeBorrado {
    /// `card`, `service` o `resource`.
    pub target_type: String,
    /// Identidad: id de tarjeta o nombre de archivo.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// La lista exacta de archivos que se borrarían, con huella.
    pub files: Vec<ArchivoDelPlan>,
    /// Unidades en marcha que se pararían primero.
    pub units_to_stop: Vec<UnidadAParar>,
    /// Recursos referenciados que se conservan.
    pub preserved: Vec<Conservado>,
    /// El objeto real del recurso, si el objetivo es un recurso.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_object: Option<ObjetoRealDelPlan>,
    /// Bloqueos del preflight: con alguno, ejecutar no toca nada.
    pub blockers: Vec<BloqueoDelPlan>,
    /// Si el plan se puede ejecutar tal cual se enseña.
    pub executable: bool,
}

/// El resultado de parar un servicio dentro del borrado.
#[derive(Debug, Clone, Serialize)]
pub struct ParadaDelBorrado {
    /// Archivo del servicio.
    pub service_id: String,
    /// Unidad parada o que se intentó parar.
    pub unit: String,
    /// `stopped`, `already_stopped` o `error`.
    pub status: String,
    /// Motivo si falló.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// El resultado de un archivo dentro del borrado.
#[derive(Debug, Clone, Serialize)]
pub struct ArchivoDelBorrado {
    /// Nombre del archivo.
    pub file_name: String,
    /// `deleted`, `kept` o `error`.
    pub status: String,
    /// Copia previa creada, si se llegó a copiar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_id: Option<String>,
}

/// El resultado de la capa de objeto real.
#[derive(Debug, Clone, Serialize)]
pub struct ObjetoDelBorrado {
    /// `volume`, `network` o `image`.
    pub kind: String,
    /// Nombre o id real.
    pub name: String,
    /// `deleted`, `already_absent`, `preserved` o `error`.
    pub status: String,
    /// Motivo si Podman se negó o no se llegó a esa capa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// El resultado de ejecutar un borrado, por capas y sin resumir de
/// más: `ok` entero, `partial` si algo cambió y algo no, `failed`
/// si nada de lo pedido salió.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoBorrado {
    /// `card`, `service` o `resource`.
    pub target_type: String,
    /// Identidad del objetivo.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// `ok`, `partial` o `failed`.
    pub outcome: String,
    /// Resultado por servicio parado o intentado.
    pub stopped: Vec<ParadaDelBorrado>,
    /// Resultado por archivo.
    pub files: Vec<ArchivoDelBorrado>,
    /// Si la única recarga de systemd salió.
    pub reloaded: bool,
    /// Recursos que se conservan, como en el plan.
    pub preserved: Vec<Conservado>,
    /// La capa de objeto real, si el objetivo es un recurso.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_object: Option<ObjetoDelBorrado>,
    /// El desenlace en lenguaje llano, capa a capa.
    pub message: String,
}

/// Lo resuelto contra el modelo para planificar o ejecutar.
struct Resolucion {
    target_type: &'static str,
    target_id: String,
    target_name: String,
    archivos: Vec<String>,
    servicios: Vec<Servicio>,
    conservados: Vec<Conservado>,
    objeto: Option<ObjetoRealDelPlan>,
    bloqueos: Vec<BloqueoDelPlan>,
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

/// Quién borra, para el manifiesto y el registro.
fn actor(identidad: Option<&Extension<SessionIdentity>>) -> &str {
    identidad
        .map(|Extension(i)| i.sub.as_str())
        .unwrap_or("sin-sesion")
}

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
fn cuerpo<T: for<'de> Deserialize<'de>>(bytes: &[u8], que: &str) -> Result<T, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo del borrado rechazado");
        AppError::BadRequest(format!("el cuerpo no es {que} válido"))
    })
}

/// Reconstruye la instantánea contra la que se resuelve el borrado.
async fn instantanea(state: &AppState) -> InstantaneaModelo {
    modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await
}

/// Quién usa un recurso según el grafo, incluidas referencias por
/// nombre crudo, dependencias de unidad y recursos que lo nombran.
///
/// Las referencias de sistema de archivos no cuentan: que un
/// servicio monte como configuración la ruta del archivo de un
/// recurso no es usar el recurso. Todo lo demás que apunte a él
/// bloquea, también desde la tarjeta propia.
pub(crate) fn quien_usa(instantanea: &InstantaneaModelo, recurso_id: &str) -> Vec<UsoQueBloquea> {
    let mut usos: Vec<UsoQueBloquea> = Vec::new();
    let mut anadir = |uso: UsoQueBloquea| {
        if !usos.contains(&uso) {
            usos.push(uso);
        }
    };
    for servicio in &instantanea.services {
        for referencia in &servicio.references {
            if referencia.target_id.as_deref() == Some(recurso_id)
                && referencia.kind != "filesystem"
            {
                anadir(UsoQueBloquea {
                    entity_id: servicio.id.clone(),
                    card_name: Some(servicio.card_name.clone()),
                    by_name: referencia.by_name,
                });
            }
        }
    }
    for recurso in &instantanea.resources {
        if recurso.id == recurso_id {
            continue;
        }
        for referencia in &recurso.references {
            if referencia.target_id.as_deref() == Some(recurso_id)
                && referencia.kind != "filesystem"
            {
                anadir(UsoQueBloquea {
                    entity_id: recurso.id.clone(),
                    card_name: None,
                    by_name: referencia.by_name,
                });
            }
        }
    }
    usos
}

/// Los recursos que unos servicios referencian y el borrado conserva.
fn conservados_de(instantanea: &InstantaneaModelo, servicios: &[Servicio]) -> Vec<Conservado> {
    let mut ids: Vec<String> = Vec::new();
    for servicio in servicios {
        for referencia in &servicio.references {
            if referencia.kind == "filesystem" {
                continue;
            }
            if let Some(destino) = &referencia.target_id
                && instantanea.resources.iter().any(|r| &r.id == destino)
                && !ids.contains(destino)
            {
                ids.push(destino.clone());
            }
        }
    }
    ids.sort();
    ids.iter()
        .filter_map(|id| instantanea.resources.iter().find(|r| &r.id == id))
        .map(|recurso| Conservado {
            id: recurso.id.clone(),
            kind: recurso.kind.clone(),
            shared: recurso.shared,
            shared_with: recurso.shared_with.clone(),
        })
        .collect()
}

/// Si una unidad está en un estado que exige Stop antes de borrar.
pub(crate) fn exige_parada(servicio: &Servicio) -> bool {
    matches!(
        servicio.systemd.active_state.as_deref(),
        Some("active" | "activating" | "deactivating" | "reloading")
    )
}

/// Bloqueos de un servicio que se quiere borrar.
///
/// Un archivo inválido puede borrarse —a veces es la salida—, pero
/// no se para a ciegas: si algo corre y su unidad no está cargada
/// desde este archivo, o el contenedor vive con la unidad fallida o
/// parada, el preflight bloquea y lo dice. Sin capa systemd no se
/// sabe si corre: tampoco se borra a ciegas.
fn bloqueos_de_servicio(state: &AppState, servicio: &Servicio) -> Vec<BloqueoDelPlan> {
    let mut bloqueos = Vec::new();
    if servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id) {
        bloqueos.push(BloqueoDelPlan {
            code: "protected_unit".to_owned(),
            message: "esta es la unidad de podpot y no se puede borrar desde el panel".to_owned(),
            file_name: Some(servicio.id.clone()),
            used_by: Vec::new(),
        });
        return bloqueos;
    }
    if servicio
        .discrepancies
        .iter()
        .any(|d| d.code == "name_conflict")
    {
        bloqueos.push(BloqueoDelPlan {
            code: "name_conflict".to_owned(),
            message: format!(
                "el contenedor de {} está en conflicto de nombre: resuélvelo antes de borrar",
                servicio.id
            ),
            file_name: Some(servicio.id.clone()),
            used_by: Vec::new(),
        });
    }
    match servicio.systemd.loaded {
        None => bloqueos.push(BloqueoDelPlan {
            code: "layer_unavailable".to_owned(),
            message: "la capa systemd no respondió: no se borra sin saber si corre".to_owned(),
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
                         resuélvelo antes de borrar",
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

/// El objeto real de un recurso, por el nombre o id del modelo.
pub(crate) fn objeto_de(recurso: &Recurso) -> ObjetoRealDelPlan {
    let (kind, name, requires_typed_name) = match recurso.kind.as_str() {
        "volume" => (
            "volume",
            recurso
                .podman
                .name
                .clone()
                .or_else(|| recurso.podman.expected_name.clone())
                .unwrap_or_else(|| recurso.name.clone()),
            true,
        ),
        "network" => (
            "network",
            recurso
                .podman
                .id
                .clone()
                .or_else(|| recurso.podman.name.clone())
                .or_else(|| recurso.podman.expected_name.clone())
                .unwrap_or_else(|| recurso.name.clone()),
            false,
        ),
        _ => (
            "image",
            recurso
                .podman
                .id
                .clone()
                .or_else(|| recurso.podman.name.clone())
                .or_else(|| recurso.image.clone())
                .or_else(|| recurso.podman.expected_name.clone())
                .unwrap_or_else(|| recurso.name.clone()),
            false,
        ),
    };
    ObjetoRealDelPlan {
        kind: kind.to_owned(),
        name,
        present: recurso.podman.present,
        requires_typed_name,
        ambiguous: recurso
            .discrepancies
            .iter()
            .any(|d| d.code == "ambiguous_reference"),
    }
}

/// Resuelve una tarjeta contra el modelo para borrarla.
async fn resolver_tarjeta(state: &AppState, card_id: &str) -> Result<Resolucion, AppError> {
    let instantanea = instantanea(state).await;
    let tarjeta = instantanea
        .cards
        .iter()
        .find(|tarjeta| tarjeta.id == card_id)
        .ok_or_else(|| AppError::NotFound(format!("la tarjeta `{card_id}` no existe")))?
        .clone();
    let servicios: Vec<Servicio> = tarjeta
        .service_ids
        .iter()
        .filter_map(|id| instantanea.services.iter().find(|s| &s.id == id).cloned())
        .collect();
    let mut bloqueos = Vec::new();
    if tarjeta.protected
        || servicios
            .iter()
            .any(|s| state.identidad_actual().es_quadlet_propia(&s.id))
    {
        bloqueos.push(BloqueoDelPlan {
            code: "protected_unit".to_owned(),
            message: "la tarjeta de podpot no se borra desde el panel".to_owned(),
            file_name: None,
            used_by: Vec::new(),
        });
    }
    for servicio in &servicios {
        bloqueos.extend(bloqueos_de_servicio(state, servicio));
    }
    Ok(Resolucion {
        target_type: "card",
        target_id: tarjeta.id.clone(),
        target_name: tarjeta.name.clone(),
        archivos: tarjeta.service_ids.clone(),
        conservados: conservados_de(&instantanea, &servicios),
        servicios,
        objeto: None,
        bloqueos,
    })
}

/// Resuelve un servicio o un recurso contra el modelo para borrarlo.
async fn resolver_entidad(state: &AppState, file_name: &str) -> Result<Resolucion, AppError> {
    let instantanea = instantanea(state).await;
    if let Some(servicio) = instantanea
        .services
        .iter()
        .find(|servicio| servicio.id == file_name)
        .cloned()
    {
        let bloqueos = bloqueos_de_servicio(state, &servicio);
        return Ok(Resolucion {
            target_type: "service",
            target_id: servicio.id.clone(),
            target_name: servicio.id.clone(),
            archivos: vec![servicio.id.clone()],
            conservados: conservados_de(&instantanea, std::slice::from_ref(&servicio)),
            servicios: vec![servicio],
            objeto: None,
            bloqueos,
        });
    }
    if let Some(recurso) = instantanea
        .resources
        .iter()
        .find(|recurso| recurso.id == file_name)
        .cloned()
    {
        let mut bloqueos = Vec::new();
        let usos = quien_usa(&instantanea, &recurso.id);
        if !usos.is_empty() {
            let quien: Vec<String> = usos
                .iter()
                .map(|uso| match &uso.card_name {
                    Some(tarjeta) => format!("{} ({tarjeta})", uso.entity_id),
                    None => uso.entity_id.clone(),
                })
                .collect();
            bloqueos.push(BloqueoDelPlan {
                code: "resource_in_use".to_owned(),
                message: format!(
                    "{} está referenciado por {}: quita la referencia editando y luego bórralo",
                    recurso.id,
                    quien.join(", ")
                ),
                file_name: Some(recurso.id.clone()),
                used_by: usos,
            });
        }
        // Lo que el recurso referencia se conserva: borrar su archivo
        // no se lleva los archivos ni objetos de al lado.
        let mut conservados: Vec<Conservado> = Vec::new();
        for referencia in &recurso.references {
            if referencia.kind == "filesystem" {
                continue;
            }
            if let Some(destino) = &referencia.target_id
                && let Some(otro) = instantanea.resources.iter().find(|r| &r.id == destino)
                && !conservados.iter().any(|c| &c.id == destino)
            {
                conservados.push(Conservado {
                    id: otro.id.clone(),
                    kind: otro.kind.clone(),
                    shared: otro.shared,
                    shared_with: otro.shared_with.clone(),
                });
            }
        }
        return Ok(Resolucion {
            target_type: "resource",
            target_id: recurso.id.clone(),
            target_name: recurso.id.clone(),
            archivos: vec![recurso.id.clone()],
            conservados,
            servicios: Vec::new(),
            objeto: Some(objeto_de(&recurso)),
            bloqueos,
        });
    }
    Err(AppError::NotFound(format!(
        "`{file_name}` no es un servicio ni un recurso descubierto"
    )))
}

/// Compone el plan enseñado: huellas del disco y bloqueos del modelo.
///
/// Si las huellas no se pueden leer —archivo que ya no está, no
/// regular, copia imposible— el plan lo dice como bloqueo con la
/// lista de archivos sin huella vacía, para que la confirmación
/// enseñe el motivo en vez de un error pelado.
async fn componer_plan(state: &AppState, resolucion: &Resolucion) -> PlanDeBorrado {
    let mut bloqueos = resolucion.bloqueos.clone();
    let files = match pipeline(state).huellas_borrado(&resolucion.archivos).await {
        Ok(files) => files,
        Err(error) => {
            bloqueos.push(bloqueo_de_error(&error));
            Vec::new()
        }
    };
    PlanDeBorrado {
        target_type: resolucion.target_type.to_owned(),
        target_id: resolucion.target_id.clone(),
        target_name: resolucion.target_name.clone(),
        files,
        units_to_stop: resolucion
            .servicios
            .iter()
            .filter(|servicio| exige_parada(servicio))
            .map(|servicio| UnidadAParar {
                service_id: servicio.id.clone(),
                unit: servicio.systemd.expected_unit.clone(),
            })
            .collect(),
        preserved: resolucion.conservados.clone(),
        real_object: resolucion.objeto.clone(),
        executable: bloqueos.is_empty(),
        blockers: bloqueos,
    }
}

/// Un error del pipeline como bloqueo enseñable del plan.
fn bloqueo_de_error(error: &EditorError) -> BloqueoDelPlan {
    match error {
        EditorError::BloqueoBorrado {
            file_name,
            motivo,
            usados,
        } => BloqueoDelPlan {
            code: "delete_blocked".to_owned(),
            message: motivo.clone(),
            file_name: file_name.clone(),
            used_by: usados.clone(),
        },
        EditorError::CopiaImposible { motivo } => BloqueoDelPlan {
            code: "backup_unavailable".to_owned(),
            message: motivo.clone(),
            file_name: None,
            used_by: Vec::new(),
        },
        EditorError::NoEsArchivoRegular { file_name } => BloqueoDelPlan {
            code: "not_a_regular_file".to_owned(),
            message: format!("{file_name} no es un archivo regular en la raíz de Quadlets"),
            file_name: Some(file_name.clone()),
            used_by: Vec::new(),
        },
        otro => BloqueoDelPlan {
            code: "delete_blocked".to_owned(),
            message: otro.to_string(),
            file_name: None,
            used_by: Vec::new(),
        },
    }
}

/// El objetivo que se registra: tipo, identidad y archivos.
fn objetivo(resolucion: &Resolucion) -> String {
    format!(
        "{}:{} archivos={}",
        resolucion.target_type,
        resolucion.target_id,
        resolucion.archivos.join(",")
    )
}

/// Ejecuta el borrado enseñado, capa a capa.
///
/// Preflight entero antes de tocar nada: bloqueos del modelo,
/// membresía y huellas del plan, casilla y nombre de volumen. Con
/// bloqueo, error y nada tocado. Sin bloqueo, cada capa deja su
/// resultado y el parcial se dice parcial en la respuesta.
async fn ejecutar(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    resolucion: &Resolucion,
    peticion: &EjecutarBorrado,
) -> Result<ResultadoBorrado, AppError> {
    // Preflight: bloqueos del modelo.
    if let Some(bloqueo) = resolucion.bloqueos.first() {
        if bloqueo.code == "protected_unit" {
            return Err(AppError::ProtectedUnit(bloqueo.message.clone()));
        }
        return Err(EditorError::BloqueoBorrado {
            file_name: bloqueo.file_name.clone(),
            motivo: bloqueo.message.clone(),
            usados: bloqueo.used_by.clone(),
        }
        .into());
    }

    // Preflight: la lista ejecutada es la confirmada.
    let del_plan: Vec<&str> = peticion
        .files
        .iter()
        .map(|archivo| archivo.file_name.as_str())
        .collect();
    let actuales: Vec<&str> = resolucion.archivos.iter().map(String::as_str).collect();
    if del_plan != actuales {
        return Err(EditorError::BloqueoBorrado {
            file_name: None,
            motivo: "el objetivo cambió desde el plan: vuelve a pedir el plan".to_owned(),
            usados: Vec::new(),
        }
        .into());
    }

    // Preflight: casilla y nombre escrito.
    let objeto = resolucion.objeto.clone();
    if peticion.delete_real_object {
        let Some(objeto) = &objeto else {
            return Err(AppError::BadRequest(
                "solo un recurso tiene objeto real que borrar".to_owned(),
            ));
        };
        if objeto.ambiguous {
            return Err(EditorError::BloqueoBorrado {
                file_name: Some(resolucion.target_id.clone()),
                motivo: format!(
                    "la imagen de {} coincide con varias del inventario: \
                     resuelve cuál es antes de borrar el objeto real",
                    resolucion.target_id
                ),
                usados: Vec::new(),
            }
            .into());
        }
        if objeto.present.is_none() {
            return Err(EditorError::BloqueoBorrado {
                file_name: Some(resolucion.target_id.clone()),
                motivo: "la capa Podman no respondió: no se borra el objeto real a ciegas"
                    .to_owned(),
                usados: Vec::new(),
            }
            .into());
        }
        if objeto.requires_typed_name
            && peticion.typed_name.as_deref() != Some(objeto.name.as_str())
        {
            return Err(EditorError::BloqueoBorrado {
                file_name: Some(resolucion.target_id.clone()),
                motivo: format!(
                    "para borrar el volumen real hay que escribir su nombre exacto: {}",
                    objeto.name
                ),
                usados: Vec::new(),
            }
            .into());
        }
    }

    // Preflight de huellas y copia posible, sin tocar nada: el plan
    // de huellas se relee y tiene que casar con lo enseñado.
    let huellas = pipeline(state)
        .huellas_borrado(&resolucion.archivos)
        .await?;
    for (ensenada, actual) in peticion.files.iter().zip(&huellas) {
        if !ensenada.fingerprint.coincide_con(&actual.fingerprint) {
            return Err(EditorError::ConflictoConjunto {
                file_name: actual.file_name.clone(),
                motivo: "el archivo cambió en disco desde el plan".to_owned(),
                huella: Box::new(actual.fingerprint.clone()),
            }
            .into());
        }
    }

    let actor_id = identidad.map(|Extension(i)| i);
    let base = |outcome: &str,
                stopped: Vec<ParadaDelBorrado>,
                files: Vec<ArchivoDelBorrado>,
                reloaded: bool,
                real_object: Option<ObjetoDelBorrado>,
                message: String| ResultadoBorrado {
        target_type: resolucion.target_type.to_owned(),
        target_id: resolucion.target_id.clone(),
        target_name: resolucion.target_name.clone(),
        outcome: outcome.to_owned(),
        stopped,
        files,
        reloaded,
        preserved: resolucion.conservados.clone(),
        real_object,
        message,
    };
    let archivos_quedan = |copias: &[(String, String)]| -> Vec<ArchivoDelBorrado> {
        resolucion
            .archivos
            .iter()
            .map(|file_name| ArchivoDelBorrado {
                file_name: file_name.clone(),
                status: "kept".to_owned(),
                backup_id: copias
                    .iter()
                    .find(|(nombre, _)| nombre == file_name)
                    .map(|(_, copia)| copia.clone()),
            })
            .collect()
    };
    let objeto_para_conservar = objeto.clone();
    let objeto_conservado = move |message: Option<String>| -> Option<ObjetoDelBorrado> {
        objeto_para_conservar
            .as_ref()
            .map(|objeto| ObjetoDelBorrado {
                kind: objeto.kind.clone(),
                name: objeto.name.clone(),
                status: "preserved".to_owned(),
                message,
            })
    };

    // Capa de parada: Stop existente, resultado por servicio. Si un
    // Stop falla no se borra ningún archivo y el parcial se dice.
    let mut paradas: Vec<ParadaDelBorrado> = Vec::new();
    let mut parada_fallida = false;
    for servicio in &resolucion.servicios {
        if !exige_parada(servicio) {
            paradas.push(ParadaDelBorrado {
                service_id: servicio.id.clone(),
                unit: servicio.systemd.expected_unit.clone(),
                status: "already_stopped".to_owned(),
                message: None,
            });
            continue;
        }
        let resultado = match UnitName::parse(&servicio.systemd.expected_unit) {
            Ok(unidad) => state.systemd.action(&unidad, UnitAction::Stop).await,
            Err(error) => Err(error),
        };
        match resultado {
            Ok(_) => {
                registrar_accion(
                    actor_id,
                    "delete-stop",
                    &format!("{}/{}", objetivo(resolucion), servicio.id),
                    "ok",
                );
                paradas.push(ParadaDelBorrado {
                    service_id: servicio.id.clone(),
                    unit: servicio.systemd.expected_unit.clone(),
                    status: "stopped".to_owned(),
                    message: None,
                });
            }
            Err(error) => {
                parada_fallida = true;
                tracing::error!(
                    unidad = %servicio.systemd.expected_unit,
                    error = %error,
                    "el Stop del borrado falló"
                );
                registrar_accion(
                    actor_id,
                    "delete-stop",
                    &format!("{}/{}", objetivo(resolucion), servicio.id),
                    "error",
                );
                paradas.push(ParadaDelBorrado {
                    service_id: servicio.id.clone(),
                    unit: servicio.systemd.expected_unit.clone(),
                    status: "error".to_owned(),
                    message: Some(format!(
                        "no se pudo parar {}: no se borró ningún archivo",
                        servicio.systemd.expected_unit
                    )),
                });
            }
        }
    }
    if parada_fallida {
        avisar_modelo(state);
        let paradas_ok = paradas.iter().any(|p| p.status == "stopped");
        return Ok(base(
            if paradas_ok { "partial" } else { "failed" },
            paradas,
            archivos_quedan(&[]),
            false,
            objeto_conservado(None),
            "un Stop falló y no se borró ningún archivo: lo parado quedó parado y lo \
             demás sigue en marcha"
                .to_owned(),
        ));
    }

    // Capas de copia, archivo y recarga, en el pipeline.
    let resultado_archivos = pipeline(state)
        .borrar_archivos(&peticion.files, actor(identidad))
        .await;
    let (archivos, reloaded, fallo_archivos) = match resultado_archivos {
        Ok(resultado) => {
            for archivo in &resultado.files {
                registrar_accion(
                    actor_id,
                    "delete-file",
                    &format!(
                        "{}/{} copia={}",
                        objetivo(resolucion),
                        archivo.file_name,
                        archivo.backup_id
                    ),
                    "ok",
                );
            }
            registrar_accion(actor_id, "delete-reload", &objetivo(resolucion), "ok");
            (
                resultado
                    .files
                    .into_iter()
                    .map(|archivo| ArchivoDelBorrado {
                        file_name: archivo.file_name,
                        status: "deleted".to_owned(),
                        backup_id: Some(archivo.backup_id),
                    })
                    .collect::<Vec<_>>(),
                true,
                None,
            )
        }
        Err(EditorError::ParcialBorrado(parcial)) => {
            let crate::editor::ParcialDeBorrado {
                fallo,
                borrados,
                quedan,
                copias,
                recargada,
                ..
            } = *parcial;
            registrar_accion(
                actor_id,
                "delete-file",
                &format!("{}/{}", objetivo(resolucion), fallo),
                "partial",
            );
            let archivos = resolucion
                .archivos
                .iter()
                .map(|file_name| ArchivoDelBorrado {
                    file_name: file_name.clone(),
                    status: if borrados.contains(file_name) {
                        "deleted".to_owned()
                    } else if quedan.contains(file_name) {
                        "kept".to_owned()
                    } else {
                        "error".to_owned()
                    },
                    backup_id: copias
                        .iter()
                        .find(|(nombre, _)| nombre == file_name)
                        .map(|(_, copia)| copia.clone()),
                })
                .collect::<Vec<_>>();
            (
                archivos,
                recargada,
                Some(format!(
                    "borrar {fallo} falló a mitad: lo borrado quedó borrado con su copia \
                     y lo demás sigue en disco"
                )),
            )
        }
        Err(EditorError::RecargaFallidaBorrado {
            borrados, copias, ..
        }) => {
            registrar_accion(actor_id, "delete-reload", &objetivo(resolucion), "error");
            let archivos = borrados
                .iter()
                .map(|file_name| ArchivoDelBorrado {
                    file_name: file_name.clone(),
                    status: "deleted".to_owned(),
                    backup_id: copias
                        .iter()
                        .find(|(nombre, _)| nombre == file_name)
                        .map(|(_, copia)| copia.clone()),
                })
                .collect::<Vec<_>>();
            (
                archivos,
                false,
                Some(
                    "los archivos quedaron borrados con su copia pero la recarga de \
                     systemd falló"
                        .to_owned(),
                ),
            )
        }
        Err(error) => return Err(error.into()),
    };

    if let Some(mensaje) = fallo_archivos {
        avisar_modelo(state);
        return Ok(base(
            "partial",
            paradas,
            archivos,
            reloaded,
            objeto_conservado(Some(
                "el objeto real no se tocó: la capa de archivos no llegó a término".to_owned(),
            )),
            mensaje,
        ));
    }

    // Capa de objeto real: solo con casilla, después de archivo y
    // recarga, sin forzado.
    let Some(objeto) = objeto else {
        avisar_modelo(state);
        return Ok(base(
            "ok",
            paradas,
            archivos,
            reloaded,
            None,
            "contenedores parados, archivos borrados con copia previa y una recarga: \
             volúmenes, redes e imágenes se conservan"
                .to_owned(),
        ));
    };
    if !peticion.delete_real_object {
        avisar_modelo(state);
        return Ok(base(
            "ok",
            paradas,
            archivos,
            reloaded,
            objeto_conservado(None),
            "solo se borró el archivo con su copia previa: el objeto real se conserva".to_owned(),
        ));
    }

    let clase = match objeto.kind.as_str() {
        "volume" => ClaseObjeto::Volumen,
        "network" => ClaseObjeto::Red,
        _ => ClaseObjeto::Imagen,
    };
    let desenlace = state
        .borrado_podman
        .borrar_objeto(clase, &objeto.name)
        .await;
    avisar_modelo(state);
    match desenlace {
        Ok(ObjetoBorrado::Borrado) => {
            registrar_accion(
                actor_id,
                "delete-real-object",
                &format!("{} {}:{}", objetivo(resolucion), objeto.kind, objeto.name),
                "ok",
            );
            Ok(base(
                "ok",
                paradas,
                archivos,
                reloaded,
                Some(ObjetoDelBorrado {
                    kind: objeto.kind.clone(),
                    name: objeto.name.clone(),
                    status: "deleted".to_owned(),
                    message: None,
                }),
                "archivo borrado con su copia previa y objeto real borrado".to_owned(),
            ))
        }
        Ok(ObjetoBorrado::YaAusente) => {
            registrar_accion(
                actor_id,
                "delete-real-object",
                &format!("{} {}:{}", objetivo(resolucion), objeto.kind, objeto.name),
                "already-absent",
            );
            Ok(base(
                "ok",
                paradas,
                archivos,
                reloaded,
                Some(ObjetoDelBorrado {
                    kind: objeto.kind.clone(),
                    name: objeto.name.clone(),
                    status: "already_absent".to_owned(),
                    message: Some("el objeto real ya no existía".to_owned()),
                }),
                "archivo borrado con su copia previa: el objeto real ya no existía".to_owned(),
            ))
        }
        Err(error) => {
            registrar_accion(
                actor_id,
                "delete-real-object",
                &format!("{} {}:{}", objetivo(resolucion), objeto.kind, objeto.name),
                "error",
            );
            let motivo = match &error {
                PodmanError::Rechazado { mensaje } => mensaje.clone(),
                _ => {
                    tracing::error!(error = %error, "borrar el objeto real falló");
                    "la API de Podman no pudo borrar el objeto real".to_owned()
                }
            };
            Ok(base(
                "partial",
                paradas,
                archivos,
                reloaded,
                Some(ObjetoDelBorrado {
                    kind: objeto.kind.clone(),
                    name: objeto.name.clone(),
                    status: "error".to_owned(),
                    message: Some(motivo.clone()),
                }),
                format!(
                    "el archivo quedó borrado con su copia pero el objeto real sigue \
                     presente: {motivo}"
                ),
            ))
        }
    }
}

/// Pide el plan y lo registra sin contenido.
async fn plan(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    resolucion: &Resolucion,
    accion: &str,
) -> PlanDeBorrado {
    let plan = componer_plan(state, resolucion).await;
    registrar_accion(
        identidad.map(|Extension(i)| i),
        accion,
        &objetivo(resolucion),
        if plan.executable { "ok" } else { "blocked" },
    );
    plan
}

/// Ejecuta y registra el desenlace conjunto.
async fn ejecutar_y_registrar(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    resolucion: &Resolucion,
    peticion: &EjecutarBorrado,
    accion: &str,
) -> Result<ResultadoBorrado, AppError> {
    let resultado = ejecutar(state, identidad, resolucion, peticion).await;
    registrar_accion(
        identidad.map(|Extension(i)| i),
        accion,
        &objetivo(resolucion),
        match &resultado {
            Ok(resultado) => resultado.outcome.as_str(),
            Err(_) => "error",
        },
    );
    resultado
}

/// `POST /api/v1/editor/cards/{id}/delete/plan` — el plan exacto de
/// borrar una tarjeta, sin tocar nada.
pub async fn plan_borrar_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
) -> Result<(StatusCode, ApiResponse<PlanDeBorrado>), AppError> {
    guarda(identidad.as_ref(), "delete-card-plan", &id)?;
    let resolucion = resolver_tarjeta(&state, &id).await?;
    Ok((
        StatusCode::OK,
        ApiResponse::new(plan(&state, identidad.as_ref(), &resolucion, "delete-card-plan").await),
    ))
}

/// `POST /api/v1/editor/cards/{id}/delete` — ejecuta el borrado de
/// tarjeta enseñado, conservando sus recursos.
pub async fn borrar_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<ResultadoBorrado>), AppError> {
    guarda(identidad.as_ref(), "delete-card", &id)?;
    let peticion: EjecutarBorrado = cuerpo(&bytes, "una ejecución de borrado")?;
    let resolucion = resolver_tarjeta(&state, &id).await?;
    Ok((
        StatusCode::OK,
        ApiResponse::new(
            ejecutar_y_registrar(
                &state,
                identidad.as_ref(),
                &resolucion,
                &peticion,
                "delete-card",
            )
            .await?,
        ),
    ))
}

/// `POST /api/v1/editor/entities/{file}/delete/plan` — el plan exacto
/// de borrar un servicio o un recurso, sin tocar nada.
pub async fn plan_borrar_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
) -> Result<(StatusCode, ApiResponse<PlanDeBorrado>), AppError> {
    guarda(identidad.as_ref(), "delete-entity-plan", &nombre)?;
    let resolucion = resolver_entidad(&state, &nombre).await?;
    Ok((
        StatusCode::OK,
        ApiResponse::new(
            plan(
                &state,
                identidad.as_ref(),
                &resolucion,
                "delete-entity-plan",
            )
            .await,
        ),
    ))
}

/// `POST /api/v1/editor/entities/{file}/delete` — ejecuta el borrado
/// de servicio o recurso enseñado, por capas.
pub async fn borrar_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<ResultadoBorrado>), AppError> {
    guarda(identidad.as_ref(), "delete-entity", &nombre)?;
    let peticion: EjecutarBorrado = cuerpo(&bytes, "una ejecución de borrado")?;
    let resolucion = resolver_entidad(&state, &nombre).await?;
    Ok((
        StatusCode::OK,
        ApiResponse::new(
            ejecutar_y_registrar(
                &state,
                identidad.as_ref(),
                &resolucion,
                &peticion,
                "delete-entity",
            )
            .await?,
        ),
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::podman::fake::{FakeBorrado, FakeInventario};
    use crate::podman::{ClaseObjeto, ContenedorReal, Inventario, RedReal, VolumenReal};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus,
    };
    use crate::test_support::{
        cookie_de_sesion_con_auth_time_hace, entorno_con_borrado, entorno_oidc_con_borrado,
        peticion_json, peticion_json_con_cookie,
    };

    /// Una unidad generada activa desde su archivo.
    fn unidad_activa(nombre: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(nombre).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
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

    /// Pide el plan de una entidad y devuelve su `data`.
    async fn plan_entidad(
        entorno: &crate::test_support::Entorno,
        archivo: &str,
    ) -> (StatusCode, Value) {
        peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/editor/entities/{archivo}/delete/plan"),
            json!({}),
        )
        .await
    }

    /// Ejecuta el borrado de una entidad con el plan enseñado.
    async fn ejecutar_entidad(
        entorno: &crate::test_support::Entorno,
        archivo: &str,
        plan: &Value,
        extra: Value,
    ) -> (StatusCode, Value) {
        let mut cuerpo = json!({ "files": plan["files"] });
        if let (Some(destino), Some(origen)) = (cuerpo.as_object_mut(), extra.as_object()) {
            for (clave, valor) in origen {
                destino.insert(clave.clone(), valor.clone());
            }
        }
        peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/editor/entities/{archivo}/delete"),
            cuerpo,
        )
        .await
    }

    /// Servicio en marcha: para, borra archivo, recarga, conserva
    /// volumen y red y deja copia previa. Ningún objeto real se toca.
    #[tokio::test]
    async fn borrar_servicio_en_marcha_conserva_recursos() {
        let systemd = Arc::new(FakeSystemd::con([unidad_activa(
            "web.service",
            "web.container",
        )]));
        let inventario = Inventario {
            contenedores: vec![contenedor("systemd-web")],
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
        for (nombre, contenido) in [
            (
                "web.container",
                "[Container]\nImage=nginx\nLabel=podpot.stack=web\nVolume=datos.volume:/data\nNetwork=app.network\n",
            ),
            ("datos.volume", "[Volume]\n"),
            ("app.network", "[Network]\n"),
        ] {
            std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
        }

        let (status, cuerpo) = plan_entidad(&entorno, "web.container").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["units_to_stop"][0]["unit"], "web.service");
        let conservados: Vec<&str> = plan["preserved"]
            .as_array()
            .expect("conservados")
            .iter()
            .filter_map(|c| c["id"].as_str())
            .collect();
        assert_eq!(conservados, ["app.network", "datos.volume"]);

        let (status, cuerpo) = ejecutar_entidad(&entorno, "web.container", plan, json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let resultado = &cuerpo["data"];
        assert_eq!(resultado["outcome"], "ok", "{resultado}");
        assert_eq!(resultado["stopped"][0]["status"], "stopped");
        assert_eq!(resultado["files"][0]["status"], "deleted");
        assert!(resultado["files"][0]["backup_id"].is_string());
        assert_eq!(resultado["reloaded"], true);
        assert!(!entorno.quadlet_dir().join("web.container").exists());
        assert!(entorno.quadlet_dir().join("datos.volume").exists());
        assert!(entorno.quadlet_dir().join("app.network").exists());
        assert_eq!(systemd.recargas(), 1);
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("web.service".to_owned(), UnitAction::Stop)]
        );
        assert!(borrador.pedidos().is_empty(), "ningún objeto real se tocó");
        assert!(
            std::fs::read_dir(entorno.backup_dir())
                .expect("copias")
                .count()
                >= 2,
            "la copia previa y su manifiesto quedaron"
        );
    }

    /// Stop fallido: no se borra ningún archivo y el parcial se dice.
    #[tokio::test]
    async fn stop_fallido_no_borra_ningun_archivo() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad_activa("web.service", "web.container"),
            unidad_activa("db.service", "db.container"),
        ]));
        systemd.fallar_al_accionar("db.service");
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::new()),
            borrador,
            &[],
        )
        .await;
        for nombre in ["web.container", "db.container"] {
            std::fs::write(
                entorno.quadlet_dir().join(nombre),
                "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
            )
            .expect("fixture");
        }

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/cards/label%3Aweb/delete/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["executable"], true, "{plan}");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/cards/label%3Aweb/delete",
            json!({ "files": plan["files"] }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let resultado = &cuerpo["data"];
        assert_eq!(resultado["outcome"], "partial", "{resultado}");
        assert!(
            resultado["files"]
                .as_array()
                .expect("archivos")
                .iter()
                .all(|f| f["status"] == "kept"),
            "{resultado}"
        );
        assert!(entorno.quadlet_dir().join("web.container").exists());
        assert!(entorno.quadlet_dir().join("db.container").exists());
        assert_eq!(systemd.recargas(), 0, "sin borrado no hay recarga");
    }

    /// Tarjeta con red compartida: archivos fuera, red conservada y
    /// listada como compartida con la otra tarjeta.
    #[tokio::test]
    async fn borrar_tarjeta_conserva_la_red_compartida() {
        let systemd = Arc::new(FakeSystemd::new());
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            systemd,
            Arc::new(FakeInventario::new()),
            borrador.clone(),
            &[],
        )
        .await;
        for (nombre, contenido) in [
            (
                "web.container",
                "[Container]\nImage=nginx\nLabel=podpot.stack=web\nNetwork=app.network\n",
            ),
            (
                "api.container",
                "[Container]\nImage=api\nLabel=podpot.stack=api\nNetwork=app.network\n",
            ),
            ("app.network", "[Network]\n"),
        ] {
            std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
        }

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/cards/label%3Aweb/delete/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["preserved"][0]["id"], "app.network", "{plan}");
        assert_eq!(plan["preserved"][0]["shared"], true, "{plan}");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/cards/label%3Aweb/delete",
            json!({ "files": plan["files"] }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert!(!entorno.quadlet_dir().join("web.container").exists());
        assert!(entorno.quadlet_dir().join("api.container").exists());
        assert!(entorno.quadlet_dir().join("app.network").exists());
        assert!(borrador.pedidos().is_empty());
    }

    /// Recurso referenciado, también por nombre crudo: bloqueado
    /// diciendo quién lo usa, sin tocar archivo ni objeto.
    #[tokio::test]
    async fn recurso_referenciado_por_nombre_crudo_bloqueado() {
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            Arc::new(FakeSystemd::new()),
            Arc::new(FakeInventario::new()),
            borrador.clone(),
            &[],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\nVolume=systemd-datos:/data\n",
        )
        .expect("fixture");
        std::fs::write(entorno.quadlet_dir().join("datos.volume"), "[Volume]\n").expect("fixture");

        let (status, cuerpo) = plan_entidad(&entorno, "datos.volume").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["executable"], false, "{plan}");
        assert_eq!(plan["blockers"][0]["code"], "resource_in_use");
        assert_eq!(
            plan["blockers"][0]["used_by"][0]["entity_id"],
            "web.container"
        );
        assert_eq!(plan["blockers"][0]["used_by"][0]["by_name"], true);

        let (status, cuerpo) = ejecutar_entidad(&entorno, "datos.volume", &plan, json!({})).await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "delete_blocked");
        assert!(entorno.quadlet_dir().join("datos.volume").exists());
        assert!(borrador.pedidos().is_empty());
    }

    /// Recurso sin casilla: solo archivo. Con casilla y nombre
    /// escrito: archivo y volumen. Sin nombre exacto: bloqueado en
    /// servidor aunque el panel se salte la confirmación.
    #[tokio::test]
    async fn recurso_sin_casilla_solo_archivo_y_con_casilla_objeto() {
        let inventario = Inventario {
            volumenes: vec![
                VolumenReal {
                    nombre: "systemd-datos".to_owned(),
                    ..VolumenReal::default()
                },
                VolumenReal {
                    nombre: "systemd-otros".to_owned(),
                    ..VolumenReal::default()
                },
            ],
            ..Inventario::default()
        };
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            Arc::new(FakeSystemd::new()),
            Arc::new(FakeInventario::con(inventario)),
            borrador.clone(),
            &[],
        )
        .await;
        for nombre in ["datos.volume", "otros.volume"] {
            std::fs::write(entorno.quadlet_dir().join(nombre), "[Volume]\n").expect("fixture");
        }

        // Sin casilla: solo el archivo, el volumen se conserva.
        let (_, cuerpo) = plan_entidad(&entorno, "datos.volume").await;
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["real_object"]["name"], "systemd-datos", "{plan}");
        assert_eq!(plan["real_object"]["requires_typed_name"], true);
        let (status, cuerpo) = ejecutar_entidad(&entorno, "datos.volume", &plan, json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok");
        assert_eq!(cuerpo["data"]["real_object"]["status"], "preserved");
        assert!(!entorno.quadlet_dir().join("datos.volume").exists());
        assert!(borrador.pedidos().is_empty());

        // Con casilla pero sin nombre exacto: bloqueado en servidor.
        let (_, cuerpo) = plan_entidad(&entorno, "otros.volume").await;
        let plan = cuerpo["data"].clone();
        let (status, cuerpo) = ejecutar_entidad(
            &entorno,
            "otros.volume",
            &plan,
            json!({ "delete_real_object": true, "typed_name": "otros" }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "delete_blocked");
        assert!(entorno.quadlet_dir().join("otros.volume").exists());
        assert!(borrador.pedidos().is_empty());

        // Con casilla y nombre exacto: archivo y volumen.
        let (status, cuerpo) = ejecutar_entidad(
            &entorno,
            "otros.volume",
            &plan,
            json!({ "delete_real_object": true, "typed_name": "systemd-otros" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok");
        assert_eq!(cuerpo["data"]["real_object"]["status"], "deleted");
        assert!(!entorno.quadlet_dir().join("otros.volume").exists());
        assert_eq!(
            borrador.pedidos(),
            [(ClaseObjeto::Volumen, "systemd-otros".to_owned())]
        );
    }

    /// Objeto real que Podman se niega: parcial por capas, archivo
    /// fuera y objeto todavía presente, sin fingir éxito.
    #[tokio::test]
    async fn objeto_que_podman_se_niega_es_parcial() {
        let inventario = Inventario {
            redes: vec![RedReal {
                id: Some("red-1".to_owned()),
                nombre: "systemd-app".to_owned(),
                ..RedReal::default()
            }],
            ..Inventario::default()
        };
        let borrador = Arc::new(FakeBorrado::new());
        borrador.rechazar("red-1");
        let entorno = entorno_con_borrado(
            Arc::new(FakeSystemd::new()),
            Arc::new(FakeInventario::con(inventario)),
            borrador,
            &[],
        )
        .await;
        std::fs::write(entorno.quadlet_dir().join("app.network"), "[Network]\n").expect("fixture");

        let (_, cuerpo) = plan_entidad(&entorno, "app.network").await;
        let plan = cuerpo["data"].clone();
        let (status, cuerpo) = ejecutar_entidad(
            &entorno,
            "app.network",
            &plan,
            json!({ "delete_real_object": true }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let resultado = &cuerpo["data"];
        assert_eq!(resultado["outcome"], "partial", "{resultado}");
        assert_eq!(resultado["files"][0]["status"], "deleted");
        assert_eq!(resultado["real_object"]["status"], "error");
        assert!(
            resultado["message"]
                .as_str()
                .expect("mensaje")
                .contains("sigue presente"),
            "{resultado}"
        );
        assert!(!entorno.quadlet_dir().join("app.network").exists());
    }

    /// Tarjeta propia bloqueada y sin reautenticación reciente nada
    /// se para ni se borra, tampoco el plan.
    #[tokio::test]
    async fn propia_protegida_y_reauth_en_plan_y_ejecucion() {
        let systemd = Arc::new(FakeSystemd::con([unidad_activa(
            "podpot.service",
            "podpot.container",
        )]));
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_oidc_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::new()),
            borrador,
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
        .expect("fixture");
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let reciente = cookie_de_sesion_con_auth_time_hace(60);

        // Sin reauth reciente, ni el plan.
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/entities/podpot.container/delete/plan",
            &vieja,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required");

        // Con reauth, el plan enseña el bloqueo de la propia.
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/entities/podpot.container/delete/plan",
            &reciente,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["executable"], false, "{plan}");
        assert_eq!(plan["blockers"][0]["code"], "protected_unit");

        // Ejecutar salta el plan: bloqueado igual, sin parar nada.
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/editor/entities/podpot.container/delete",
            &reciente,
            json!({ "files": plan["files"] }),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "protected_unit");
        assert!(entorno.quadlet_dir().join("podpot.container").exists());
        assert!(systemd.acciones_ejecutadas().is_empty());
    }

    /// El archivo cambió desde el plan: conflicto y nada tocado.
    #[tokio::test]
    async fn huella_cambiada_desde_el_plan_bloquea() {
        let borrador = Arc::new(FakeBorrado::new());
        let entorno = entorno_con_borrado(
            Arc::new(FakeSystemd::new()),
            Arc::new(FakeInventario::new()),
            borrador,
            &[],
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\n",
        )
        .expect("fixture");

        let (_, cuerpo) = plan_entidad(&entorno, "web.container").await;
        let plan = cuerpo["data"].clone();
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx:1.28\n",
        )
        .expect("cambio ajeno");

        let (status, cuerpo) = ejecutar_entidad(&entorno, "web.container", &plan, json!({})).await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "content_conflict");
        assert!(entorno.quadlet_dir().join("web.container").exists());
    }
}

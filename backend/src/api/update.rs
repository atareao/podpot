//! Las rutas de Update manual por tarjeta y global.
//!
//! `POST /api/v1/model/cards/{id}/update/plan` resuelve el plan
//! contra el modelo reconstruido sin tocar nada y
//! `POST /api/v1/model/cards/{id}/update` ejecuta solo las
//! listas confirmadas, en el molde de Down y Build: si la
//! membresía cambió desde el plan, bloquea sin ejecutar y dice
//! qué cambió. La ficha de un `.image` sigue la misma vía con
//! una sola fuente en
//! `/api/v1/model/entities/{file}/update/plan|update`, sin
//! reiniciar servicios: aplicar es Update de la tarjeta.
//!
//! Orden fijo dentro del trabajo: primero descargas y builds en
//! secuencia —registro por el puerto de pull de Podman, `.image`
//! y `.build` reiniciando su unidad por D-Bus—, después
//! comparación del identificador resuelto y reinicio solo de lo
//! que corría y cambió. Una tarjeta parada se queda parada, un
//! fallo nombra el servicio sin detener el resto y la imagen
//! anterior queda anotada antes de descargar y protegida
//! en limpieza. La
//! propia en marcha pide reautenticación reciente antes de
//! nacer el trabajo, porque podría reiniciarse y el panel se
//! cortaría unos segundos. Cada servicio se registra en el
//! journal con actor, tarjeta, acción y resultado, nunca con
//! contenido ni secretos, y la salida se mezcla en el flujo de
//! cada tarjeta afectada.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::ajustes::AjustesError;
use crate::api::borrado::BloqueoDelPlan;
use crate::api::build::{TarjetaAfectada, bloqueo_de_servicio_para};
use crate::api::modelo::{bloqueo_de_recurso, construir, fallo_publicable, unidades_de_tarjeta};
use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::comprobacion::{
    ImagenAnteriorGuardada, ObservacionNueva, ahora_ms, anotaciones, anotar_actualizacion,
    armar_observaciones, completar_candidatas, vista_anotada,
};
use crate::error::AppError;
use crate::modelo::{
    InstantaneaModelo, Recurso, Servicio, identificador_resuelto, normalizar_imagen,
};
use crate::podman::{Inventario, PodmanError};
use crate::state::AppState;
use crate::systemd::{UnitAction, UnitName};
use crate::trabajos::{ControlTrabajo, ElementoTrabajo, NuevoTrabajo};

/// Cuánto se espera a que una unidad `.image` o `.build` termine.
///
/// El mismo plazo largo que Build: descargar o construir no cabe
/// en los 60 segundos ordinarios del job. Si vence, el servicio
/// se dice fallido sin reiniciar; el `TimeoutStartSec` de la
/// propia unidad manda sobre este plazo.
const ESPERA_DE_FUENTE: Duration = Duration::from_secs(60 * 60);

/// Un servicio dentro del plan, con su vía y su bloqueo si lo hay.
#[derive(Debug, Clone, Serialize)]
pub struct ServicioDelPlan {
    /// Archivo `.container` del servicio.
    pub service_id: String,
    /// Unidad del servicio.
    pub unit: String,
    /// Imagen declarada en `Image=`, si la hay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Vía de actualización: `registry`, `image`, `build` o `local`.
    pub source_kind: String,
    /// Identidad de la fuente deduplicada que lo actualiza.
    pub source_id: String,
    /// Imagen que la fuente produce o descarga, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_image: Option<String>,
    /// Si el servicio corre ahora y podría reiniciarse.
    pub running: bool,
    /// Estado visible del servicio en el modelo.
    pub state: String,
    /// Identificador de la imagen que usa su contenedor, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_image_id: Option<String>,
    /// Identificador que resuelve su imagen declarada, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_image_id: Option<String>,
    /// Bloqueo de este servicio: no se actualiza y no detiene al resto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker: Option<BloqueoDelPlan>,
    /// Tarjeta del servicio.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub card_id: String,
    /// Nombre de la tarjeta.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub card_name: String,
    /// Si es la propia de podpot.
    #[serde(default)]
    pub protected: bool,
    /// Si ya hay imagen anterior guardada.
    #[serde(default)]
    pub previous_image_saved: bool,
}

/// Un servicio excluido del plan global, dicho.
#[derive(Debug, Clone, Serialize)]
pub struct ExcluidoDelPlan {
    /// Archivo del servicio excluido.
    pub service_id: String,
    /// Tarjeta del servicio.
    pub card_id: String,
    /// Nombre de la tarjeta.
    pub card_name: String,
    /// Código estable de la exclusión.
    pub code: String,
    /// Motivo en lenguaje llano.
    pub message: String,
}

/// Una fuente de actualización deduplicada dentro del plan.
#[derive(Debug, Clone, Serialize)]
pub struct FuenteDelPlan {
    /// Identidad de la fuente: archivo, o registro/local con su imagen.
    pub id: String,
    /// `registry`, `image`, `build` o `local`.
    pub kind: String,
    /// Imagen que se descarga o se produce, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Unidad que se reinicia para descargar o construir, si la hay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Si la usan servicios de más de una tarjeta.
    pub shared: bool,
    /// Las demás tarjetas que la usan, por nombre.
    pub shared_with: Vec<String>,
    /// Todas las tarjetas cuya imagen cambiaría al ejecutarla.
    pub affected_cards: Vec<TarjetaAfectada>,
    /// Servicios que dependen de esta fuente.
    pub affected_services: Vec<String>,
    /// Bloqueo de la fuente: se atribuye a sus servicios.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker: Option<BloqueoDelPlan>,
}

/// Confirmación expresa que un servicio revertido exige
/// para forzar su candidata en Update manual.
#[derive(Debug, Clone, Serialize)]
pub struct ConfirmacionRevertido {
    /// Servicio revertido.
    pub service_id: String,
    /// Candidata bloqueada, nombrada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_digest: Option<String>,
    /// Aviso en llano.
    pub message: String,
}

/// El plan de un Update, antes de tocar nada.
#[derive(Debug, Clone, Serialize)]
pub struct PlanDeUpdate {
    /// `card` o `entity`, según desde dónde se pidió.
    pub target_type: String,
    /// Identidad de la tarjeta o del archivo `.image`.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// Servicios de la tarjeta, o afectados por la ficha.
    pub services: Vec<ServicioDelPlan>,
    /// Fuentes a ejecutar, deduplicadas.
    pub sources: Vec<FuenteDelPlan>,
    /// Avisos que no bloquean, dichos antes de confirmar.
    pub warnings: Vec<String>,
    /// Bloqueos que impiden fiarse de la lista entera.
    pub blockers: Vec<BloqueoDelPlan>,
    /// Si el plan se puede ejecutar tal cual se enseña.
    pub executable: bool,
    /// Si ejecutarlo pide reautenticación reciente: la propia en
    /// marcha podría reiniciarse y el panel se cortaría.
    pub requires_reauth: bool,
    /// Modo global: `selected` o `all_available`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Excluidos del plan global, dichos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<ExcluidoDelPlan>,
    /// Revertidos que exigen confirmación expresa exacta.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rollback_acknowledgements: Vec<ConfirmacionRevertido>,
}

/// Las listas confirmadas que la ejecución devuelve.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmarUpdate {
    services: Vec<String>,
    sources: Vec<String>,
    #[serde(default)]
    excluded: Vec<String>,
    #[serde(default)]
    acknowledged_rollback_services: Vec<String>,
}

/// El cuerpo del plan global.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedirPlanGlobal {
    mode: String,
    #[serde(default)]
    services: Vec<String>,
}

/// El cuerpo de ejecución global: modo, pedidos y las
/// listas exactas que el plan enseñó.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmarGlobal {
    mode: String,
    #[serde(default)]
    requested_services: Vec<String>,
    confirmed_services: Vec<String>,
    confirmed_sources: Vec<String>,
    #[serde(default)]
    confirmed_excluded: Vec<String>,
}

/// Un servicio ya resuelto, propio para que el trabajo lo ejecute
/// sin la foto que lo aprobó.
#[derive(Debug, Clone)]
struct ServicioInterno {
    id: String,
    unit: String,
    running: bool,
    source_id: String,
    source_image: Option<String>,
    blocker: Option<(String, String)>,
    container_id: Option<String>,
    expected_name: Option<String>,
    card_id: String,
    card_name: String,
    service_name: String,
    declared_image: Option<String>,
    candidate_digest: Option<String>,
}

/// Una fuente ya resuelta para ejecutar.
#[derive(Debug, Clone)]
struct FuenteInterna {
    id: String,
    kind: String,
    image: Option<String>,
    unit: Option<String>,
    blocker: Option<(String, String)>,
}

/// Lo resuelto contra el modelo para planificar o ejecutar.
struct Resolucion {
    plan: PlanDeUpdate,
    servicios: Vec<ServicioInterno>,
    fuentes: Vec<FuenteInterna>,
    /// Tarjetas destino de la salida, con la membresía de su hub.
    destinos: Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)>,
}

/// Deserializa un cuerpo sin citar el valor recibido.
fn cuerpo(bytes: &[u8]) -> Result<ConfirmarUpdate, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo de Update rechazado");
        AppError::BadRequest("el cuerpo no es una confirmación de Update válida".to_owned())
    })
}

/// Si el servicio corre a efectos de poder reiniciarse.
fn en_marcha(servicio: &Servicio) -> bool {
    matches!(
        servicio.state.as_str(),
        "running" | "starting" | "restarting"
    ) || servicio.podman.state.as_deref() == Some("running")
}

/// Si la imagen declarada es local sin registro que descargar.
///
/// `localhost/<nombre>` sin puerto es el espacio local de Podman y
/// un identificador fijado ya nombra una imagen en disco. Un
/// registro local con puerto sí se descarga.
fn es_local(imagen: &str) -> bool {
    let imagen = imagen.trim();
    if let Some(hex) = imagen.strip_prefix("sha256:") {
        return hex.len() >= 12 && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if imagen.len() == 64 && imagen.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    match imagen.split('/').next() {
        Some(primero) => primero == "localhost",
        None => false,
    }
}

/// La identidad de fuente de un servicio y su recurso, si lo hay.
///
/// Sale de la resolución del modelo: referencia a `.image` o
/// `.build` es esa fuente; el resto, registro o local según la
/// imagen declarada, deduplicado por su forma normalizada.
pub(crate) fn fuente_de_servicio<'a>(
    foto: &'a InstantaneaModelo,
    servicio: &Servicio,
) -> (String, String, Option<String>, Option<&'a Recurso>) {
    if let Some(referencia) = servicio
        .references
        .iter()
        .find(|referencia| referencia.key == "Image")
        && let Some(destino) = &referencia.target_id
        && let Some(recurso) = foto.resources.iter().find(|recurso| {
            &recurso.id == destino && matches!(recurso.kind.as_str(), "image" | "build")
        })
    {
        return (
            recurso.kind.clone(),
            recurso.id.clone(),
            recurso.image.clone(),
            Some(recurso),
        );
    }
    let imagen = servicio.image.clone().unwrap_or_default();
    if es_local(&imagen) {
        (
            "local".to_owned(),
            format!("local:{imagen}"),
            Some(imagen),
            None,
        )
    } else {
        (
            "registry".to_owned(),
            format!("registry:{}", clave_de_registro(&imagen)),
            Some(imagen),
            None,
        )
    }
}

/// La clave canónica de una imagen de registro para deduplicar.
///
/// `nginx`, `library/nginx` y `docker.io/library/nginx:latest`
/// son la misma descarga: sin registro explícito manda Docker
/// Hub, como resuelve Podman un nombre corto.
fn clave_de_registro(imagen: &str) -> String {
    let normalizada = normalizar_imagen(imagen.trim());
    let (nombre, resto) = match normalizada.split_once('@') {
        Some((nombre, digest)) => (nombre.to_owned(), format!("@{digest}")),
        None => (normalizada.clone(), String::new()),
    };
    let primero = nombre.split('/').next().unwrap_or_default();
    let con_registro = nombre.contains('/')
        && (primero.contains('.') || primero.contains(':') || primero == "localhost");
    let canonica = if con_registro {
        nombre
    } else if nombre.contains('/') {
        format!("docker.io/{nombre}")
    } else {
        // Sin barra, el `:` de la etiqueta va en el único tramo.
        let (base, etiqueta) = match nombre.split_once(':') {
            Some((base, etiqueta)) => (base, format!(":{etiqueta}")),
            None => (nombre.as_str(), String::new()),
        };
        format!("docker.io/library/{base}{etiqueta}")
    };
    format!("{canonica}{resto}")
}

/// El identificador de la imagen que usa el contenedor del servicio.
fn imagen_del_contenedor(
    inventario: Option<&Inventario>,
    servicio: &ServicioInterno,
) -> Option<String> {
    let inventario = inventario?;
    inventario
        .contenedores
        .iter()
        .find(|contenedor| {
            servicio
                .container_id
                .as_deref()
                .is_some_and(|id| id == contenedor.id)
                || contenedor
                    .etiquetas
                    .get("PODMAN_SYSTEMD_UNIT")
                    .is_some_and(|unidad| unidad == &servicio.unit)
                || servicio
                    .expected_name
                    .as_deref()
                    .is_some_and(|nombre| nombre == contenedor.nombre)
        })
        .and_then(|contenedor| contenedor.imagen_id.clone())
}

/// El identificador que resuelve una imagen declarada, si se conoce.
fn resuelto(inventario: Option<&Inventario>, imagen: Option<&str>) -> Option<String> {
    identificador_resuelto(inventario?, imagen?)
}

/// Una fuente del plan, con afectadas y servicios que dependen de ella.
fn fuente_del_plan(
    foto: &InstantaneaModelo,
    fuente: &FuenteInterna,
    tarjeta_objetivo: Option<&str>,
) -> FuenteDelPlan {
    let mut afectadas: Vec<TarjetaAfectada> = Vec::new();
    let mut servicios: Vec<String> = Vec::new();
    for servicio in &foto.services {
        let (_, id, _, _) = fuente_de_servicio(foto, servicio);
        if id != fuente.id {
            continue;
        }
        if !afectadas.iter().any(|otra| otra.id == servicio.card_id) {
            afectadas.push(TarjetaAfectada {
                id: servicio.card_id.clone(),
                name: servicio.card_name.clone(),
            });
        }
        if !servicios.contains(&servicio.id) {
            servicios.push(servicio.id.clone());
        }
    }
    afectadas.sort_by(|a, b| a.id.cmp(&b.id));
    servicios.sort();
    let compartido_con: Vec<String> = afectadas
        .iter()
        .filter(|afectada| Some(afectada.id.as_str()) != tarjeta_objetivo)
        .map(|afectada| afectada.name.clone())
        .collect();
    FuenteDelPlan {
        id: fuente.id.clone(),
        kind: fuente.kind.clone(),
        image: fuente.image.clone(),
        unit: fuente.unit.clone(),
        shared: afectadas.len() > 1,
        shared_with: compartido_con,
        affected_cards: afectadas,
        affected_services: servicios,
        blocker: fuente
            .blocker
            .as_ref()
            .map(|(code, message)| BloqueoDelPlan {
                code: code.clone(),
                message: message.clone(),
                file_name: Some(fuente.id.clone()),
                used_by: Vec::new(),
            }),
    }
}

/// Los destinos de la salida: cada tarjeta afectada y la objetivo.
fn destinos_de(
    foto: &InstantaneaModelo,
    fuentes: &[FuenteDelPlan],
    tarjeta_objetivo: Option<&str>,
) -> Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)> {
    let mut destinos: Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)> = Vec::new();
    for fuente in fuentes {
        for afectada in &fuente.affected_cards {
            if !destinos.iter().any(|(id, _)| id == &afectada.id) {
                destinos.push((afectada.id.clone(), unidades_de_tarjeta(foto, &afectada.id)));
            }
        }
    }
    if let Some(tarjeta) = tarjeta_objetivo
        && !destinos.iter().any(|(id, _)| id == tarjeta)
    {
        destinos.push((tarjeta.to_owned(), unidades_de_tarjeta(foto, tarjeta)));
    }
    destinos.sort_by(|a, b| a.0.cmp(&b.0));
    destinos
}

/// Resuelve una tarjeta contra el modelo para actualizarla.
fn resolver_tarjeta(
    state: &AppState,
    foto: &InstantaneaModelo,
    inventario: Option<&Inventario>,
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
    Ok(resolver_servicios(
        state,
        foto,
        inventario,
        servicios,
        OpcionesResolucion {
            target_type: "card".to_owned(),
            target_id: tarjeta.id.clone(),
            target_name: tarjeta.name.clone(),
            tarjeta_objetivo: Some(tarjeta.id.clone()),
            mode: None,
            excluded: Vec::new(),
            bloqueos_globales: true,
            bloqueos_por_servicio: BTreeMap::new(),
        },
    ))
}

/// Cómo se resuelve un conjunto de servicios.
struct OpcionesResolucion {
    target_type: String,
    target_id: String,
    target_name: String,
    tarjeta_objetivo: Option<String>,
    mode: Option<String>,
    excluded: Vec<ExcluidoDelPlan>,
    /// Tarjeta: un servicio inválido bloquea la lista
    /// entera. Global: bloquea solo ese servicio dicho.
    bloqueos_globales: bool,
    bloqueos_por_servicio: BTreeMap<String, (String, String)>,
}

/// Resuelve servicios de una o varias tarjetas: fuentes
/// deduplicadas entre tarjetas y bloqueos por servicio.
fn resolver_servicios(
    state: &AppState,
    foto: &InstantaneaModelo,
    inventario: Option<&Inventario>,
    servicios: Vec<Servicio>,
    opciones: OpcionesResolucion,
) -> Resolucion {
    let anotadas = anotaciones(&state.estado_actualizaciones);
    let vista = vista_anotada(&state.estado_actualizaciones);
    let candidato_de: BTreeMap<&str, Option<String>> = vista
        .services
        .iter()
        .map(|resultado| {
            (
                resultado.service_id.as_str(),
                resultado.remote_digest.clone(),
            )
        })
        .collect();

    let mut bloqueos: Vec<BloqueoDelPlan> = Vec::new();
    let mut fuentes: Vec<FuenteInterna> = Vec::new();
    let mut internos: Vec<ServicioInterno> = Vec::new();
    let mut del_plan: Vec<ServicioDelPlan> = Vec::new();

    for servicio in &servicios {
        let mut bloqueo_servicio: Option<(String, String)> =
            opciones.bloqueos_por_servicio.get(&servicio.id).cloned();
        if let Some(bloqueo) = bloqueo_de_servicio_para(servicio, "la lista de actualización") {
            if opciones.bloqueos_globales {
                bloqueos.push(bloqueo);
            } else if bloqueo_servicio.is_none() {
                bloqueo_servicio = Some((bloqueo.code, bloqueo.message));
            }
        }
        if servicio.image.is_none() {
            let mensaje = format!(
                "{} no declara Image=: no hay imagen que actualizar",
                servicio.id
            );
            if opciones.bloqueos_globales {
                bloqueos.push(BloqueoDelPlan {
                    code: "no_image_declared".to_owned(),
                    message: mensaje,
                    file_name: Some(servicio.id.clone()),
                    used_by: Vec::new(),
                });
            } else if bloqueo_servicio.is_none() {
                bloqueo_servicio = Some(("no_image_declared".to_owned(), mensaje));
            }
        }

        let (kind, source_id, source_image, recurso) = fuente_de_servicio(foto, servicio);
        if !fuentes.iter().any(|fuente| fuente.id == source_id) {
            let blocker = recurso.and_then(bloqueo_de_recurso).or_else(|| {
                if source_image.is_none() {
                    Some((
                        "source_image_unknown".to_owned(),
                        format!("{source_id} no declara imagen resultante conocida"),
                    ))
                } else {
                    None
                }
            });
            fuentes.push(FuenteInterna {
                id: source_id.clone(),
                kind: kind.clone(),
                image: source_image.clone(),
                unit: recurso.map(|recurso| recurso.systemd.expected_unit.clone()),
                blocker,
            });
        }
        let fuente = fuentes
            .iter()
            .find(|fuente| fuente.id == source_id)
            .expect("la fuente acaba de entrar");

        // Bloqueos por servicio: no detienen al resto, se atribuyen
        // a quien dependía de ellos como su fallo al ejecutar.
        let mut blocker: Option<(String, String)> = bloqueo_servicio;
        if blocker.is_none()
            && kind == "registry"
            && servicio
                .references
                .iter()
                .any(|referencia| referencia.key == "AuthFile")
        {
            blocker = Some((
                "auth_file_not_inherited".to_owned(),
                format!(
                    "{} declara AuthFile= y el pull por la API de Podman no hereda esa credencial: declara un .image para su imagen y referéncialo",
                    servicio.id
                ),
            ));
        } else if blocker.is_none() && fuente.blocker.is_some() {
            blocker = fuente.blocker.clone();
        } else if blocker.is_none()
            && kind == "local"
            && inventario.is_some()
            && resuelto(inventario, source_image.as_deref()).is_none()
        {
            blocker = Some((
                "local_image_not_found".to_owned(),
                format!(
                    "la imagen local {} no está en disco: no hay registro del que descargarla",
                    source_image.as_deref().unwrap_or_default()
                ),
            ));
        }

        let interno = ServicioInterno {
            id: servicio.id.clone(),
            unit: servicio.systemd.expected_unit.clone(),
            running: en_marcha(servicio),
            source_id: source_id.clone(),
            source_image: source_image.clone(),
            blocker: blocker.clone(),
            container_id: servicio.podman.id.clone(),
            expected_name: servicio.podman.expected_name.clone(),
            card_id: servicio.card_id.clone(),
            card_name: servicio.card_name.clone(),
            service_name: servicio.name.clone(),
            declared_image: servicio.image.clone(),
            candidate_digest: candidato_de.get(servicio.id.as_str()).cloned().flatten(),
        };
        del_plan.push(ServicioDelPlan {
            service_id: servicio.id.clone(),
            unit: interno.unit.clone(),
            image: servicio.image.clone(),
            source_kind: kind,
            source_id,
            source_image: source_image.clone(),
            running: interno.running,
            state: servicio.state.clone(),
            current_image_id: imagen_del_contenedor(inventario, &interno),
            resolved_image_id: resuelto(inventario, source_image.as_deref()),
            blocker: blocker.map(|(code, message)| BloqueoDelPlan {
                code,
                message,
                file_name: Some(servicio.id.clone()),
                used_by: Vec::new(),
            }),
            card_id: servicio.card_id.clone(),
            card_name: servicio.card_name.clone(),
            protected: servicio.protected
                || state.identidad_actual().es_quadlet_propia(&servicio.id),
            previous_image_saved: anotadas.get(&servicio.id).is_some_and(|anotacion| {
                anotacion.previous_image_id.is_some() || anotacion.previous_image_digest.is_some()
            }),
        });
        internos.push(interno);
    }

    let fuentes_plan: Vec<FuenteDelPlan> = fuentes
        .iter()
        .map(|fuente| fuente_del_plan(foto, fuente, opciones.tarjeta_objetivo.as_deref()))
        .collect();

    let es_propia = |servicio: &Servicio| {
        servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id)
    };
    let propia_en_marcha = servicios
        .iter()
        .any(|servicio| en_marcha(servicio) && es_propia(servicio));
    let propia = servicios.iter().any(es_propia);
    let mut warnings = Vec::new();
    if propia_en_marcha {
        warnings.push(if opciones.target_type == "card" {
            "esta es la tarjeta de podpot: si la imagen cambió, el panel se cortará unos segundos al reiniciarla"
                .to_owned()
        } else {
            "la propia de podpot entra seleccionada expresamente: si la imagen cambió, el panel se cortará unos segundos al reiniciarla"
                .to_owned()
        });
    } else if propia {
        warnings.push(
            "la propia de podpot está parada: Update descarga sin levantarla y la imagen nueva espera a su próximo arranque"
                .to_owned(),
        );
    }
    if inventario.is_none() {
        warnings.push(
            "la capa de Podman no respondió: el digest no se podrá comprobar y nada que corra se reiniciará a ciegas"
                .to_owned(),
        );
    }

    let actualizables = internos.iter().filter(|s| s.blocker.is_none()).count();
    if bloqueos.is_empty() && actualizables == 0 {
        bloqueos.push(BloqueoDelPlan {
            code: "no_updatable_services".to_owned(),
            message: if opciones.mode.is_some() {
                "ningún servicio del plan puede actualizarse: revisa los excluidos y el bloqueo de cada uno"
                    .to_owned()
            } else {
                "ningún servicio de la tarjeta puede actualizarse: revisa el bloqueo de cada uno"
                    .to_owned()
            },
            file_name: None,
            used_by: Vec::new(),
        });
    }
    // Sin poder anotar la anterior no se descarga nada:
    // es la promesa de la vuelta atrás futura.
    if actualizables > 0
        && let Some(degradado) = state.estado_actualizaciones.resumen().read_only
    {
        bloqueos.push(BloqueoDelPlan {
            code: "update_state_unwritable".to_owned(),
            message: format!(
                "no se puede anotar la imagen anterior en el estado: {}. Montaje que falta: {}",
                degradado.reason, degradado.missing_mount
            ),
            file_name: None,
            used_by: Vec::new(),
        });
    }

    // Update manual de tarjeta o ficha sobre un revertido:
    // aviso con candidata nombrada y confirmación expresa
    // exacta al ejecutar. El global ya lo bloquea o excluye.
    let mut rollback_acknowledgements: Vec<ConfirmacionRevertido> = Vec::new();
    if opciones.mode.is_none() {
        let anotadas = anotaciones(&state.estado_actualizaciones);
        let ahora = ahora_ms();
        for servicio in internos.iter().filter(|s| s.blocker.is_none()) {
            if let Some(anotacion) = anotadas.get(&servicio.id)
                && crate::comprobacion::bloqueo_vigente(anotacion, ahora)
            {
                let candidata = anotacion
                    .candidate_digest
                    .clone()
                    .or_else(|| anotacion.candidate_image_id.clone());
                let mensaje = format!(
                    "{} está revertido y su candidata {} sigue bloqueada: confirmar este Update la fuerza expresamente",
                    servicio.id,
                    candidata.as_deref().unwrap_or("anotada")
                );
                warnings.push(mensaje.clone());
                rollback_acknowledgements.push(ConfirmacionRevertido {
                    service_id: servicio.id.clone(),
                    candidate_digest: candidata,
                    message: mensaje,
                });
            }
        }
    }
    let destinos = destinos_de(foto, &fuentes_plan, opciones.tarjeta_objetivo.as_deref());
    Resolucion {
        plan: PlanDeUpdate {
            target_type: opciones.target_type,
            target_id: opciones.target_id,
            target_name: opciones.target_name,
            services: del_plan,
            sources: fuentes_plan,
            warnings,
            executable: bloqueos.is_empty(),
            blockers: bloqueos,
            requires_reauth: propia_en_marcha,
            mode: opciones.mode,
            excluded: opciones.excluded,
            rollback_acknowledgements,
        },
        servicios: internos,
        fuentes,
        destinos,
    }
}

/// Resuelve la selección global o todo lo disponible.
fn resolver_global(
    state: &AppState,
    foto: &InstantaneaModelo,
    inventario: Option<&Inventario>,
    mode: &str,
    pedidos: &[String],
) -> Resolucion {
    let vista = vista_anotada(&state.estado_actualizaciones);
    let resultado_de: BTreeMap<&str, &crate::comprobacion::ResultadoServicio> = vista
        .services
        .iter()
        .map(|resultado| (resultado.service_id.as_str(), resultado))
        .collect();
    let anotadas = anotaciones(&state.estado_actualizaciones);
    let ahora = ahora_ms();
    let bloqueo_revertido = |servicio: &Servicio| -> Option<(String, String)> {
        let anotacion = anotadas.get(&servicio.id)?;
        let hasta = anotacion.rollback_blocked_until_ms?;
        (anotacion.reverted && hasta > ahora).then(|| {
            (
                "rollback_blocked".to_owned(),
                format!(
                    "{} fue revertido y su candidata {} sigue bloqueada: no se reintenta en silencio; descarta la vuelta atrás o espera al plazo",
                    servicio.id,
                    anotacion
                        .candidate_digest
                        .as_deref()
                        .or(anotacion.candidate_image_id.as_deref())
                        .unwrap_or("anotada")
                ),
            )
        })
    };
    let es_propia = |servicio: &Servicio| {
        servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id)
    };

    let mut excluded: Vec<ExcluidoDelPlan> = Vec::new();
    let mut bloqueos_por_servicio: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut servicios: Vec<Servicio> = Vec::new();

    if mode == "all_available" {
        for servicio in foto
            .services
            .iter()
            .filter(|servicio| servicio.update_available)
        {
            let exclusion = if es_propia(servicio) {
                Some((
                    "self_not_dragged".to_owned(),
                    "la propia de podpot no entra arrastrada por un todo: selecciónala expresamente si quieres actualizarla"
                        .to_owned(),
                ))
            } else if let Some(bloqueo) = bloqueo_revertido(servicio) {
                Some(bloqueo)
            } else if resultado_de
                .get(servicio.id.as_str())
                .is_some_and(|resultado| resultado.status == "not_checkable")
            {
                Some((
                    "not_checkable".to_owned(),
                    format!(
                        "{} no se pudo comprobar: no entra en todo lo disponible",
                        servicio.id
                    ),
                ))
            } else if fuente_de_servicio(foto, servicio).0 == "registry"
                && servicio
                    .references
                    .iter()
                    .any(|referencia| referencia.key == "AuthFile")
            {
                Some((
                    "auth_file_not_inherited".to_owned(),
                    format!(
                        "{} declara AuthFile= y el pull por la API de Podman no hereda esa credencial: declara un .image para su imagen y referéncialo",
                        servicio.id
                    ),
                ))
            } else {
                None
            };
            match exclusion {
                Some((code, message)) => excluded.push(ExcluidoDelPlan {
                    service_id: servicio.id.clone(),
                    card_id: servicio.card_id.clone(),
                    card_name: servicio.card_name.clone(),
                    code,
                    message,
                }),
                None => servicios.push(servicio.clone()),
            }
        }
    } else {
        // selected: lo pedido entra aunque no conste
        // disponible; lo desconocido o repetido se excluye
        // dicho y el resto sigue.
        let mut vistos: BTreeSet<&str> = BTreeSet::new();
        for pedido in pedidos {
            if !vistos.insert(pedido.as_str()) {
                excluded.push(ExcluidoDelPlan {
                    service_id: pedido.clone(),
                    card_id: String::new(),
                    card_name: String::new(),
                    code: "duplicate_service".to_owned(),
                    message: format!("{pedido} viene repetido en la selección"),
                });
                continue;
            }
            match foto.services.iter().find(|s| &s.id == pedido) {
                Some(servicio) => {
                    if let Some(bloqueo) = bloqueo_revertido(servicio) {
                        bloqueos_por_servicio.insert(servicio.id.clone(), bloqueo);
                    } else if let Some(resultado) = resultado_de.get(servicio.id.as_str())
                        && resultado.status == "not_checkable"
                    {
                        bloqueos_por_servicio.insert(
                            servicio.id.clone(),
                            (
                                "not_checkable".to_owned(),
                                format!(
                                    "{} no se pudo comprobar ({}): no se actualiza a ciegas desde la lista",
                                    servicio.id, resultado.message
                                ),
                            ),
                        );
                    }
                    servicios.push(servicio.clone());
                }
                None => excluded.push(ExcluidoDelPlan {
                    service_id: pedido.clone(),
                    card_id: String::new(),
                    card_name: String::new(),
                    code: "unknown_service".to_owned(),
                    message: format!("{pedido} no es un servicio descubierto"),
                }),
            }
        }
    }
    servicios.sort_by(|a, b| a.card_name.cmp(&b.card_name).then_with(|| a.id.cmp(&b.id)));
    excluded.sort_by(|a, b| a.service_id.cmp(&b.service_id));

    resolver_servicios(
        state,
        foto,
        inventario,
        servicios,
        OpcionesResolucion {
            target_type: mode.to_owned(),
            target_id: mode.to_owned(),
            target_name: if mode == "all_available" {
                "todo lo disponible".to_owned()
            } else {
                "los seleccionados".to_owned()
            },
            tarjeta_objetivo: None,
            mode: Some(mode.to_owned()),
            excluded,
            bloqueos_globales: false,
            bloqueos_por_servicio,
        },
    )
}

/// Resuelve la ficha de un `.image` contra el modelo.
fn resolver_entidad(
    state: &AppState,
    foto: &InstantaneaModelo,
    inventario: Option<&Inventario>,
    archivo: &str,
) -> Result<Resolucion, AppError> {
    let recurso = foto
        .resources
        .iter()
        .find(|recurso| recurso.id == archivo && recurso.kind == "image")
        .cloned()
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "`{archivo}` no es un .image descubierto: no hay imagen que descargar"
            ))
        })?;

    let blocker = bloqueo_de_recurso(&recurso).or_else(|| {
        if recurso.image.is_none() {
            Some((
                "source_image_unknown".to_owned(),
                format!("{} no declara imagen conocida", recurso.id),
            ))
        } else {
            None
        }
    });
    let fuente = FuenteInterna {
        id: recurso.id.clone(),
        kind: "image".to_owned(),
        image: recurso.image.clone(),
        unit: Some(recurso.systemd.expected_unit.clone()),
        blocker: blocker.clone(),
    };
    let fuente_plan = fuente_del_plan(foto, &fuente, None);

    // Los afectados se listan para confirmar con la lista exacta,
    // pero descargar no reinicia ninguno: aplicar es Update.
    let mut internos: Vec<ServicioInterno> = Vec::new();
    let mut del_plan: Vec<ServicioDelPlan> = Vec::new();
    for servicio in foto
        .services
        .iter()
        .filter(|servicio| fuente_de_servicio(foto, servicio).1 == recurso.id)
    {
        let interno = ServicioInterno {
            id: servicio.id.clone(),
            unit: servicio.systemd.expected_unit.clone(),
            running: en_marcha(servicio),
            source_id: recurso.id.clone(),
            source_image: recurso.image.clone(),
            blocker: None,
            container_id: servicio.podman.id.clone(),
            expected_name: servicio.podman.expected_name.clone(),
            card_id: servicio.card_id.clone(),
            card_name: servicio.card_name.clone(),
            service_name: servicio.name.clone(),
            declared_image: servicio.image.clone(),
            candidate_digest: None,
        };
        del_plan.push(ServicioDelPlan {
            service_id: servicio.id.clone(),
            unit: interno.unit.clone(),
            image: servicio.image.clone(),
            source_kind: "image".to_owned(),
            source_id: recurso.id.clone(),
            source_image: recurso.image.clone(),
            running: interno.running,
            state: servicio.state.clone(),
            current_image_id: imagen_del_contenedor(inventario, &interno),
            resolved_image_id: resuelto(inventario, recurso.image.as_deref()),
            blocker: None,
            card_id: servicio.card_id.clone(),
            card_name: servicio.card_name.clone(),
            protected: servicio.protected
                || state.identidad_actual().es_quadlet_propia(&servicio.id),
            previous_image_saved: anotaciones(&state.estado_actualizaciones)
                .get(&servicio.id)
                .is_some_and(|anotacion| anotacion.previous_image_id.is_some()),
        });
        internos.push(interno);
    }

    let mut warnings = Vec::new();
    let propia_afectada = recurso.used_by.iter().any(|uso| {
        foto.cards
            .iter()
            .any(|tarjeta| tarjeta.id == uso.card_id && tarjeta.protected)
    });
    if propia_afectada {
        warnings.push(
            "la imagen nueva afectará a podpot en su próximo reinicio; descargar no lo reinicia"
                .to_owned(),
        );
    }
    if inventario.is_none() {
        warnings.push(
            "la capa de Podman no respondió: no se podrá comprobar si la imagen cambió".to_owned(),
        );
    }

    let mut bloqueos: Vec<BloqueoDelPlan> = blocker
        .map(|(code, message)| BloqueoDelPlan {
            code,
            message,
            file_name: Some(recurso.id.clone()),
            used_by: Vec::new(),
        })
        .into_iter()
        .collect();
    if bloqueos.is_empty()
        && let Some(degradado) = state.estado_actualizaciones.resumen().read_only
    {
        bloqueos.push(BloqueoDelPlan {
            code: "update_state_unwritable".to_owned(),
            message: format!(
                "no se puede anotar la imagen anterior en el estado: {}. Montaje que falta: {}",
                degradado.reason, degradado.missing_mount
            ),
            file_name: None,
            used_by: Vec::new(),
        });
    }
    // Descargar la ficha reetiqueta la declarada con la
    // candidata: un afectado revertido exige la misma
    // confirmación expresa que el Update de tarjeta.
    let mut rollback_acknowledgements: Vec<ConfirmacionRevertido> = Vec::new();
    {
        let anotadas = anotaciones(&state.estado_actualizaciones);
        let ahora = ahora_ms();
        for servicio in &internos {
            if let Some(anotacion) = anotadas.get(&servicio.id)
                && crate::comprobacion::bloqueo_vigente(anotacion, ahora)
            {
                let candidata = anotacion
                    .candidate_digest
                    .clone()
                    .or_else(|| anotacion.candidate_image_id.clone());
                let mensaje = format!(
                    "{} está revertido y su candidata {} sigue bloqueada: confirmar esta descarga la fuerza expresamente",
                    servicio.id,
                    candidata.as_deref().unwrap_or("anotada")
                );
                warnings.push(mensaje.clone());
                rollback_acknowledgements.push(ConfirmacionRevertido {
                    service_id: servicio.id.clone(),
                    candidate_digest: candidata,
                    message: mensaje,
                });
            }
        }
    }
    let destinos = destinos_de(foto, std::slice::from_ref(&fuente_plan), None);
    Ok(Resolucion {
        plan: PlanDeUpdate {
            target_type: "entity".to_owned(),
            target_id: recurso.id.clone(),
            target_name: recurso.name.clone(),
            services: del_plan,
            sources: vec![fuente_plan],
            warnings,
            executable: bloqueos.is_empty(),
            blockers: bloqueos,
            requires_reauth: false,
            mode: None,
            excluded: Vec::new(),
            rollback_acknowledgements,
        },
        servicios: internos,
        fuentes: vec![fuente],
        destinos,
    })
}

/// Publica una línea de Update en el trabajo y en cada flujo.
fn publicar_linea(
    state: &AppState,
    control: &ControlTrabajo,
    destinos: &[(String, Vec<crate::registros::UnidadDeTarjeta>)],
    elemento: Option<&str>,
    texto: &str,
) {
    control.linea(elemento, texto);
    for (tarjeta, unidades) in destinos {
        state
            .registros
            .publicar_accion(tarjeta, unidades, elemento, texto);
    }
}

/// El plan de Update, registrado como el resto de planes.
fn responder_plan(
    identidad: Option<&Extension<SessionIdentity>>,
    objetivo: &str,
    resolucion: Resolucion,
) -> Result<ApiResponse<PlanDeUpdate>, AppError> {
    let accion = if resolucion.plan.mode.is_some() {
        "update-global-plan"
    } else {
        "update-plan"
    };
    if resolucion.plan.requires_reauth
        && let Err(error) = exigir_autenticacion_reciente(identidad.map(|Extension(i)| i))
    {
        registrar_accion(identidad.map(|Extension(i)| i), accion, objetivo, "blocked");
        return Err(error);
    }
    registrar_accion(
        identidad.map(|Extension(i)| i),
        accion,
        objetivo,
        if resolucion.plan.executable {
            "ok"
        } else {
            "blocked"
        },
    );
    Ok(ApiResponse::new(resolucion.plan))
}

/// Ejecuta una fuente: pull por API o unidad por D-Bus.
async fn ejecutar_fuente(
    state: &AppState,
    control: &ControlTrabajo,
    destinos: &[(String, Vec<crate::registros::UnidadDeTarjeta>)],
    fuente: &FuenteInterna,
) -> Result<(), (String, String)> {
    match fuente.kind.as_str() {
        "registry" => {
            let imagen = fuente.image.as_deref().unwrap_or_default();
            let (tx, mut rx) = mpsc::channel::<String>(64);
            let estado = state.clone();
            let control_progreso = control.clone();
            let destinos_progreso = destinos.to_vec();
            let reenvio = tokio::spawn(async move {
                while let Some(linea) = rx.recv().await {
                    publicar_linea(&estado, &control_progreso, &destinos_progreso, None, &linea);
                }
            });
            let resultado = state.descarga_podman.descargar(imagen, tx).await;
            let _ = reenvio.await;
            resultado.map_err(|error| match error {
                PodmanError::Rechazado { mensaje } => ("pull_failed".to_owned(), mensaje),
                otra => {
                    tracing::error!(error = %otra, imagen, "el pull de registro falló");
                    (
                        "pull_failed".to_owned(),
                        format!(
                            "no se pudo descargar {imagen}: la API de Podman no respondió como se esperaba"
                        ),
                    )
                }
            })
        }
        "image" | "build" => {
            let unidad_nombre = fuente.unit.as_deref().unwrap_or_default();
            let unidad = UnitName::parse(unidad_nombre)
                .map_err(|error| fallo_publicable(&error, unidad_nombre))?;
            state
                .systemd
                .action_con_espera(&unidad, UnitAction::Restart, ESPERA_DE_FUENTE)
                .await
                .map(|_| ())
                .map_err(|error| {
                    let (code, message) = fallo_publicable(&error, unidad_nombre);
                    if code == "systemd_timeout" {
                        (
                            if fuente.kind == "build" {
                                "build_failed".to_owned()
                            } else {
                                "image_failed".to_owned()
                            },
                            format!(
                                "la {} de {} no terminó en 60 minutos: puede seguir en systemd y su salida se lee en el flujo",
                                if fuente.kind == "build" {
                                    "construcción"
                                } else {
                                    "descarga"
                                },
                                fuente.id
                            ),
                        )
                    } else {
                        (
                            if fuente.kind == "build" {
                                "build_failed".to_owned()
                            } else {
                                "image_failed".to_owned()
                            },
                            message,
                        )
                    }
                })
        }
        // Local no se ejecuta: se compara lo que ya hay en disco.
        _ => Ok(()),
    }
}

/// Ejecuta lo confirmado como trabajo y contesta `202`.
fn ejecutar(
    state: AppState,
    identidad: Option<Extension<SessionIdentity>>,
    objetivo: &str,
    confirmado: ConfirmarUpdate,
    resolucion: Resolucion,
) -> Result<Response, AppError> {
    let plan = resolucion.plan.clone();

    let mut servicios_confirmados = confirmado.services.clone();
    servicios_confirmados.sort();
    servicios_confirmados.dedup();
    let servicios_actuales: Vec<String> = {
        let mut ids: Vec<String> = plan
            .services
            .iter()
            .map(|servicio| servicio.service_id.clone())
            .collect();
        ids.sort();
        ids
    };
    let mut fuentes_confirmadas = confirmado.sources.clone();
    fuentes_confirmadas.sort();
    fuentes_confirmadas.dedup();
    let fuentes_actuales: Vec<String> = {
        let mut ids: Vec<String> = plan
            .sources
            .iter()
            .map(|fuente| fuente.id.clone())
            .collect();
        ids.sort();
        ids
    };
    let mut excluidos_confirmados = confirmado.excluded.clone();
    excluidos_confirmados.sort();
    excluidos_confirmados.dedup();
    let excluidos_actuales: Vec<String> = {
        let mut ids: Vec<String> = plan
            .excluded
            .iter()
            .map(|excluido| excluido.service_id.clone())
            .collect();
        ids.sort();
        ids
    };
    let accion = if plan.mode.is_some() {
        "update-global"
    } else {
        "update"
    };
    if servicios_confirmados != servicios_actuales
        || fuentes_confirmadas != fuentes_actuales
        || excluidos_confirmados != excluidos_actuales
    {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            accion,
            objetivo,
            "blocked",
        );
        return Err(AppError::UpdatePlanChanged(format!(
            "la membresía cambió desde el plan y no se descargó nada: servicios confirmados [{}], ahora [{}]; fuentes confirmadas [{}], ahora [{}]; excluidos confirmados [{}], ahora [{}]; pide el plan de nuevo y confirma la lista nueva",
            servicios_confirmados.join(", "),
            servicios_actuales.join(", "),
            fuentes_confirmadas.join(", "),
            fuentes_actuales.join(", "),
            excluidos_confirmados.join(", "),
            excluidos_actuales.join(", ")
        )));
    }
    let mut reconocidos = confirmado.acknowledged_rollback_services.clone();
    reconocidos.sort();
    reconocidos.dedup();
    let reconocidos_esperados: Vec<String> = {
        let mut ids: Vec<String> = plan
            .rollback_acknowledgements
            .iter()
            .map(|ack| ack.service_id.clone())
            .collect();
        ids.sort();
        ids
    };
    if reconocidos != reconocidos_esperados {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            accion,
            objetivo,
            "blocked",
        );
        let avisos: Vec<&str> = plan
            .rollback_acknowledgements
            .iter()
            .map(|ack| ack.message.as_str())
            .collect();
        return Err(AppError::UpdateBlocked(format!(
            "Update bloqueado sin descargar nada: falta la confirmación expresa de los servicios revertidos [{}]. {}",
            reconocidos_esperados.join(", "),
            avisos.join("; ")
        )));
    }
    if !plan.executable {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            accion,
            objetivo,
            "blocked",
        );
        let motivos: Vec<&str> = plan.blockers.iter().map(|b| b.message.as_str()).collect();
        return Err(AppError::UpdateBlocked(format!(
            "Update bloqueado sin descargar nada: {}",
            motivos.join("; ")
        )));
    }
    if plan.requires_reauth
        && let Err(error) = exigir_autenticacion_reciente(identidad.as_ref().map(|Extension(i)| i))
    {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            accion,
            objetivo,
            "blocked",
        );
        return Err(error);
    }

    let identidad = identidad.map(|Extension(i)| i);
    let actor = identidad
        .as_ref()
        .map(|identidad| identidad.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let mut tarjetas: Vec<String> = resolucion
        .destinos
        .iter()
        .map(|(id, _)| id.clone())
        .collect();
    for servicio in &resolucion.servicios {
        if !servicio.card_id.is_empty() && !tarjetas.contains(&servicio.card_id) {
            tarjetas.push(servicio.card_id.clone());
        }
    }
    tarjetas.sort();
    let mut claves: Vec<String> = tarjetas.iter().map(|id| format!("card:{id}")).collect();
    claves.extend(
        resolucion
            .fuentes
            .iter()
            .filter(|fuente| matches!(fuente.kind.as_str(), "image" | "build"))
            .map(|fuente| format!("entity:{}", fuente.id)),
    );
    let es_entidad = plan.target_type == "entity";
    let elementos: Vec<ElementoTrabajo> = if es_entidad {
        resolucion
            .fuentes
            .iter()
            .map(|fuente| {
                ElementoTrabajo::pendiente(&fuente.id, fuente.unit.as_deref().unwrap_or_default())
            })
            .collect()
    } else {
        resolucion
            .servicios
            .iter()
            .map(|servicio| ElementoTrabajo::pendiente(&servicio.id, &servicio.unit))
            .collect()
    };
    let nuevo = NuevoTrabajo {
        kind: "update".to_owned(),
        actor,
        target_type: plan.target_type.clone(),
        target_id: plan.target_id.clone(),
        card_ids: tarjetas,
        claves,
        elementos,
    };
    let identidad_del_trabajo = identidad.clone();
    let estado = state.clone();
    let objetivo_del_trabajo = objetivo.to_owned();
    let destinos = resolucion.destinos;
    let servicios = resolucion.servicios;
    let fuentes = resolucion.fuentes;
    let trabajo = state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            publicar_linea(
                &estado,
                &control,
                &destinos,
                None,
                &if es_entidad {
                    format!(
                        "descargando {} sin reiniciar ningún servicio",
                        plan.target_name
                    )
                } else {
                    format!(
                        "actualizando {}: {} servicio(s), {} fuente(s); solo se reinicia lo que corría y cambió",
                        plan.target_name,
                        servicios.len(),
                        fuentes.len()
                    )
                },
            );
            for aviso in &plan.warnings {
                publicar_linea(&estado, &control, &destinos, None, aviso);
            }

            // El antes: identificador del contenedor y resuelto por
            // servicio, capturados al arrancar el trabajo y no al
            // pedir el plan, que puede haber esperado en cola.
            let antes = estado.inventario.inventario().await.ok();
            let mut contenedor_antes: BTreeMap<String, Option<String>> = BTreeMap::new();
            let mut resuelto_antes: BTreeMap<String, Option<String>> = BTreeMap::new();
            for servicio in &servicios {
                contenedor_antes.insert(
                    servicio.id.clone(),
                    imagen_del_contenedor(antes.as_ref(), servicio),
                );
                resuelto_antes.insert(
                    servicio.id.clone(),
                    resuelto(antes.as_ref(), servicio.source_image.as_deref()),
                );
            }
            let fuente_antes: BTreeMap<String, Option<String>> = fuentes
                .iter()
                .map(|fuente| {
                    (
                        fuente.id.clone(),
                        resuelto(antes.as_ref(), fuente.image.as_deref()),
                    )
                })
                .collect();

            // Anterior y candidata anotadas antes de descargar
            // o reiniciar: sin anotación no se toca nada.
            let anotaciones_previas: Vec<ImagenAnteriorGuardada> = servicios
                .iter()
                .filter(|servicio| {
                    servicio.blocker.is_none()
                        && fuentes
                            .iter()
                            .find(|fuente| fuente.id == servicio.source_id)
                            .is_some_and(|fuente| fuente.blocker.is_none())
                })
                .map(|servicio| {
                    let anterior_id = contenedor_antes
                        .get(&servicio.id)
                        .cloned()
                        .flatten()
                        .or_else(|| resuelto_antes.get(&servicio.id).cloned().flatten());
                    let digests: Vec<String> = antes
                        .as_ref()
                        .and_then(|inventario| {
                            inventario
                                .imagenes
                                .iter()
                                .find(|imagen| Some(&imagen.id) == anterior_id.as_ref())
                        })
                        .map(|imagen| imagen.digests.clone())
                        .unwrap_or_default();
                    ImagenAnteriorGuardada {
                        service_id: servicio.id.clone(),
                        service_name: servicio.service_name.clone(),
                        card_id: servicio.card_id.clone(),
                        card_name: servicio.card_name.clone(),
                        unit: servicio.unit.clone(),
                        declared_image: servicio.declared_image.clone(),
                        previous_image_digest: digests.first().cloned(),
                        previous_image_id: anterior_id,
                        previous_repo_digests: digests,
                        candidate_image_id: resuelto_antes
                            .get(&servicio.id)
                            .cloned()
                            .flatten()
                            .filter(|resuelta| {
                                contenedor_antes
                                    .get(&servicio.id)
                                    .cloned()
                                    .flatten()
                                    .as_ref()
                                    != Some(resuelta)
                            }),
                        candidate_digest: servicio.candidate_digest.clone(),
                        updated_at_ms: ahora_ms(),
                        origin: plan.target_type.clone(),
                        reverted: false,
                        reverted_at_ms: None,
                        rollback_blocked_until_ms: None,
                        protection_until_ms: None,
                        notified_digest: None,
                        observation_status: None,
                        observation_started_at_ms: None,
                        observation_until_ms: None,
                        observation_signal: None,
                        observation_message: None,
                        observation_origin: None,
                        observation_container_id: None,
                        observation_restart_count: None,
                    }
                })
                .collect();
            if !anotaciones_previas.is_empty()
                && let Err(error) =
                    anotar_actualizacion(&estado.estado_actualizaciones, &anotaciones_previas)
            {
                let mensaje = match error {
                    AjustesError::SoloLectura(degradado) => format!(
                        "no se descargó nada: no se pudo anotar la imagen anterior ({}). Montaje que falta: {}",
                        degradado.reason, degradado.missing_mount
                    ),
                    otro => format!(
                        "no se descargó nada: no se pudo anotar la imagen anterior ({otro})"
                    ),
                };
                publicar_linea(&estado, &control, &destinos, None, &mensaje);
                if es_entidad {
                    for fuente in &fuentes {
                        let mut elemento = ElementoTrabajo::pendiente(
                            &fuente.id,
                            fuente.unit.as_deref().unwrap_or_default(),
                        );
                        elemento.status = "error".to_owned();
                        elemento.code = Some("update_state_unwritable".to_owned());
                        elemento.message = Some(mensaje.clone());
                        registrar_accion(
                            identidad_del_trabajo.as_ref(),
                            accion,
                            &format!("{objetivo_del_trabajo}/{}", elemento.id),
                            "error",
                        );
                        control.elemento_terminado(elemento);
                    }
                } else {
                    for servicio in &servicios {
                        let mut elemento =
                            ElementoTrabajo::pendiente(&servicio.id, &servicio.unit);
                        elemento.status = "error".to_owned();
                        elemento.code = Some("update_state_unwritable".to_owned());
                        elemento.message = Some(mensaje.clone());
                        registrar_accion(
                            identidad_del_trabajo.as_ref(),
                            accion,
                            &format!("{objetivo_del_trabajo}/{}", elemento.id),
                            "error",
                        );
                        control.elemento_terminado(elemento);
                    }
                }
                avisar_modelo(&estado);
                return;
            }

            // Primero las fuentes, en secuencia y sin detenerse en
            // el fallo de una: su fallo se atribuye a sus servicios.
            let mut resultados_fuente: BTreeMap<String, Result<(), (String, String)>> =
                BTreeMap::new();
            for fuente in &fuentes {
                if fuente.kind == "local" {
                    resultados_fuente.insert(fuente.id.clone(), Ok(()));
                    continue;
                }
                if let Some(bloqueo) = &fuente.blocker {
                    resultados_fuente.insert(fuente.id.clone(), Err(bloqueo.clone()));
                    continue;
                }
                // Una fuente cuyos servicios están todos bloqueados
                // no se ejecuta: descargar para nadie no actualiza.
                let tiene_dependiente = es_entidad
                    || servicios
                        .iter()
                        .any(|s| s.source_id == fuente.id && s.blocker.is_none());
                if !tiene_dependiente {
                    resultados_fuente.insert(fuente.id.clone(), Ok(()));
                    continue;
                }
                let del_plan = plan.sources.iter().find(|f| f.id == fuente.id);
                if let Some(del_plan) = del_plan
                    && del_plan.shared
                {
                    publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        None,
                        &format!(
                            "{} es compartido con {}: la imagen nueva afectará a esas tarjetas en su próximo reinicio si no se actualizan",
                            fuente.id,
                            del_plan.shared_with.join(", ")
                        ),
                    );
                }
                publicar_linea(
                    &estado,
                    &control,
                    &destinos,
                    None,
                    &format!(
                        "{} {} ({})",
                        if fuente.kind == "build" {
                            "construyendo"
                        } else {
                            "descargando"
                        },
                        fuente.id,
                        fuente.image.as_deref().unwrap_or_default()
                    ),
                );
                let resultado = ejecutar_fuente(&estado, &control, &destinos, fuente).await;
                match &resultado {
                    Ok(()) => publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        None,
                        &format!("{} listo", fuente.id),
                    ),
                    Err((_, message)) => publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        None,
                        &format!("{} falló: {message}", fuente.id),
                    ),
                }
                resultados_fuente.insert(fuente.id.clone(), resultado);
            }

            let despues = estado.inventario.inventario().await.ok();
            completar_candidatas(
                &estado.estado_actualizaciones,
                &servicios
                    .iter()
                    .filter(|servicio| {
                        matches!(
                            resultados_fuente.get(&servicio.source_id),
                            Some(Ok(()))
                        )
                    })
                    .map(|servicio| {
                        (
                            servicio.id.clone(),
                            resuelto(despues.as_ref(), servicio.source_image.as_deref()),
                            servicio.candidate_digest.clone(),
                        )
                    })
                    .collect::<Vec<_>>(),
            );

            if es_entidad {
                for fuente in &fuentes {
                    let pendiente = ElementoTrabajo::pendiente(
                        &fuente.id,
                        fuente.unit.as_deref().unwrap_or_default(),
                    );
                    let mut resultado = pendiente.clone();
                    control.elemento_en_curso(&pendiente);
                    match resultados_fuente.get(&fuente.id) {
                        Some(Err((code, message))) => {
                            resultado.status = "error".to_owned();
                            resultado.code = Some(code.clone());
                            resultado.message = Some(message.clone());
                        }
                        _ => {
                            let antes_id = fuente_antes.get(&fuente.id).cloned().flatten();
                            let despues_id =
                                resuelto(despues.as_ref(), fuente.image.as_deref());
                            resultado.status = "ok".to_owned();
                            match (antes_id, despues_id) {
                                (Some(a), Some(d)) if a != d => {
                                    resultado.code = Some("downloaded".to_owned());
                                    resultado.message = Some(
                                        "imagen descargada; ningún servicio se reinició: aplicar es Update de la tarjeta o Restart"
                                            .to_owned(),
                                    );
                                }
                                (Some(_), Some(_)) => {
                                    resultado.code = Some("unchanged".to_owned());
                                    resultado.message = Some(
                                        "sin cambio: la imagen resuelta ya era esa".to_owned(),
                                    );
                                }
                                _ => {
                                    resultado.code =
                                        Some("downloaded_not_checkable".to_owned());
                                    resultado.message = Some(
                                        "imagen descargada sin poder comprobar si cambió; ningún servicio se reinició"
                                            .to_owned(),
                                    );
                                }
                            }
                        }
                    }
                    publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        Some(&fuente.id),
                        &format!(
                            "{}: {}",
                            fuente.id,
                            resultado.message.as_deref().unwrap_or_default()
                        ),
                    );
                    registrar_accion(
                        identidad_del_trabajo.as_ref(),
                        accion,
                        &format!("{objetivo_del_trabajo}/{}", resultado.id),
                        &resultado.status,
                    );
                    control.elemento_terminado(resultado);
                }
                avisar_modelo(&estado);
                return;
            }

            // Después, el resultado por servicio y los reinicios de
            // lo que corría y cambió, en secuencia.
            let mut reiniciados = 0usize;
            let mut sin_cambio = 0usize;
            let mut descargados_parados = 0usize;
            let mut fallidos = 0usize;
            let mut observados = 0usize;
            for servicio in &servicios {
                let pendiente = ElementoTrabajo::pendiente(&servicio.id, &servicio.unit);
                let mut resultado = pendiente.clone();
                control.elemento_en_curso(&pendiente);

                let fallo: Option<(String, String)> = if let Some(bloqueo) = &servicio.blocker {
                    Some(bloqueo.clone())
                } else {
                    match resultados_fuente.get(&servicio.source_id) {
                        Some(Err((code, message))) => Some((
                            code.clone(),
                            format!(
                                "{} no se actualizó: {} falló ({message}); no se reinicia con una imagen a medias",
                                servicio.id, servicio.source_id
                            ),
                        )),
                        _ => None,
                    }
                };

                if let Some((code, message)) = fallo {
                    resultado.status = "error".to_owned();
                    resultado.code = Some(code);
                    resultado.message = Some(message);
                    fallidos += 1;
                } else {
                    let resuelto_despues =
                        resuelto(despues.as_ref(), servicio.source_image.as_deref());
                    let del_contenedor = contenedor_antes
                        .get(&servicio.id)
                        .cloned()
                        .flatten();
                    let resuelto_previo = resuelto_antes
                        .get(&servicio.id)
                        .cloned()
                        .flatten();
                    if servicio.running {
                        match (del_contenedor, resuelto_despues) {
                            (Some(actual), Some(nuevo)) if actual != nuevo => {
                                publicar_linea(
                                    &estado,
                                    &control,
                                    &destinos,
                                    Some(&servicio.id),
                                    &format!(
                                        "{} cambió de imagen: reiniciando {}",
                                        servicio.id, servicio.unit
                                    ),
                                );
                                match UnitName::parse(&servicio.unit) {
                                    Ok(unidad) => {
                                        match estado
                                            .systemd
                                            .action(&unidad, UnitAction::Restart)
                                            .await
                                        {
                                            Ok(estado_unidad) => {
                                                resultado.status = "ok".to_owned();
                                                resultado.code =
                                                    Some("updated_restarted".to_owned());
                                                resultado.active_state = Some(
                                                    estado_unidad
                                                        .active_state
                                                        .as_str()
                                                        .to_owned(),
                                                );
                                                let ventana =
                                                    estado.ajustes.actuales().rollback_window_minutes;
                                                let inspeccion = match &servicio.expected_name {
                                                    Some(nombre) => estado
                                                        .inspector_podman
                                                        .inspeccionar(nombre)
                                                        .await
                                                        .ok(),
                                                    None => None,
                                                };
                                                let ahora = ahora_ms();
                                                let armadas = armar_observaciones(
                                                    &estado.estado_actualizaciones,
                                                    &[ObservacionNueva {
                                                        service_id: servicio.id.clone(),
                                                        started_at_ms: ahora,
                                                        until_ms: ahora
                                                            + i64::from(ventana) * 60_000,
                                                        origin: "podpot".to_owned(),
                                                        container_id: inspeccion
                                                            .as_ref()
                                                            .map(|i| i.container_id.clone()),
                                                        restart_count: inspeccion
                                                            .as_ref()
                                                            .and_then(|i| i.restart_count),
                                                        candidate_image_id: None,
                                                        previous_image_id: None,
                                                        previous_image_digest: None,
                                                    }],
                                                );
                                                observados += armadas.len();
                                                estado
                                                    .despertar_vigilancia
                                                    .notify_one();
                                                resultado.message = Some(if armadas.is_empty() {
                                                    "actualizado y reiniciado con la imagen nueva"
                                                        .to_owned()
                                                } else {
                                                    format!(
                                                        "actualizado y reiniciado con la imagen nueva; observación abierta durante {ventana} minuto(s): si rompe dentro de la ventana, podpot volverá atrás solo"
                                                    )
                                                });
                                                reiniciados += 1;
                                            }
                                            Err(error) => {
                                                let (_, message) =
                                                    fallo_publicable(&error, &servicio.unit);
                                                resultado.status = "error".to_owned();
                                                resultado.code =
                                                    Some("restart_failed".to_owned());
                                                let ventana =
                                                    estado.ajustes.actuales().rollback_window_minutes;
                                                let ahora = ahora_ms();
                                                let armadas = armar_observaciones(
                                                    &estado.estado_actualizaciones,
                                                    &[ObservacionNueva {
                                                        service_id: servicio.id.clone(),
                                                        started_at_ms: ahora,
                                                        until_ms: ahora
                                                            + i64::from(ventana) * 60_000,
                                                        origin: "podpot".to_owned(),
                                                        container_id: None,
                                                        restart_count: None,
                                                        candidate_image_id: None,
                                                        previous_image_id: None,
                                                        previous_image_digest: None,
                                                    }],
                                                );
                                                observados += armadas.len();
                                                estado
                                                    .despertar_vigilancia
                                                    .notify_one();
                                                resultado.message = Some(format!(
                                                    "la imagen nueva está descargada pero {} no se pudo reiniciar: {message}; observación abierta: si la unidad queda fallida dentro de la ventana, podpot volverá atrás solo",
                                                    servicio.id
                                                ));
                                                fallidos += 1;
                                            }
                                        }
                                    }
                                    Err(error) => {
                                        let (_, message) =
                                            fallo_publicable(&error, &servicio.unit);
                                        resultado.status = "error".to_owned();
                                        resultado.code = Some("restart_failed".to_owned());
                                        resultado.message = Some(message);
                                        fallidos += 1;
                                    }
                                }
                            }
                            (Some(_), Some(_)) => {
                                resultado.status = "ok".to_owned();
                                resultado.code = Some("unchanged".to_owned());
                                resultado.message = Some(
                                    "sin cambio: ya corría la imagen resuelta".to_owned(),
                                );
                                sin_cambio += 1;
                            }
                            _ => {
                                resultado.status = "error".to_owned();
                                resultado.code = Some("digest_not_checkable".to_owned());
                                resultado.message = Some(format!(
                                    "no se pudo comprobar el digest de {}: no se reinicia a ciegas ni se finge sin cambio",
                                    servicio.id
                                ));
                                fallidos += 1;
                            }
                        }
                    } else {
                        match (resuelto_previo, resuelto_despues) {
                            (Some(a), Some(d)) if a != d => {
                                resultado.status = "ok".to_owned();
                                resultado.code =
                                    Some("downloaded_not_restarted".to_owned());
                                resultado.message = Some(
                                    "descargado sin reiniciar por estar parado: la tarjeta se queda parada"
                                        .to_owned(),
                                );
                                descargados_parados += 1;
                            }
                            (Some(_), Some(_)) => {
                                resultado.status = "ok".to_owned();
                                resultado.code = Some("unchanged".to_owned());
                                resultado.message = Some(
                                    "sin cambio y parado: no se levanta".to_owned(),
                                );
                                sin_cambio += 1;
                            }
                            _ => {
                                resultado.status = "ok".to_owned();
                                resultado.code =
                                    Some("downloaded_not_checkable".to_owned());
                                resultado.message = Some(
                                    "descargado sin poder comprobar si cambió y sin levantar lo parado"
                                        .to_owned(),
                                );
                                descargados_parados += 1;
                            }
                        }
                    }
                }

                publicar_linea(
                    &estado,
                    &control,
                    &destinos,
                    Some(&servicio.id),
                    &format!(
                        "{}: {}",
                        servicio.id,
                        resultado.message.as_deref().unwrap_or_default()
                    ),
                );
                registrar_accion(
                    identidad_del_trabajo.as_ref(),
                    accion,
                    &format!("{objetivo_del_trabajo}/{}", resultado.id),
                    &resultado.status,
                );
                control.elemento_terminado(resultado);
            }

            publicar_linea(
                &estado,
                &control,
                &destinos,
                None,
                &format!(
                    "Update de {} hecho: {reiniciados} reiniciado(s) con imagen nueva, {sin_cambio} sin cambio, {descargados_parados} descargado(s) sin reiniciar por estar parado(s) y {fallidos} fallido(s){}",
                    plan.target_name,
                    if observados > 0 {
                        "; observación abierta: el éxito no se cierra hasta que la ventana pase sin señal de fallo"
                    } else if reiniciados > 0 {
                        "; la imagen anterior queda guardada y protegida en limpieza"
                    } else {
                        ""
                    }
                ),
            );
            avisar_modelo(&estado);
        })
    });
    registrar_accion(identidad.as_ref(), accion, objetivo, "accepted");
    Ok(ApiResponse::new(trabajo)
        .con_estado(StatusCode::ACCEPTED)
        .into_response())
}

fn modo_global_valido(mode: &str) -> Result<(), AppError> {
    if matches!(mode, "selected" | "all_available") {
        Ok(())
    } else {
        Err(AppError::BadRequest(
            "el modo global es selected o all_available".to_owned(),
        ))
    }
}

/// `POST /api/v1/auto-update/update/plan` — plan global.
pub async fn plan_update_global(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    bytes: Bytes,
) -> Result<ApiResponse<PlanDeUpdate>, AppError> {
    let pedido: PedirPlanGlobal = serde_json::from_slice(&bytes)
        .map_err(|_| AppError::BadRequest("el cuerpo no es un plan global válido".to_owned()))?;
    modo_global_valido(&pedido.mode)?;
    let foto = construir(&state).await;
    let inventario = inventario_del_plan(&state).await;
    let resolucion = resolver_global(
        &state,
        &foto,
        inventario.as_ref(),
        &pedido.mode,
        &pedido.services,
    );
    responder_plan(identidad.as_ref(), &pedido.mode, resolucion)
}

/// `POST /api/v1/auto-update/update` — ejecuta lo confirmado.
pub async fn ejecutar_update_global(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado: ConfirmarGlobal = serde_json::from_slice(&bytes).map_err(|_| {
        AppError::BadRequest("el cuerpo no es una confirmación global válida".to_owned())
    })?;
    modo_global_valido(&confirmado.mode)?;
    let foto = construir(&state).await;
    let inventario = inventario_del_plan(&state).await;
    let resolucion = resolver_global(
        &state,
        &foto,
        inventario.as_ref(),
        &confirmado.mode,
        &confirmado.requested_services,
    );
    ejecutar(
        state,
        identidad,
        &confirmado.mode,
        ConfirmarUpdate {
            services: confirmado.confirmed_services,
            sources: confirmado.confirmed_sources,
            excluded: confirmado.confirmed_excluded,
            acknowledged_rollback_services: Vec::new(),
        },
        resolucion,
    )
}

/// El inventario para el plan, degradado a `None` si no responde.
async fn inventario_del_plan(state: &AppState) -> Option<Inventario> {
    state.inventario.inventario().await.ok()
}

/// `POST /api/v1/model/cards/{id}/update/plan` — el plan.
pub async fn plan_update_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
) -> Result<ApiResponse<PlanDeUpdate>, AppError> {
    let foto = construir(&state).await;
    let inventario = inventario_del_plan(&state).await;
    let resolucion = resolver_tarjeta(&state, &foto, inventario.as_ref(), &id)?;
    responder_plan(identidad.as_ref(), &id, resolucion)
}

/// `POST /api/v1/model/cards/{id}/update` — ejecuta lo confirmado.
pub async fn ejecutar_update_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado = cuerpo(&bytes)?;
    let foto = construir(&state).await;
    let inventario = inventario_del_plan(&state).await;
    let resolucion = resolver_tarjeta(&state, &foto, inventario.as_ref(), &id)?;
    ejecutar(state, identidad, &id, confirmado, resolucion)
}

/// `POST /api/v1/model/entities/{file}/update/plan` — la ficha.
pub async fn plan_update_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
) -> Result<ApiResponse<PlanDeUpdate>, AppError> {
    let foto = construir(&state).await;
    let inventario = inventario_del_plan(&state).await;
    let resolucion = resolver_entidad(&state, &foto, inventario.as_ref(), &archivo)?;
    responder_plan(identidad.as_ref(), &archivo, resolucion)
}

/// `POST /api/v1/model/entities/{file}/update` — la ficha ejecuta.
pub async fn ejecutar_update_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado = cuerpo(&bytes)?;
    let foto = construir(&state).await;
    let inventario = inventario_del_plan(&state).await;
    let resolucion = resolver_entidad(&state, &foto, inventario.as_ref(), &archivo)?;
    ejecutar(state, identidad, &archivo, confirmado, resolucion)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::podman::fake::{FakeDescarga, FakeInventario};
    use crate::podman::{ContenedorReal, ImagenReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus,
    };
    use crate::test_support::{
        Entorno, cookie_de_sesion_con_auth_time_hace, entorno_con_descarga,
        entorno_oidc_con_descarga, peticion_json, peticion_json_con_cookie,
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

    /// Un contenedor en marcha usando una imagen por identificador.
    fn contenedor(nombre: &str, imagen_id: &str) -> ContenedorReal {
        ContenedorReal {
            id: format!("id-{nombre}"),
            nombre: nombre.to_owned(),
            estado: "running".to_owned(),
            imagen_id: Some(imagen_id.to_owned()),
            ..ContenedorReal::default()
        }
    }

    /// Una imagen en disco con su etiqueta.
    fn imagen(id: &str, etiqueta: &str) -> ImagenReal {
        ImagenReal {
            id: id.to_owned(),
            etiquetas_repo: vec![etiqueta.to_owned()],
            digests: Vec::new(),
            ..ImagenReal::default()
        }
    }

    /// Escribe un archivo en la raíz del entorno.
    fn escribir(entorno: &Entorno, nombre: &str, contenido: &str) {
        std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
    }

    /// La foto con nginx viejo en uso por web y db.
    fn foto_vieja() -> Inventario {
        Inventario {
            contenedores: vec![
                contenedor("systemd-web", "sha256:vieja"),
                contenedor("systemd-db", "sha256:vieja"),
            ],
            imagenes: vec![imagen("sha256:vieja", "docker.io/library/nginx:latest")],
            ..Inventario::default()
        }
    }

    /// La foto tras descargar: la etiqueta resuelve a la nueva y
    /// los contenedores siguen con la vieja hasta reiniciar.
    fn foto_nueva() -> Inventario {
        Inventario {
            contenedores: vec![
                contenedor("systemd-web", "sha256:vieja"),
                contenedor("systemd-db", "sha256:vieja"),
            ],
            imagenes: vec![
                imagen("sha256:vieja", "docker.io/library/nginx:anterior"),
                imagen("sha256:nueva", "docker.io/library/nginx:latest"),
            ],
            ..Inventario::default()
        }
    }

    /// Monta la casa de registro: web y db con la misma imagen.
    async fn casa_registro(
        descarga: Arc<FakeDescarga>,
    ) -> (Entorno, Arc<FakeSystemd>, Arc<FakeInventario>) {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", true),
        ]));
        let inventario = Arc::new(FakeInventario::con(foto_vieja()));
        let entorno =
            entorno_con_descarga(systemd.clone(), inventario.clone(), descarga, &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        (entorno, systemd, inventario)
    }

    /// Pide el plan de Update de una tarjeta.
    async fn plan(entorno: &Entorno, tarjeta: &str) -> (StatusCode, Value) {
        peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/model/cards/{tarjeta}/update/plan"),
            json!({}),
        )
        .await
    }

    /// El cuerpo confirmado que sale de un plan enseñado.
    fn confirmado(plan: &Value) -> Value {
        json!({
            "services": plan["services"]
                .as_array()
                .expect("servicios del plan")
                .iter()
                .map(|servicio| servicio["service_id"].clone())
                .collect::<Vec<Value>>(),
            "sources": plan["sources"]
                .as_array()
                .expect("fuentes del plan")
                .iter()
                .map(|fuente| fuente["id"].clone())
                .collect::<Vec<Value>>(),
        })
    }

    /// Espera un trabajo por condición y lo devuelve entero.
    async fn esperar(entorno: &Entorno, cuerpo: &Value) -> Value {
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

    /// Ejecuta el Update confirmado de una tarjeta y lo espera.
    async fn ejecutar_y_esperar(entorno: &Entorno, tarjeta: &str, plan: &Value) -> Value {
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/model/cards/{tarjeta}/update"),
            confirmado(plan),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert_eq!(cuerpo["data"]["kind"], "update", "{cuerpo}");
        esperar(entorno, &cuerpo).await
    }

    /// El código de resultado de un elemento del trabajo.
    fn codigo(trabajo: &Value, elemento: &str) -> String {
        trabajo["data"]["elements"]
            .as_array()
            .expect("elementos")
            .iter()
            .find(|e| e["id"] == elemento)
            .and_then(|e| e["code"].as_str())
            .unwrap_or_default()
            .to_owned()
    }

    /// Cambiado que corría se reinicia; la misma imagen en dos
    /// servicios se descarga una sola vez.
    #[tokio::test]
    async fn cambiado_que_corria_se_reinicia_con_pull_deduplicado() {
        let descarga = Arc::new(FakeDescarga::new());
        let (entorno, systemd, inventario) = casa_registro(descarga.clone()).await;
        descarga.al_descargar("nginx", inventario, foto_nueva());

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["sources"].as_array().map(Vec::len), Some(1), "{plan}");
        assert_eq!(plan["sources"][0]["kind"], "registry");
        assert_eq!(
            plan["sources"][0]["id"],
            "registry:docker.io/library/nginx:latest"
        );
        assert_eq!(plan["services"][0]["running"], true, "{plan}");
        assert_eq!(plan["services"][0]["current_image_id"], "sha256:vieja");
        assert_eq!(plan["services"][0]["resolved_image_id"], "sha256:vieja");

        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(trabajo["data"]["outcome"], "ok", "{trabajo}");
        assert_eq!(codigo(&trabajo, "web.container"), "updated_restarted");
        assert_eq!(codigo(&trabajo, "db.container"), "updated_restarted");
        assert_eq!(descarga.pedidos(), ["nginx"], "un solo pull");
        let mut acciones = systemd.acciones_ejecutadas();
        acciones.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            acciones,
            [
                ("db.service".to_owned(), UnitAction::Restart),
                ("web.service".to_owned(), UnitAction::Restart),
            ]
        );
        assert!(
            trabajo["data"]["output"]
                .to_string()
                .contains("observación abierta: el éxito no se cierra"),
            "{trabajo}"
        );
    }

    /// Sin cambio de digest nada se reinicia.
    #[tokio::test]
    async fn sin_cambio_nada_se_reinicia() {
        let descarga = Arc::new(FakeDescarga::new());
        let (entorno, systemd, _inventario) = casa_registro(descarga.clone()).await;

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(trabajo["data"]["outcome"], "ok", "{trabajo}");
        assert_eq!(codigo(&trabajo, "web.container"), "unchanged");
        assert_eq!(codigo(&trabajo, "db.container"), "unchanged");
        assert!(systemd.acciones_ejecutadas().is_empty());
        assert_eq!(descarga.pedidos(), ["nginx"]);
    }

    /// Una tarjeta parada descarga y se queda parada.
    #[tokio::test]
    async fn parada_descargada_sin_levantarse() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            false,
        )]));
        let inventario = Arc::new(FakeInventario::con(Inventario {
            imagenes: vec![imagen("sha256:vieja", "docker.io/library/nginx:latest")],
            ..Inventario::default()
        }));
        let descarga = Arc::new(FakeDescarga::new());
        descarga.al_descargar(
            "nginx",
            inventario.clone(),
            Inventario {
                imagenes: vec![imagen("sha256:nueva", "docker.io/library/nginx:latest")],
                ..Inventario::default()
            },
        );
        let entorno = entorno_con_descarga(systemd.clone(), inventario, descarga, &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["services"][0]["running"], false);
        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(trabajo["data"]["outcome"], "ok", "{trabajo}");
        assert_eq!(
            codigo(&trabajo, "web.container"),
            "downloaded_not_restarted"
        );
        assert!(systemd.acciones_ejecutadas().is_empty());
    }

    /// Un pull fallido nombra su servicio y no detiene al resto.
    #[tokio::test]
    async fn pull_fallido_no_detiene_el_resto() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", true),
        ]));
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![
                contenedor("systemd-web", "sha256:vieja"),
                contenedor("systemd-db", "sha256:vieja"),
            ],
            imagenes: vec![
                imagen("sha256:vieja", "docker.io/library/nginx:latest"),
                imagen("sha256:vieja", "docker.io/library/redis:latest"),
            ],
            ..Inventario::default()
        }));
        let descarga = Arc::new(FakeDescarga::new());
        descarga.fallar("nginx");
        descarga.al_descargar(
            "redis",
            inventario.clone(),
            Inventario {
                contenedores: vec![
                    contenedor("systemd-web", "sha256:vieja"),
                    contenedor("systemd-db", "sha256:vieja"),
                ],
                imagenes: vec![
                    imagen("sha256:vieja", "docker.io/library/nginx:latest"),
                    imagen("sha256:nueva", "docker.io/library/redis:latest"),
                ],
                ..Inventario::default()
            },
        );
        let entorno = entorno_con_descarga(systemd.clone(), inventario, descarga, &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=redis\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(trabajo["data"]["outcome"], "partial", "{trabajo}");
        assert_eq!(codigo(&trabajo, "web.container"), "pull_failed");
        assert_eq!(codigo(&trabajo, "db.container"), "updated_restarted");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("db.service".to_owned(), UnitAction::Restart)],
            "el fallido no se reinicia con una imagen a medias"
        );
    }

    /// `AuthFile=` bloquea su servicio con la salida dicha y el
    /// pull ni se pide; el otro servicio se actualiza.
    #[tokio::test]
    async fn auth_file_bloquea_su_servicio_sin_pedir_el_pull() {
        let descarga = Arc::new(FakeDescarga::new());
        let (entorno, _systemd, inventario) = casa_registro(descarga.clone()).await;
        descarga.al_descargar("nginx", inventario, foto_nueva());
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=privada.example.com/app:latest\nAuthFile=/run/secrets/auth.json\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        let web = plan["services"]
            .as_array()
            .expect("servicios")
            .iter()
            .find(|s| s["service_id"] == "web.container")
            .expect("web en el plan");
        assert_eq!(web["blocker"]["code"], "auth_file_not_inherited", "{web}");
        assert!(
            web["blocker"]["message"]
                .as_str()
                .is_some_and(|m| m.contains("declara un .image")),
            "{web}"
        );

        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(trabajo["data"]["outcome"], "partial", "{trabajo}");
        assert_eq!(codigo(&trabajo, "web.container"), "auth_file_not_inherited");
        assert_eq!(codigo(&trabajo, "db.container"), "updated_restarted");
        assert_eq!(descarga.pedidos(), ["nginx"], "el bloqueado no se pide");
    }

    /// Una fuente `.image` compartida que falla se atribuye a
    /// cada servicio dependiente sin reiniciar ninguno.
    #[tokio::test]
    async fn fuente_image_compartida_fallida_se_atribuye_a_sus_servicios() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", true),
            unidad("app-image.service", "app.image", false),
        ]));
        systemd.fallar_al_accionar("app-image.service");
        let inventario = Arc::new(FakeInventario::con(foto_vieja()));
        let descarga = Arc::new(FakeDescarga::new());
        let entorno =
            entorno_con_descarga(systemd.clone(), inventario, descarga.clone(), &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=app.image\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=app.image\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "app.image",
            "[Image]\nImage=docker.io/library/nginx:latest\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["sources"].as_array().map(Vec::len), Some(1), "{plan}");
        assert_eq!(plan["sources"][0]["kind"], "image");
        assert_eq!(plan["sources"][0]["unit"], "app-image.service");

        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(trabajo["data"]["outcome"], "failed", "{trabajo}");
        assert_eq!(codigo(&trabajo, "web.container"), "image_failed");
        assert_eq!(codigo(&trabajo, "db.container"), "image_failed");
        assert!(
            !systemd
                .acciones_ejecutadas()
                .iter()
                .any(|(unidad, _)| unidad == "web.service" || unidad == "db.service"),
            "ningún dependiente se reinicia"
        );
        assert!(descarga.pedidos().is_empty(), "la vía .image no hace pull");
    }

    /// Digest no comprobable en marcha no reinicia y se dice,
    /// aunque la fuente `.build` sí se ejecutó.
    #[tokio::test]
    async fn no_comprobable_no_reinicia_a_ciegas() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("app-build.service", "app.build", false),
        ]));
        let entorno = entorno_con_descarga(
            systemd.clone(),
            Arc::new(FakeInventario::caido()),
            Arc::new(FakeDescarga::new()),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=app.build\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "app.build",
            "[Build]\nFile=Containerfile\nImageTag=localhost/app:latest\n",
        );
        escribir(&entorno, "Containerfile", "FROM scratch\n");

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert!(
            cuerpo["data"]["warnings"]
                .to_string()
                .contains("digest no se podrá comprobar"),
            "{cuerpo}"
        );
        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(codigo(&trabajo, "web.container"), "digest_not_checkable");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("app-build.service".to_owned(), UnitAction::Restart)],
            "la fuente se construyó y el servicio no se tocó"
        );
    }

    /// Imagen local ya construida: Update la aplica reiniciando
    /// sin descargar nada.
    #[tokio::test]
    async fn imagen_local_cambiada_se_aplica_sin_descargar() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            true,
        )]));
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![contenedor("systemd-web", "sha256:vieja")],
            imagenes: vec![imagen("sha256:nueva", "localhost/app:latest")],
            ..Inventario::default()
        }));
        let descarga = Arc::new(FakeDescarga::new());
        let entorno =
            entorno_con_descarga(systemd.clone(), inventario, descarga.clone(), &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=localhost/app:latest\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["sources"][0]["kind"], "local");
        let trabajo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(codigo(&trabajo, "web.container"), "updated_restarted");
        assert!(descarga.pedidos().is_empty());
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("web.service".to_owned(), UnitAction::Restart)]
        );
    }

    /// Membresía cambiada desde el plan: bloquea sin descargar.
    #[tokio::test]
    async fn plan_cambiado_bloquea_sin_descargar() {
        let descarga = Arc::new(FakeDescarga::new());
        let (entorno, _systemd, _inventario) = casa_registro(descarga.clone()).await;

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        escribir(
            &entorno,
            "otro.container",
            "[Container]\nImage=redis\nLabel=podpot.stack=web\n",
        );
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/update",
            confirmado(&cuerpo["data"]),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "update_plan_changed", "{cuerpo}");
        assert!(descarga.pedidos().is_empty());
    }

    /// Referencia rota: el plan entero se bloquea y ejecutar
    /// contesta el bloqueo sin tocar nada.
    #[tokio::test]
    async fn referencia_rota_bloquea_el_plan_entero() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            true,
        )]));
        let entorno = entorno_con_descarga(
            systemd,
            Arc::new(FakeInventario::con(Inventario::default())),
            Arc::new(FakeDescarga::new()),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=missing.image\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], false, "{cuerpo}");
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/update",
            confirmado(&cuerpo["data"]),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "update_blocked", "{cuerpo}");
    }

    /// La ficha del `.image` descarga sin reiniciar servicios y
    /// lo que no es `.image` contesta `404`.
    #[tokio::test]
    async fn ficha_image_descarga_sin_reiniciar() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("app-image.service", "app.image", false),
        ]));
        let inventario = Arc::new(FakeInventario::con(foto_vieja()));
        let entorno = entorno_con_descarga(
            systemd.clone(),
            inventario,
            Arc::new(FakeDescarga::new()),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=app.image\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "app.image",
            "[Image]\nImage=docker.io/library/nginx:latest\n",
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/update/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/app.image/update/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["target_type"], "entity");
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["services"][0]["service_id"], "web.container");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/app.image/update",
            confirmado(plan),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        let trabajo = esperar(&entorno, &cuerpo).await;
        assert_eq!(trabajo["data"]["outcome"], "ok", "{trabajo}");
        assert_eq!(codigo(&trabajo, "app.image"), "unchanged");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("app-image.service".to_owned(), UnitAction::Restart)],
            "solo la unidad del .image, ningún servicio"
        );
    }

    /// La propia en marcha avisa del corte y pide
    /// reautenticación reciente ya en el plan.
    #[tokio::test]
    async fn la_propia_en_marcha_pide_reautenticacion_en_el_plan() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "podpot.service",
            "podpot.container",
            true,
        )]));
        let entorno = entorno_oidc_con_descarga(
            systemd,
            Arc::new(FakeInventario::con(Inventario {
                contenedores: vec![contenedor("systemd-podpot", "sha256:vieja")],
                imagenes: vec![imagen("sha256:vieja", "docker.io/library/nginx:latest")],
                ..Inventario::default()
            })),
            Arc::new(FakeDescarga::new()),
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(
            &entorno,
            "podpot.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=podpot\n",
        );

        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Apodpot/update/plan",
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
            "/api/v1/model/cards/label%3Apodpot/update/plan",
            &reciente,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["requires_reauth"], true, "{cuerpo}");
        assert!(
            cuerpo["data"]["warnings"]
                .to_string()
                .contains("el panel se cortará unos segundos"),
            "{cuerpo}"
        );
    }
    /// Global entre tarjetas: fuente compartida una vez,
    /// parada sin levantar, AuthFile bloqueado dicho y
    /// resumen parcial con anterior guardada.
    #[tokio::test]
    async fn global_entre_tarjetas_con_parada_y_parcial() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", false),
            unidad("roto.service", "roto.container", true),
        ]));
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![
                contenedor("systemd-web", "sha256:vieja"),
                contenedor("systemd-roto", "sha256:redis-vieja"),
            ],
            imagenes: vec![
                imagen("sha256:vieja", "docker.io/library/nginx:latest"),
                imagen("sha256:redis-vieja", "docker.io/library/redis:latest"),
            ],
            ..Inventario::default()
        }));
        let descarga = Arc::new(FakeDescarga::new());
        descarga.al_descargar(
            "nginx",
            inventario.clone(),
            Inventario {
                contenedores: vec![
                    contenedor("systemd-web", "sha256:vieja"),
                    contenedor("systemd-roto", "sha256:redis-vieja"),
                ],
                imagenes: vec![
                    imagen("sha256:vieja", "docker.io/library/nginx:anterior"),
                    imagen("sha256:nueva", "docker.io/library/nginx:latest"),
                    imagen("sha256:redis-vieja", "docker.io/library/redis:latest"),
                ],
                ..Inventario::default()
            },
        );
        let entorno =
            entorno_con_descarga(systemd.clone(), inventario, descarga.clone(), &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=otra\n",
        );
        escribir(
            &entorno,
            "roto.container",
            "[Container]\nImage=docker.io/library/redis:latest\nAuthFile=/run/secrets/auth\nLabel=podpot.stack=roto\n",
        );

        let pedidos = json!(["web.container", "db.container", "roto.container"]);
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/update/plan",
            json!({"mode": "selected", "services": pedidos}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["mode"], "selected", "{plan}");
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["requires_reauth"], false, "{plan}");
        assert_eq!(plan["sources"].as_array().map(Vec::len), Some(2), "{plan}");
        let roto = plan["services"]
            .as_array()
            .expect("servicios")
            .iter()
            .find(|s| s["service_id"] == "roto.container")
            .expect("roto en el plan");
        assert_eq!(roto["blocker"]["code"], "auth_file_not_inherited", "{plan}");

        // Plan cambiado: confirmar de menos bloquea sin descargar.
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/update",
            json!({
                "mode": "selected",
                "requested_services": pedidos,
                "confirmed_services": ["web.container"],
                "confirmed_sources": [],
                "confirmed_excluded": []
            }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "update_plan_changed", "{cuerpo}");
        assert!(descarga.pedidos().is_empty(), "sin descargar");

        let confirmado_global = json!({
            "mode": "selected",
            "requested_services": pedidos,
            "confirmed_services": plan["services"].as_array().expect("servicios").iter().map(|s| s["service_id"].clone()).collect::<Vec<Value>>(),
            "confirmed_sources": plan["sources"].as_array().expect("fuentes").iter().map(|f| f["id"].clone()).collect::<Vec<Value>>(),
            "confirmed_excluded": []
        });
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/update",
            confirmado_global,
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        let trabajo = esperar(&entorno, &cuerpo).await;
        assert_eq!(trabajo["data"]["outcome"], "partial", "{trabajo}");
        assert_eq!(codigo(&trabajo, "web.container"), "updated_restarted");
        assert_eq!(codigo(&trabajo, "db.container"), "downloaded_not_restarted");
        assert_eq!(
            codigo(&trabajo, "roto.container"),
            "auth_file_not_inherited"
        );
        assert_eq!(descarga.pedidos(), ["nginx"], "fuente compartida una vez");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("web.service".to_owned(), UnitAction::Restart)],
            "la parada no se levanta"
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::GET,
            "/api/v1/auto-update/check",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let anteriores = cuerpo["data"]["previous_images"]
            .as_array()
            .expect("anteriores guardadas");
        let web = anteriores
            .iter()
            .find(|a| a["service_id"] == "web.container")
            .expect("anterior de web");
        assert_eq!(web["previous_image_id"], "sha256:vieja", "{cuerpo}");
        assert_eq!(web["candidate_image_id"], "sha256:nueva", "{cuerpo}");
        assert_eq!(web["origin"], "selected", "{cuerpo}");
    }

    /// Todo lo disponible no arrastra la propia.
    #[tokio::test]
    async fn todo_disponible_no_arrastra_la_propia() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("podpot.service", "podpot.container", true),
            unidad("web.service", "web.container", true),
        ]));
        let entorno = entorno_con_descarga(
            systemd,
            Arc::new(FakeInventario::con(Inventario {
                contenedores: vec![
                    contenedor("systemd-podpot", "sha256:vieja"),
                    contenedor("systemd-web", "sha256:vieja"),
                ],
                imagenes: vec![imagen("sha256:vieja", "docker.io/library/nginx:latest")],
                ..Inventario::default()
            })),
            Arc::new(FakeDescarga::new()),
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(
            &entorno,
            "podpot.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=podpot\n",
        );
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        // Marca disponible anotada para las dos.
        let resultados: Vec<crate::comprobacion::ResultadoServicio> =
            ["podpot.container", "web.container"]
                .iter()
                .map(|id| crate::comprobacion::ResultadoServicio {
                    service_id: (*id).to_owned(),
                    service_name: id.trim_end_matches(".container").to_owned(),
                    card_id: "label:x".to_owned(),
                    card_name: "x".to_owned(),
                    unit: "x.service".to_owned(),
                    declared_image: Some("nginx".to_owned()),
                    source_kind: "registry".to_owned(),
                    status: "available".to_owned(),
                    code: Some("new_digest".to_owned()),
                    message: "hay digest nuevo".to_owned(),
                    remedy: None,
                    remote_digest: Some("sha256:nuevo".to_owned()),
                    current_image_id: Some("sha256:vieja".to_owned()),
                    current_image_digest: None,
                    resolved_image_id: Some("sha256:vieja".to_owned()),
                    checked_at_ms: 1,
                    previous_image_saved: false,
                    reverted: false,
                    rollback_blocked_until_ms: None,
                })
                .collect();
        crate::comprobacion::anotar(
            &entorno.state().estado_actualizaciones,
            "manual",
            &resultados,
            1,
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/update/plan",
            json!({"mode": "all_available", "services": []}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["requires_reauth"], false, "{plan}");
        let servicios: Vec<&str> = plan["services"]
            .as_array()
            .expect("servicios")
            .iter()
            .filter_map(|s| s["service_id"].as_str())
            .collect();
        assert_eq!(servicios, ["web.container"], "{plan}");
        assert_eq!(
            plan["excluded"][0]["service_id"], "podpot.container",
            "{plan}"
        );
        assert_eq!(plan["excluded"][0]["code"], "self_not_dragged", "{plan}");
    }
}

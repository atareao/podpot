//! Las rutas de vuelta atrás manual y su descarte.
//!
//! `POST /api/v1/model/entities/{file}/rollback/plan` resuelve
//! el plan exacto contra el modelo reconstruido sin tocar
//! nada y `POST .../rollback` ejecuta solo la lista
//! confirmada como trabajo: reetiqueta la imagen anterior
//! anotada con la referencia efectiva declarada por la API de
//! Podman, sin editar el Quadlet, anota la revertida con el
//! bloqueo de la candidata y reinicia solo lo que corría. El
//! descarte vive en `.../rollback/discard/plan|discard`:
//! reetiqueta la candidata como declarada si sigue en disco,
//! sin reiniciar, y libera la protección en limpieza.
//!
//! La referencia es compartida por todos los servicios cuya
//! fuente efectiva normalizada casa: el plan los lista todos
//! y bloquea si alguno no entra —sin anotación, con anterior
//! o candidata distintas, con la imagen declarada cambiada,
//! bloqueado en el modelo o ya revertido en otro estado—,
//! porque reetiquetar toca el almacén común. Un servicio
//! parado se reetiqueta y queda pendiente de arranque, sin
//! levantarlo. Plan y ejecución piden reautenticación
//! reciente y cada servicio se registra sin contenido ni
//! secretos; la salida se mezcla en el flujo de cada tarjeta
//! afectada.
//!
//! El bloqueo no gobierna el temporizador nativo: si la
//! política efectiva sigue activa, el plan lo avisa con la
//! salida de quitar la política o parar el temporizador. No
//! La automática de la vigilancia reutiliza esta misma
//! resolución y este mismo trabajo con actor `podpot` y sin
//! reautenticación —no hay persona—: no hay un segundo
//! mecanismo que pueda divergir del manual.

use std::collections::BTreeSet;

use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::api::borrado::BloqueoDelPlan;
use crate::api::modelo::{construir, fallo_publicable, unidades_de_tarjeta};
use crate::api::response::ApiResponse;
use crate::api::update::fuente_de_servicio;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::comprobacion::{
    ImagenAnteriorGuardada, ahora_ms, anotaciones, bloqueo_vigente, cerrar_observaciones,
    descartar_vuelta_atras, imagen_en_disco, marcar_revertidas, observacion_vigente,
    proteccion_hasta_ms, proteccion_vigente,
};
use crate::error::AppError;
use crate::modelo::{InstantaneaModelo, Servicio, normalizar_imagen};
use crate::podman::{Inventario, PodmanError};
use crate::state::AppState;
use crate::systemd::{UnitAction, UnitName};
use crate::trabajos::{ControlTrabajo, ElementoTrabajo, NuevoTrabajo};

/// Un servicio dentro del plan de vuelta atrás.
#[derive(Debug, Clone, Serialize)]
pub struct ServicioDeVuelta {
    /// Archivo `.container` del servicio.
    pub service_id: String,
    /// Nombre visible del servicio.
    pub service_name: String,
    /// Tarjeta del servicio.
    pub card_id: String,
    /// Nombre de la tarjeta.
    pub card_name: String,
    /// Unidad del servicio.
    pub unit: String,
    /// Si corre ahora y se reiniciaría al volver atrás.
    pub running: bool,
    /// Si es la propia de podpot.
    pub protected: bool,
    /// Estado visible del servicio en el modelo.
    pub state: String,
    /// Bloqueo de este servicio, si no entra.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker: Option<BloqueoDelPlan>,
}

/// El plan exacto de vuelta atrás o de descarte.
#[derive(Debug, Clone, Serialize)]
pub struct PlanDeVueltaAtras {
    /// Siempre `entity`: se pide desde la ficha del servicio.
    pub target_type: String,
    /// Archivo del servicio objetivo.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// `rollback` o `discard`.
    pub mode: String,
    /// Referencia efectiva que se reetiquetaría.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Identificador de la imagen anterior anotada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_image_id: Option<String>,
    /// Identificador de la candidata anotada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_image_id: Option<String>,
    /// Digest de la candidata anotada, nombrada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_digest: Option<String>,
    /// Todos los que comparten la referencia, objetivo primero.
    pub services: Vec<ServicioDeVuelta>,
    /// Avisos que no bloquean, dichos antes de confirmar.
    pub warnings: Vec<String>,
    /// Bloqueos que impiden ejecutar el plan entero.
    pub blockers: Vec<BloqueoDelPlan>,
    /// Si el plan se puede ejecutar tal cual se enseña.
    pub executable: bool,
    /// Plan y ejecución piden reautenticación reciente.
    pub requires_reauth: bool,
    /// Protección en limpieza hasta, si hay anotación vigente.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protection_until_ms: Option<i64>,
    /// Bloqueo de la candidata hasta, si ya está revertido.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_until_ms: Option<i64>,
}

/// La lista confirmada que la ejecución devuelve.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmarVuelta {
    confirmed_services: Vec<String>,
}

/// Qué se resuelve: volver atrás o descartar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modo {
    Vuelta,
    Descarte,
}

impl Modo {
    fn como_str(self) -> &'static str {
        match self {
            Modo::Vuelta => "rollback",
            Modo::Descarte => "discard",
        }
    }

    fn accion(self) -> &'static str {
        match self {
            Modo::Vuelta => "rollback",
            Modo::Descarte => "rollback-discard",
        }
    }

    fn accion_plan(self) -> &'static str {
        match self {
            Modo::Vuelta => "rollback-plan",
            Modo::Descarte => "rollback-discard-plan",
        }
    }
}

/// Un servicio resuelto para ejecutar sin la foto que lo aprobó.
#[derive(Debug, Clone)]
struct ServicioInterno {
    id: String,
    unit: String,
    running: bool,
    card_id: String,
}

/// Lo resuelto contra el modelo para planificar o ejecutar.
struct Resolucion {
    plan: PlanDeVueltaAtras,
    servicios: Vec<ServicioInterno>,
    referencia: Option<String>,
    /// Imagen a reetiquetar: anterior o candidata en disco.
    imagen_a_reetiquetar: Option<String>,
    destinos: Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)>,
}

fn bloqueo(code: &str, message: String) -> BloqueoDelPlan {
    BloqueoDelPlan {
        code: code.to_owned(),
        message,
        file_name: None,
        used_by: Vec::new(),
    }
}

fn en_marcha(servicio: &Servicio) -> bool {
    matches!(
        servicio.state.as_str(),
        "running" | "starting" | "restarting"
    ) || servicio.podman.state.as_deref() == Some("running")
}

/// La referencia efectiva de un servicio: la de su fuente
/// —registro o local, o la resultante de `.image`/`.build`—,
/// nunca el nombre del archivo del recurso.
fn referencia_efectiva(foto: &InstantaneaModelo, servicio: &Servicio) -> Option<String> {
    let (_, _, imagen, _) = fuente_de_servicio(foto, servicio);
    imagen.filter(|imagen| !imagen.trim().is_empty())
}

/// Si la referencia está fijada por digest: reetiquetar no
/// cambia lo que el Quadlet resuelve al arrancar.
fn fijada_por_digest(referencia: &str) -> bool {
    referencia.contains('@')
}

/// Resuelve el plan contra la foto, sin tocar nada.
fn resolver(
    state: &AppState,
    foto: &InstantaneaModelo,
    inventario: Option<&Inventario>,
    archivo: &str,
    modo: Modo,
) -> Result<Resolucion, AppError> {
    let objetivo = foto
        .services
        .iter()
        .find(|servicio| servicio.id == archivo)
        .ok_or_else(|| AppError::NotFound(format!("el servicio `{archivo}` no existe")))?;
    let ajustes = state.ajustes.actuales();
    let plazo = ajustes.rollback_retention_days;
    let ahora = ahora_ms();
    let anotadas = anotaciones(&state.estado_actualizaciones);
    let referencia = referencia_efectiva(foto, objetivo);
    let clave = referencia.as_deref().map(normalizar_imagen);

    // Todos los que comparten la referencia efectiva: el
    // reetiquetado les cambia la imagen resuelta a todos.
    let mut compartidos: Vec<&Servicio> = foto
        .services
        .iter()
        .filter(|servicio| {
            clave.is_some()
                && referencia_efectiva(foto, servicio)
                    .as_deref()
                    .map(normalizar_imagen)
                    .as_ref()
                    == clave.as_ref()
        })
        .collect();
    compartidos.sort_by(|a, b| {
        (b.id == archivo)
            .cmp(&(a.id == archivo))
            .then_with(|| a.card_name.cmp(&b.card_name))
            .then_with(|| a.id.cmp(&b.id))
    });
    if compartidos.is_empty() {
        compartidos.push(objetivo);
    }

    let anotacion_objetivo = anotadas.get(archivo);
    let mut bloqueos: Vec<BloqueoDelPlan> = Vec::new();
    let mut avisos: Vec<String> = Vec::new();

    if state.estado_actualizaciones.ilegible() {
        bloqueos.push(bloqueo(
            "update_state_unreadable",
            "el estado de actualizaciones no se pudo leer: no se reetiqueta a ciegas; revisa el estado en Ajustes"
                .to_owned(),
        ));
    } else if let Some(degradado) = state.estado_actualizaciones.resumen().read_only {
        bloqueos.push(bloqueo(
            "update_state_unwritable",
            format!(
                "no se puede anotar la vuelta atrás en el estado: {}. Montaje que falta: {}",
                degradado.reason, degradado.missing_mount
            ),
        ));
    }
    match &referencia {
        None => bloqueos.push(bloqueo(
            "no_image_declared",
            format!("{archivo} no declara imagen efectiva que reetiquetar"),
        )),
        Some(referencia) if fijada_por_digest(referencia) => bloqueos.push(bloqueo(
            "digest_pinned",
            format!(
                "la referencia {referencia} está fijada por digest: reetiquetar no cambia lo que el Quadlet resuelve; edita el Quadlet si quieres otra imagen"
            ),
        )),
        Some(_) => {}
    }
    if inventario.is_none() {
        bloqueos.push(bloqueo(
            "podman_unavailable",
            "Podman no respondió: sin inventario no se confirma que la imagen anotada siga en disco"
                .to_owned(),
        ));
    }

    // La anotación del objetivo manda; sin ella no hay vuelta.
    let Some(anotacion) = anotacion_objetivo else {
        bloqueos.push(bloqueo(
            "no_previous_image",
            format!(
                "{archivo} no tiene imagen anterior anotada de una actualización por podpot: no hay vuelta atrás que ofrecer"
            ),
        ));
        return Ok(resolucion_bloqueada(
            foto,
            objetivo,
            &compartidos,
            modo,
            referencia,
            None,
            bloqueos,
            avisos,
        ));
    };
    if anotacion.previous_image_id.is_none() && anotacion.previous_image_digest.is_none() {
        bloqueos.push(bloqueo(
            "no_previous_image",
            format!(
                "{archivo} no tiene imagen anterior anotada de una actualización por podpot: no hay vuelta atrás que ofrecer"
            ),
        ));
    }
    if modo == Modo::Vuelta && bloqueo_vigente(anotacion, ahora) {
        bloqueos.push(bloqueo(
            "already_reverted",
            format!(
                "{archivo} ya está revertido y su candidata sigue bloqueada: descarta la vuelta atrás o espera a que caduque el plazo"
            ),
        ));
    }
    if modo == Modo::Vuelta && !proteccion_vigente(anotacion, plazo, ahora) {
        bloqueos.push(bloqueo(
            "rollback_expired",
            format!(
                "el plazo de vuelta atrás de {archivo} caducó: la anterior ya no se protege en limpieza"
            ),
        ));
    }

    // Cada compartido entra con la misma anotación o bloquea.
    let mut servicios_plan: Vec<ServicioDeVuelta> = Vec::new();
    for servicio in &compartidos {
        let mut bloqueo_servicio: Option<BloqueoDelPlan> = None;
        let suya = anotadas.get(&servicio.id);
        match suya {
            None => {
                bloqueo_servicio = Some(bloqueo(
                    "shared_without_annotation",
                    format!(
                        "{} comparte la referencia pero no tiene imagen anterior anotada: no entra y el plan entero bloquea",
                        servicio.id
                    ),
                ));
            }
            Some(suya) => {
                if suya.previous_image_id != anotacion.previous_image_id
                    || suya.previous_image_digest != anotacion.previous_image_digest
                    || suya.candidate_image_id != anotacion.candidate_image_id
                    || suya.candidate_digest != anotacion.candidate_digest
                {
                    bloqueo_servicio = Some(bloqueo(
                        "shared_annotation_mismatch",
                        format!(
                            "{} comparte la referencia pero su anterior o su candidata anotadas difieren de las de {archivo}: no se elige una a ciegas",
                            servicio.id
                        ),
                    ));
                } else if suya.declared_image.is_some() && suya.declared_image != servicio.image {
                    bloqueo_servicio = Some(bloqueo(
                        "declared_image_changed",
                        format!(
                            "la imagen declarada de {} cambió desde la actualización anotada: la vuelta atrás ya no casa",
                            servicio.id
                        ),
                    ));
                } else if modo == Modo::Vuelta && bloqueo_vigente(suya, ahora) {
                    bloqueo_servicio = Some(bloqueo(
                        "already_reverted",
                        format!(
                            "{} ya está revertido en otro estado: el plan entero bloquea",
                            servicio.id
                        ),
                    ));
                }
            }
        }
        if bloqueo_servicio.is_none() && servicio.blocked {
            bloqueo_servicio = Some(bloqueo(
                "service_blocked",
                format!(
                    "{} está bloqueado en el modelo por una discrepancia: resuélvela antes de reetiquetar",
                    servicio.id
                ),
            ));
        }
        if bloqueo_servicio.is_none() && servicio.protected && servicio.id != archivo {
            bloqueo_servicio = Some(bloqueo(
                "self_shared",
                "la propia de podpot entra solo por compartir la referencia: no se reetiqueta arrastrada; pide la vuelta atrás desde su ficha"
                    .to_owned(),
            ));
        }
        if let Some(bloqueo_servicio) = &bloqueo_servicio {
            bloqueos.push(bloqueo_servicio.clone());
        }
        servicios_plan.push(ServicioDeVuelta {
            service_id: servicio.id.clone(),
            service_name: servicio.name.clone(),
            card_id: servicio.card_id.clone(),
            card_name: servicio.card_name.clone(),
            unit: servicio.systemd.expected_unit.clone(),
            running: en_marcha(servicio),
            protected: servicio.protected,
            state: servicio.state.clone(),
            blocker: bloqueo_servicio,
        });
    }

    // La imagen a reetiquetar tiene que seguir en disco.
    let mut imagen_a_reetiquetar: Option<String> = None;
    if let Some(inventario) = inventario {
        match modo {
            Modo::Vuelta => {
                imagen_a_reetiquetar = imagen_en_disco(
                    inventario,
                    anotacion.previous_image_id.as_deref(),
                    anotacion.previous_image_digest.as_deref(),
                    &anotacion.previous_repo_digests,
                );
                if imagen_a_reetiquetar.is_none()
                    && (anotacion.previous_image_id.is_some()
                        || anotacion.previous_image_digest.is_some())
                {
                    bloqueos.push(bloqueo(
                        "previous_missing",
                        "la imagen anterior anotada ya no está en disco: no hay vuelta atrás posible"
                            .to_owned(),
                    ));
                }
            }
            Modo::Descarte => {
                imagen_a_reetiquetar = imagen_en_disco(
                    inventario,
                    anotacion.candidate_image_id.as_deref(),
                    anotacion.candidate_digest.as_deref(),
                    &[],
                );
                if imagen_a_reetiquetar.is_none() {
                    avisos.push(
                        "la candidata anotada ya no está en disco: se descarta la vuelta atrás sin reetiquetar nada"
                            .to_owned(),
                    );
                }
            }
        }
    }

    // Avisos honestos antes de confirmar.
    if compartidos.len() > 1 {
        avisos.push(format!(
            "la referencia {} la comparten {} servicios: reetiquetar les cambia la imagen resuelta a todos",
            referencia.as_deref().unwrap_or_default(),
            compartidos.len()
        ));
    }
    for servicio in &compartidos {
        if servicio.protected && servicio.id == archivo {
            avisos.push(
                "es la propia de podpot: volver atrás la reinicia si corre y el panel se corta unos segundos"
                    .to_owned(),
            );
        }
        if modo == Modo::Vuelta && !en_marcha(servicio) {
            avisos.push(format!(
                "{} está parado: se reetiqueta y queda pendiente de arranque, sin levantarlo",
                servicio.id
            ));
        }
        if matches!(
            servicio.auto_update_policy.effective.as_deref(),
            Some("registry") | Some("local")
        ) {
            avisos.push(format!(
                "la política efectiva de {} sigue activa y el temporizador nativo de Podman no obedece el bloqueo de podpot: puede reintentar la candidata; quita la política o para el temporizador si no quieres que lo haga",
                servicio.id
            ));
        }
    }
    if modo == Modo::Descarte {
        avisos.push(
            "descartar libera la protección en limpieza y, si la candidata sigue en disco, la reetiqueta como declarada sin reiniciar nada"
                .to_owned(),
        );
    }

    let destinos = destinos_de(foto, &compartidos);
    Ok(Resolucion {
        plan: PlanDeVueltaAtras {
            target_type: "entity".to_owned(),
            target_id: archivo.to_owned(),
            target_name: objetivo.name.clone(),
            mode: modo.como_str().to_owned(),
            reference: referencia.clone(),
            previous_image_id: anotacion.previous_image_id.clone(),
            candidate_image_id: anotacion.candidate_image_id.clone(),
            candidate_digest: anotacion.candidate_digest.clone(),
            services: servicios_plan,
            warnings: avisos,
            executable: bloqueos.is_empty(),
            blockers: bloqueos,
            requires_reauth: true,
            protection_until_ms: proteccion_hasta_ms(anotacion, plazo),
            blocked_until_ms: anotacion.rollback_blocked_until_ms,
        },
        servicios: compartidos
            .iter()
            .map(|servicio| ServicioInterno {
                id: servicio.id.clone(),
                unit: servicio.systemd.expected_unit.clone(),
                running: en_marcha(servicio),
                card_id: servicio.card_id.clone(),
            })
            .collect(),
        referencia,
        imagen_a_reetiquetar,
        destinos,
    })
}

/// Resolución bloqueada sin anotación del objetivo.
#[allow(clippy::too_many_arguments)]
fn resolucion_bloqueada(
    foto: &InstantaneaModelo,
    objetivo: &Servicio,
    compartidos: &[&Servicio],
    modo: Modo,
    referencia: Option<String>,
    anotacion: Option<&ImagenAnteriorGuardada>,
    bloqueos: Vec<BloqueoDelPlan>,
    avisos: Vec<String>,
) -> Resolucion {
    let destinos = destinos_de(foto, compartidos);
    Resolucion {
        plan: PlanDeVueltaAtras {
            target_type: "entity".to_owned(),
            target_id: objetivo.id.clone(),
            target_name: objetivo.name.clone(),
            mode: modo.como_str().to_owned(),
            reference: referencia.clone(),
            previous_image_id: anotacion.and_then(|a| a.previous_image_id.clone()),
            candidate_image_id: anotacion.and_then(|a| a.candidate_image_id.clone()),
            candidate_digest: anotacion.and_then(|a| a.candidate_digest.clone()),
            services: compartidos
                .iter()
                .map(|servicio| ServicioDeVuelta {
                    service_id: servicio.id.clone(),
                    service_name: servicio.name.clone(),
                    card_id: servicio.card_id.clone(),
                    card_name: servicio.card_name.clone(),
                    unit: servicio.systemd.expected_unit.clone(),
                    running: en_marcha(servicio),
                    protected: servicio.protected,
                    state: servicio.state.clone(),
                    blocker: None,
                })
                .collect(),
            warnings: avisos,
            executable: false,
            blockers: bloqueos,
            requires_reauth: true,
            protection_until_ms: None,
            blocked_until_ms: None,
        },
        servicios: compartidos
            .iter()
            .map(|servicio| ServicioInterno {
                id: servicio.id.clone(),
                unit: servicio.systemd.expected_unit.clone(),
                running: en_marcha(servicio),
                card_id: servicio.card_id.clone(),
            })
            .collect(),
        referencia,
        imagen_a_reetiquetar: None,
        destinos,
    }
}

/// Tarjetas destino de la salida, con la membresía de su hub.
fn destinos_de(
    foto: &InstantaneaModelo,
    compartidos: &[&Servicio],
) -> Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)> {
    let mut tarjetas: Vec<String> = Vec::new();
    for servicio in compartidos {
        if !tarjetas.contains(&servicio.card_id) {
            tarjetas.push(servicio.card_id.clone());
        }
    }
    tarjetas
        .into_iter()
        .map(|tarjeta| {
            let unidades = unidades_de_tarjeta(foto, &tarjeta);
            (tarjeta, unidades)
        })
        .collect()
}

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

/// El plan, con reautenticación reciente y registro.
fn responder_plan(
    identidad: Option<&Extension<SessionIdentity>>,
    objetivo: &str,
    modo: Modo,
    resolucion: Resolucion,
) -> Result<ApiResponse<PlanDeVueltaAtras>, AppError> {
    if let Err(error) = exigir_autenticacion_reciente(identidad.map(|Extension(i)| i)) {
        registrar_accion(
            identidad.map(|Extension(i)| i),
            modo.accion_plan(),
            objetivo,
            "blocked",
        );
        return Err(error);
    }
    registrar_accion(
        identidad.map(|Extension(i)| i),
        modo.accion_plan(),
        objetivo,
        if resolucion.plan.executable {
            "ok"
        } else {
            "blocked"
        },
    );
    Ok(ApiResponse::new(resolucion.plan))
}

/// Ejecuta lo confirmado como trabajo, re-resuelto.
fn ejecutar(
    state: AppState,
    identidad: Option<Extension<SessionIdentity>>,
    objetivo: &str,
    modo: Modo,
    confirmado: ConfirmarVuelta,
    resolucion: Resolucion,
) -> Result<Response, AppError> {
    let plan = resolucion.plan.clone();
    let mut confirmados = confirmado.confirmed_services.clone();
    confirmados.sort();
    confirmados.dedup();
    let actuales: Vec<String> = {
        let mut ids: Vec<String> = plan
            .services
            .iter()
            .map(|servicio| servicio.service_id.clone())
            .collect();
        ids.sort();
        ids
    };
    if confirmados != actuales {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            modo.accion(),
            objetivo,
            "blocked",
        );
        return Err(AppError::RollbackPlanChanged(format!(
            "la membresía compartida cambió desde el plan y no se reetiquetó nada: confirmados [{}], ahora [{}]; pide el plan de nuevo y confirma la lista nueva",
            confirmados.join(", "),
            actuales.join(", ")
        )));
    }
    if !plan.executable {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            modo.accion(),
            objetivo,
            "blocked",
        );
        let motivos: Vec<&str> = plan
            .blockers
            .iter()
            .map(|bloqueo| bloqueo.message.as_str())
            .collect();
        return Err(AppError::RollbackBlocked(format!(
            "{} bloqueado sin reetiquetar nada: {}",
            if modo == Modo::Vuelta {
                "Vuelta atrás"
            } else {
                "Descarte"
            },
            motivos.join("; ")
        )));
    }
    if let Err(error) = exigir_autenticacion_reciente(identidad.as_ref().map(|Extension(i)| i)) {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            modo.accion(),
            objetivo,
            "blocked",
        );
        return Err(error);
    }

    let actor = identidad
        .as_ref()
        .map(|Extension(i)| i.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let identidad_del_trabajo = identidad.map(|Extension(i)| i);
    let objetivo_del_trabajo = objetivo.to_owned();
    let tarjetas: Vec<String> = {
        let mut vistas = BTreeSet::new();
        resolucion
            .servicios
            .iter()
            .filter(|servicio| vistas.insert(servicio.card_id.clone()))
            .map(|servicio| servicio.card_id.clone())
            .collect()
    };
    let claves: Vec<String> = tarjetas
        .iter()
        .map(|tarjeta| format!("card:{tarjeta}"))
        .collect();
    let elementos: Vec<ElementoTrabajo> = resolucion
        .servicios
        .iter()
        .map(|servicio| ElementoTrabajo::pendiente(servicio.id.clone(), servicio.unit.clone()))
        .collect();
    let plazo = state.ajustes.actuales().rollback_retention_days;
    let referencia = resolucion.referencia.clone().unwrap_or_default();
    let imagen = resolucion.imagen_a_reetiquetar.clone();
    let servicios = resolucion.servicios.clone();
    let destinos = resolucion.destinos.clone();
    let estado = state.clone();
    crate::acciones::registrar(&actor, modo.accion(), objetivo, "accepted");
    let trabajo = state.trabajos.crear(
        NuevoTrabajo {
            kind: modo.accion().to_owned(),
            actor,
            target_type: "entity".to_owned(),
            target_id: objetivo.to_owned(),
            card_ids: tarjetas,
            claves,
            elementos,
        },
        move |control| {
            Box::pin(async move {
                ejecutar_trabajo(
                    estado,
                    control,
                    modo,
                    objetivo_del_trabajo,
                    identidad_del_trabajo,
                    referencia,
                    imagen,
                    servicios,
                    destinos,
                    plazo,
                    None,
                )
                .await;
            })
        },
    );
    Ok(ApiResponse::new(trabajo)
        .con_estado(StatusCode::ACCEPTED)
        .into_response())
}

/// El trabajo: reetiquetar una vez, anotar y reiniciar lo
/// que corría. Si reetiquetar falla, nada se anota ni se
/// reinicia; si un reinicio falla, la marca queda y el
/// parcial se dice.
#[allow(clippy::too_many_arguments)]
async fn ejecutar_trabajo(
    estado: AppState,
    control: ControlTrabajo,
    modo: Modo,
    objetivo: String,
    identidad: Option<SessionIdentity>,
    referencia: String,
    imagen: Option<String>,
    servicios: Vec<ServicioInterno>,
    destinos: Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)>,
    plazo: u32,
    actor: Option<String>,
) {
    let ids: Vec<String> = servicios.iter().map(|s| s.id.clone()).collect();
    // Reetiquetar primero: anterior en la vuelta, candidata
    // en el descarte si sigue en disco.
    if let Some(imagen) = &imagen {
        publicar_linea(
            &estado,
            &control,
            &destinos,
            None,
            &format!(
                "reetiquetando la imagen {} como {referencia}, sin editar el Quadlet",
                if modo == Modo::Vuelta {
                    "anterior"
                } else {
                    "candidata"
                }
            ),
        );
        if let Err(error) = estado
            .reetiquetado_podman
            .reetiquetar(imagen, &referencia)
            .await
        {
            let mensaje = match error {
                PodmanError::Rechazado { mensaje } => mensaje,
                otra => {
                    tracing::error!(error = %otra, "el reetiquetado falló");
                    "la API de Podman no respondió como se esperaba al reetiquetar".to_owned()
                }
            };
            for servicio in &servicios {
                let mut elemento =
                    ElementoTrabajo::pendiente(servicio.id.clone(), servicio.unit.clone());
                elemento.status = "error".to_owned();
                elemento.code = Some("retag_failed".to_owned());
                elemento.message = Some(format!(
                    "no se reetiquetó nada y no se anotó ni se reinició: {mensaje}"
                ));
                publicar_linea(
                    &estado,
                    &control,
                    &destinos,
                    Some(&servicio.id),
                    &format!(
                        "{}: {}",
                        servicio.id,
                        elemento.message.as_deref().unwrap_or_default()
                    ),
                );
                registrar_trabajo(
                    actor.as_deref(),
                    identidad.as_ref(),
                    modo.accion(),
                    &format!("{objetivo}/{}", servicio.id),
                    "error",
                );
                control.elemento_terminado(elemento);
            }
            avisar_modelo(&estado);
            return;
        }
    }

    // Anotar después de reetiquetar: revertida con bloqueo,
    // o descarte que libera la protección.
    let anotado = match modo {
        Modo::Vuelta => marcar_revertidas(&estado.estado_actualizaciones, &ids, ahora_ms(), plazo),
        Modo::Descarte => descartar_vuelta_atras(&estado.estado_actualizaciones, &ids),
    };
    if let Err(error) = anotado {
        tracing::error!(%error, "no se pudo anotar la vuelta atrás en el estado");
        for servicio in &servicios {
            let mut elemento =
                ElementoTrabajo::pendiente(servicio.id.clone(), servicio.unit.clone());
            elemento.status = "error".to_owned();
            elemento.code = Some("update_state_unwritable".to_owned());
            elemento.message = Some(
                "la imagen se reetiquetó pero el estado no se pudo anotar: revisa el montaje del estado en Ajustes"
                    .to_owned(),
            );
            publicar_linea(
                &estado,
                &control,
                &destinos,
                Some(&servicio.id),
                &format!(
                    "{}: {}",
                    servicio.id,
                    elemento.message.as_deref().unwrap_or_default()
                ),
            );
            registrar_accion(
                identidad.as_ref(),
                modo.accion(),
                &format!("{objetivo}/{}", servicio.id),
                "error",
            );
            control.elemento_terminado(elemento);
        }
        avisar_modelo(&estado);
        return;
    }

    let mut reiniciados = 0usize;
    let mut pendientes = 0usize;
    let mut fallidos = 0usize;
    for servicio in &servicios {
        let mut elemento = ElementoTrabajo::pendiente(servicio.id.clone(), servicio.unit.clone());
        match modo {
            Modo::Descarte => {
                elemento.status = "ok".to_owned();
                elemento.code = Some("rollback_discarded".to_owned());
                elemento.message = Some(
                    "vuelta atrás descartada sin reiniciar: la protección en limpieza queda liberada"
                        .to_owned(),
                );
            }
            Modo::Vuelta if !servicio.running => {
                elemento.status = "ok".to_owned();
                elemento.code = Some("rolled_back_pending_start".to_owned());
                elemento.message = Some(
                    "revertido y pendiente de arranque: estaba parado y no se levantó".to_owned(),
                );
                pendientes += 1;
            }
            Modo::Vuelta => match UnitName::parse(&servicio.unit) {
                Ok(unidad) => match estado.systemd.action(&unidad, UnitAction::Restart).await {
                    Ok(estado_unidad) => {
                        elemento.status = "ok".to_owned();
                        elemento.code = Some("rolled_back_restarted".to_owned());
                        elemento.active_state =
                            Some(estado_unidad.active_state.as_str().to_owned());
                        elemento.message =
                            Some("revertido y reiniciado con la imagen anterior".to_owned());
                        reiniciados += 1;
                    }
                    Err(error) => {
                        let (_, message) = fallo_publicable(&error, &servicio.unit);
                        elemento.status = "error".to_owned();
                        elemento.code = Some("restart_failed".to_owned());
                        elemento.message = Some(format!(
                            "la anterior está reetiquetada y la revertida anotada, pero {} no se pudo reiniciar: {message}",
                            servicio.id
                        ));
                        fallidos += 1;
                    }
                },
                Err(_) => {
                    elemento.status = "error".to_owned();
                    elemento.code = Some("restart_failed".to_owned());
                    elemento.message = Some(format!(
                        "la anterior está reetiquetada y la revertida anotada, pero la unidad {} no es válida para reiniciar",
                        servicio.unit
                    ));
                    fallidos += 1;
                }
            },
        }
        publicar_linea(
            &estado,
            &control,
            &destinos,
            Some(&servicio.id),
            &format!(
                "{}: {}",
                servicio.id,
                elemento.message.as_deref().unwrap_or_default()
            ),
        );
        registrar_trabajo(
            actor.as_deref(),
            identidad.as_ref(),
            modo.accion(),
            &format!("{objetivo}/{}", elemento.id),
            &elemento.status,
        );
        control.elemento_terminado(elemento);
    }
    publicar_linea(
        &estado,
        &control,
        &destinos,
        None,
        &match modo {
            Modo::Vuelta => format!(
                "Vuelta atrás de {objetivo} hecha: {reiniciados} reiniciado(s) con la imagen anterior, {pendientes} pendiente(s) de arranque y {fallidos} fallido(s); la candidata queda bloqueada durante el plazo"
            ),
            Modo::Descarte => format!(
                "Descarte de la vuelta atrás de {objetivo} hecho: protección en limpieza liberada, sin reiniciar nada"
            ),
        },
    );
    avisar_modelo(&estado);
}

/// Registro del trabajo: actor expreso —`podpot` en la
/// automática— o la identidad de la sesión en la manual.
fn registrar_trabajo(
    actor: Option<&str>,
    identidad: Option<&SessionIdentity>,
    accion: &str,
    objetivo: &str,
    resultado: &str,
) {
    match actor {
        Some(actor) => {
            crate::acciones::registrar(actor, accion, objetivo, resultado);
        }
        None => registrar_accion(identidad, accion, objetivo, resultado),
    }
}

/// Vuelta atrás automática de un servicio observado.
///
/// Re-resuelve el plan entero al ejecutar: si la manual, el
/// descarte o un compartido que no entra llegaron antes, no
/// reetiqueta nada y lo dice. Sin reautenticación —no hay
/// persona— y con actor `podpot` en trabajo y registro.
/// Devuelve los servicios revertidos si el trabajo no falló
/// entero.
pub(crate) async fn ejecutar_automatica(
    state: &AppState,
    archivo: &str,
    senal: &str,
) -> Result<Vec<String>, String> {
    let anotacion = anotaciones(&state.estado_actualizaciones)
        .get(archivo)
        .cloned()
        .ok_or_else(|| {
            "no hay imagen anterior guardada: la vuelta automática no se inventa".to_owned()
        })?;
    if !observacion_vigente(&anotacion, ahora_ms()) {
        return Err(
            "la observación ya no está vigente: la manual, el descarte o el cierre llegaron antes"
                .to_owned(),
        );
    }
    let resolucion = resolver_desde_estado(state, archivo, Modo::Vuelta)
        .await
        .map_err(|error| error.to_string())?;
    if !resolucion.plan.executable {
        let motivos: Vec<&str> = resolucion
            .plan
            .blockers
            .iter()
            .map(|bloqueo| bloqueo.message.as_str())
            .collect();
        crate::acciones::registrar("podpot", "rollback-auto", archivo, "blocked");
        return Err(format!(
            "la vuelta automática bloqueó sin reetiquetar nada: {}",
            motivos.join("; ")
        ));
    }
    let tarjetas: Vec<String> = {
        let mut vistas = BTreeSet::new();
        resolucion
            .servicios
            .iter()
            .filter(|servicio| vistas.insert(servicio.card_id.clone()))
            .map(|servicio| servicio.card_id.clone())
            .collect()
    };
    let claves: Vec<String> = tarjetas
        .iter()
        .map(|tarjeta| format!("card:{tarjeta}"))
        .collect();
    let elementos: Vec<ElementoTrabajo> = resolucion
        .servicios
        .iter()
        .map(|servicio| ElementoTrabajo::pendiente(servicio.id.clone(), servicio.unit.clone()))
        .collect();
    let ids: Vec<String> = resolucion.servicios.iter().map(|s| s.id.clone()).collect();
    let plazo = state.ajustes.actuales().rollback_retention_days;
    let referencia = resolucion.referencia.clone().unwrap_or_default();
    let imagen = resolucion.imagen_a_reetiquetar.clone();
    let servicios = resolucion.servicios.clone();
    let destinos = resolucion.destinos.clone();
    let estado = state.clone();
    let objetivo = archivo.to_owned();
    crate::acciones::registrar("podpot", "rollback-auto", archivo, "accepted");
    let mut cambios = state.trabajos.observar();
    let trabajo = state.trabajos.crear(
        NuevoTrabajo {
            kind: "rollback-auto".to_owned(),
            actor: "podpot".to_owned(),
            target_type: "entity".to_owned(),
            target_id: archivo.to_owned(),
            card_ids: tarjetas,
            claves,
            elementos,
        },
        move |control| {
            Box::pin(async move {
                ejecutar_trabajo(
                    estado,
                    control,
                    Modo::Vuelta,
                    objetivo,
                    None,
                    referencia,
                    imagen,
                    servicios,
                    destinos,
                    plazo,
                    Some("podpot".to_owned()),
                )
                .await;
            })
        },
    );
    // Esperar el desenlace por el canal de cambios, con
    // plazo amplio: en cola tras otro trabajo de la tarjeta
    // puede tardar, y la vigilancia no tiene prisa que
    // justifique declarar fallida una vuelta en curso.
    let desenlace = tokio::time::timeout(std::time::Duration::from_secs(900), async {
        loop {
            if let Some(actual) = state.trabajos.obtener(&trabajo.id)
                && actual.finished_at_ms.is_some()
            {
                return actual.outcome;
            }
            match cambios.recv().await {
                Ok(cambio) if cambio.id == trabajo.id => {
                    if cambio.finished_at_ms.is_some() {
                        return cambio.outcome;
                    }
                }
                Ok(_) => {}
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
    .await;
    match desenlace {
        Ok(Some(outcome)) if outcome == "ok" || outcome == "partial" => {
            cerrar_observaciones(
                &state.estado_actualizaciones,
                &ids,
                ahora_ms(),
                "reverted_auto",
                Some(senal),
                &format!(
                    "revertida automática por {senal}: la imagen anterior volvió y la candidata queda bloqueada durante el plazo"
                ),
                false,
            );
            Ok(ids)
        }
        Ok(outcome) => Err(format!(
            "el trabajo de vuelta automática terminó en {}: mira el trabajo y el registro",
            outcome.as_deref().unwrap_or("desconocido")
        )),
        Err(_) => Err(
            "el trabajo de vuelta automática no terminó en el plazo de espera: mira el trabajo y el registro"
                .to_owned(),
        ),
    }
}

async fn resolver_desde_estado(
    state: &AppState,
    archivo: &str,
    modo: Modo,
) -> Result<Resolucion, AppError> {
    let foto = construir(state).await;
    let inventario = state.inventario.inventario().await.ok();
    resolver(state, &foto, inventario.as_ref(), archivo, modo)
}

fn cuerpo(bytes: &[u8]) -> Result<ConfirmarVuelta, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo de vuelta atrás rechazado");
        AppError::BadRequest("el cuerpo no es una confirmación de vuelta atrás válida".to_owned())
    })
}

/// `POST /api/v1/model/entities/{file}/rollback/plan`
pub async fn plan_vuelta_atras(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
) -> Result<ApiResponse<PlanDeVueltaAtras>, AppError> {
    let resolucion = resolver_desde_estado(&state, &archivo, Modo::Vuelta).await?;
    responder_plan(identidad.as_ref(), &archivo, Modo::Vuelta, resolucion)
}

/// `POST /api/v1/model/entities/{file}/rollback`
pub async fn ejecutar_vuelta_atras(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado = cuerpo(&bytes)?;
    let resolucion = resolver_desde_estado(&state, &archivo, Modo::Vuelta).await?;
    ejecutar(
        state,
        identidad,
        &archivo,
        Modo::Vuelta,
        confirmado,
        resolucion,
    )
}

/// `POST /api/v1/model/entities/{file}/rollback/discard/plan`
pub async fn plan_descarte(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
) -> Result<ApiResponse<PlanDeVueltaAtras>, AppError> {
    let resolucion = resolver_desde_estado(&state, &archivo, Modo::Descarte).await?;
    responder_plan(identidad.as_ref(), &archivo, Modo::Descarte, resolucion)
}

/// `POST /api/v1/model/entities/{file}/rollback/discard`
pub async fn ejecutar_descarte(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado = cuerpo(&bytes)?;
    let resolucion = resolver_desde_estado(&state, &archivo, Modo::Descarte).await?;
    ejecutar(
        state,
        identidad,
        &archivo,
        Modo::Descarte,
        confirmado,
        resolucion,
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::comprobacion::{
        ImagenAnteriorGuardada, ahora_ms, anotaciones, anotar_actualizacion,
    };
    use crate::podman::fake::{FakeInventario, FakeReetiquetado};
    use crate::podman::{ContenedorReal, ImagenReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus,
    };
    use crate::test_support::{
        Entorno, cookie_de_sesion_con_auth_time_hace, entorno_con_vuelta_atras,
        entorno_oidc_con_vuelta_atras, peticion_json, peticion_json_con_cookie,
    };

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

    fn contenedor(nombre: &str, imagen_id: &str) -> ContenedorReal {
        ContenedorReal {
            id: format!("id-{nombre}"),
            nombre: nombre.to_owned(),
            estado: "running".to_owned(),
            imagen_id: Some(imagen_id.to_owned()),
            uso_conocido: true,
            ..ContenedorReal::default()
        }
    }

    fn imagen(id: &str, etiqueta: &str) -> ImagenReal {
        ImagenReal {
            id: id.to_owned(),
            etiquetas_repo: vec![etiqueta.to_owned()],
            digests: Vec::new(),
            ..ImagenReal::default()
        }
    }

    fn escribir(entorno: &Entorno, nombre: &str, contenido: &str) {
        std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
    }

    /// Anotación de actualización recién hecha para un servicio.
    fn anotacion(servicio: &str, tarjeta: &str) -> ImagenAnteriorGuardada {
        ImagenAnteriorGuardada {
            service_id: servicio.to_owned(),
            service_name: servicio.trim_end_matches(".container").to_owned(),
            card_id: format!("label:{tarjeta}"),
            card_name: tarjeta.to_owned(),
            unit: format!("{}.service", servicio.trim_end_matches(".container")),
            declared_image: Some("nginx".to_owned()),
            previous_image_id: Some("sha256:vieja".to_owned()),
            previous_image_digest: Some("sha256:digest-vieja".to_owned()),
            previous_repo_digests: Vec::new(),
            candidate_image_id: Some("sha256:nueva".to_owned()),
            candidate_digest: Some("sha256:digest-nueva".to_owned()),
            updated_at_ms: ahora_ms(),
            origin: "card".to_owned(),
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
    }

    /// Casa con web en marcha, anterior y candidata en disco.
    async fn casa(
        reetiquetado: Arc<FakeReetiquetado>,
        web_activa: bool,
        con_anterior: bool,
    ) -> (Entorno, Arc<FakeSystemd>) {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            web_activa,
        )]));
        let mut imagenes = vec![imagen("sha256:nueva", "docker.io/library/nginx:latest")];
        if con_anterior {
            imagenes.push(imagen("sha256:vieja", "docker.io/library/nginx:anterior"));
        }
        let mut contenedor_web = contenedor("systemd-web", "sha256:nueva");
        if !web_activa {
            contenedor_web.estado = "exited".to_owned();
        }
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![contenedor_web],
            imagenes,
            ..Inventario::default()
        }));
        let entorno =
            entorno_con_vuelta_atras(systemd.clone(), inventario, reetiquetado, &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        anotar_actualizacion(
            &entorno.state().estado_actualizaciones,
            &[anotacion("web.container", "web")],
        )
        .expect("anota");
        (entorno, systemd)
    }

    async fn plan(entorno: &Entorno, ruta: &str) -> (StatusCode, Value) {
        peticion_json(&entorno.app(), Method::POST, ruta, json!({})).await
    }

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

    async fn ejecutar_y_esperar(entorno: &Entorno, ruta: &str, plan: &Value) -> Value {
        let confirmados: Vec<Value> = plan["services"]
            .as_array()
            .expect("servicios")
            .iter()
            .map(|servicio| servicio["service_id"].clone())
            .collect();
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            ruta,
            json!({ "confirmed_services": confirmados }),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        esperar(entorno, &cuerpo).await
    }

    #[tokio::test]
    async fn vuelta_atras_reetiqueta_anterior_reinicia_y_marca_revertida() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let (entorno, systemd) = casa(reetiquetado.clone(), true, true).await;
        let (status, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["reference"], "nginx");
        assert_eq!(plan["candidate_digest"], "sha256:digest-nueva");

        let trabajo = ejecutar_y_esperar(
            &entorno,
            "/api/v1/model/entities/web.container/rollback",
            plan,
        )
        .await;
        assert_eq!(
            reetiquetado.pedidos(),
            vec![("sha256:vieja".to_owned(), "nginx".to_owned())]
        );
        assert_eq!(
            systemd.acciones_ejecutadas(),
            vec![("web.service".to_owned(), UnitAction::Restart)]
        );
        assert_eq!(
            trabajo["data"]["elements"][0]["code"], "rolled_back_restarted",
            "{trabajo}"
        );
        let anotada = &anotaciones(&entorno.state().estado_actualizaciones)["web.container"];
        assert!(anotada.reverted);
        assert!(anotada.rollback_blocked_until_ms.expect("bloqueo") > ahora_ms());

        // Marca revertida en tarjeta y ficha del modelo.
        let (status, cuerpo) =
            peticion_json(&entorno.app(), Method::GET, "/api/v1/model", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(
            cuerpo["data"]["cards"][0]["reverted_services"],
            json!(["web.container"])
        );
        assert_eq!(cuerpo["data"]["services"][0]["update_reverted"], true);
        assert_eq!(
            cuerpo["data"]["services"][0]["rollback"]["status"],
            "reverted"
        );
        assert_eq!(cuerpo["data"]["services"][0]["update_available"], false);
    }

    #[tokio::test]
    async fn parado_se_reetiqueta_sin_levantarlo() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let (entorno, systemd) = casa(reetiquetado.clone(), false, true).await;
        let (status, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert!(
            cuerpo["data"]["warnings"]
                .as_array()
                .expect("avisos")
                .iter()
                .any(|aviso| aviso
                    .as_str()
                    .expect("texto")
                    .contains("pendiente de arranque")),
            "{cuerpo}"
        );
        let trabajo = ejecutar_y_esperar(
            &entorno,
            "/api/v1/model/entities/web.container/rollback",
            &cuerpo["data"].clone(),
        )
        .await;
        assert_eq!(reetiquetado.pedidos().len(), 1);
        assert!(systemd.acciones_ejecutadas().is_empty());
        assert_eq!(
            trabajo["data"]["elements"][0]["code"],
            "rolled_back_pending_start"
        );
    }

    #[tokio::test]
    async fn anterior_ausente_bloquea_el_plan_dicho() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let (entorno, _systemd) = casa(reetiquetado.clone(), true, false).await;
        let (status, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], false);
        assert!(
            cuerpo["data"]["blockers"]
                .as_array()
                .expect("bloqueos")
                .iter()
                .any(|bloqueo| bloqueo["code"] == "previous_missing"),
            "{cuerpo}"
        );
        let (status, cuerpo) =
            peticion_json(&entorno.app(), Method::GET, "/api/v1/model", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(
            cuerpo["data"]["services"][0]["rollback"]["status"],
            "previous_missing"
        );
    }

    #[tokio::test]
    async fn compartida_sin_anotacion_bloquea_el_plan_entero() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", true),
        ]));
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![
                contenedor("systemd-web", "sha256:nueva"),
                contenedor("systemd-db", "sha256:nueva"),
            ],
            imagenes: vec![
                imagen("sha256:nueva", "docker.io/library/nginx:latest"),
                imagen("sha256:vieja", "docker.io/library/nginx:anterior"),
            ],
            ..Inventario::default()
        }));
        let entorno =
            entorno_con_vuelta_atras(systemd, inventario, reetiquetado.clone(), &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=datos\n",
        );
        anotar_actualizacion(
            &entorno.state().estado_actualizaciones,
            &[anotacion("web.container", "web")],
        )
        .expect("anota");
        let (status, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], false);
        assert_eq!(
            cuerpo["data"]["services"].as_array().expect("lista").len(),
            2
        );
        assert!(
            cuerpo["data"]["blockers"]
                .as_array()
                .expect("bloqueos")
                .iter()
                .any(|bloqueo| bloqueo["code"] == "shared_without_annotation"),
            "{cuerpo}"
        );
        assert!(reetiquetado.pedidos().is_empty());
    }

    #[tokio::test]
    async fn descarte_reetiqueta_candidata_sin_reiniciar_y_libera() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let (entorno, systemd) = casa(reetiquetado.clone(), true, true).await;
        // Primero se revierte; después se descarta.
        let (_, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        ejecutar_y_esperar(
            &entorno,
            "/api/v1/model/entities/web.container/rollback",
            &cuerpo["data"].clone(),
        )
        .await;
        let (status, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/discard/plan",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], true, "{cuerpo}");
        let trabajo = ejecutar_y_esperar(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/discard",
            &cuerpo["data"].clone(),
        )
        .await;
        assert_eq!(
            reetiquetado.pedidos(),
            vec![
                ("sha256:vieja".to_owned(), "nginx".to_owned()),
                ("sha256:nueva".to_owned(), "nginx".to_owned()),
            ]
        );
        // Solo el reinicio de la vuelta; el descarte no reinicia.
        assert_eq!(
            systemd.acciones_ejecutadas(),
            vec![("web.service".to_owned(), UnitAction::Restart)]
        );
        assert_eq!(
            trabajo["data"]["elements"][0]["code"], "rollback_discarded",
            "{trabajo}"
        );
        let anotada = &anotaciones(&entorno.state().estado_actualizaciones)["web.container"];
        assert!(!anotada.reverted);
        assert!(anotada.previous_image_id.is_none());
        assert!(anotada.candidate_image_id.is_none());
        assert!(anotada.rollback_blocked_until_ms.is_none());
    }

    #[tokio::test]
    async fn reetiquetado_rechazado_no_anota_ni_reinicia() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        reetiquetado.rechazar("sha256:vieja");
        let (entorno, systemd) = casa(reetiquetado.clone(), true, true).await;
        let (_, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        let trabajo = ejecutar_y_esperar(
            &entorno,
            "/api/v1/model/entities/web.container/rollback",
            &cuerpo["data"].clone(),
        )
        .await;
        assert_eq!(trabajo["data"]["elements"][0]["code"], "retag_failed");
        assert!(systemd.acciones_ejecutadas().is_empty());
        let anotada = &anotaciones(&entorno.state().estado_actualizaciones)["web.container"];
        assert!(!anotada.reverted);
    }

    #[tokio::test]
    async fn plan_y_ejecucion_piden_reautenticacion_reciente() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            true,
        )]));
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![contenedor("systemd-web", "sha256:nueva")],
            imagenes: vec![
                imagen("sha256:nueva", "docker.io/library/nginx:latest"),
                imagen("sha256:vieja", "docker.io/library/nginx:anterior"),
            ],
            ..Inventario::default()
        }));
        let entorno =
            entorno_oidc_con_vuelta_atras(systemd, inventario, reetiquetado.clone(), &[]).await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        anotar_actualizacion(
            &entorno.state().estado_actualizaciones,
            &[anotacion("web.container", "web")],
        )
        .expect("anota");
        // Sesión de hace una hora: plan bloqueado por reauth.
        let cookie_vieja = cookie_de_sesion_con_auth_time_hace(3600);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/rollback/plan",
            &cookie_vieja,
            json!({}),
        )
        .await;
        assert_ne!(status, StatusCode::OK, "{cuerpo}");
        // Sesión reciente: plan y ejecución pasan.
        let cookie = cookie_de_sesion_con_auth_time_hace(60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/rollback/plan",
            &cookie,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/rollback",
            &cookie_vieja,
            json!({ "confirmed_services": ["web.container"] }),
        )
        .await;
        assert_ne!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert!(reetiquetado.pedidos().is_empty());
    }
    #[tokio::test]
    async fn revertido_bloquea_global_y_update_manual_exige_confirmacion() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let (entorno, _systemd) = casa(reetiquetado, true, true).await;
        let (_, cuerpo) = plan(
            &entorno,
            "/api/v1/model/entities/web.container/rollback/plan",
        )
        .await;
        ejecutar_y_esperar(
            &entorno,
            "/api/v1/model/entities/web.container/rollback",
            &cuerpo["data"].clone(),
        )
        .await;

        // Global seleccionado: bloqueado con candidata nombrada.
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/update/plan",
            json!({ "mode": "selected", "services": ["web.container"] }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert!(
            cuerpo.to_string().contains("rollback_blocked")
                && cuerpo.to_string().contains("sha256:digest-nueva"),
            "{cuerpo}"
        );

        // Update manual: aviso y confirmación expresa exacta.
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/update/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan_update = cuerpo["data"].clone();
        assert_eq!(
            plan_update["rollback_acknowledgements"][0]["service_id"], "web.container",
            "{plan_update}"
        );
        assert!(
            plan_update["warnings"]
                .to_string()
                .contains("sha256:digest-nueva"),
            "{plan_update}"
        );
        let servicios: Vec<Value> = plan_update["services"]
            .as_array()
            .expect("servicios")
            .iter()
            .map(|s| s["service_id"].clone())
            .collect();
        let fuentes: Vec<Value> = plan_update["sources"]
            .as_array()
            .expect("fuentes")
            .iter()
            .map(|s| s["id"].clone())
            .collect();
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/update",
            json!({ "services": servicios, "sources": fuentes }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert!(
            cuerpo.to_string().contains("confirmación expresa"),
            "{cuerpo}"
        );
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/update",
            json!({
                "services": plan_update["services"].as_array().expect("s").iter().map(|s| s["service_id"].clone()).collect::<Vec<Value>>(),
                "sources": plan_update["sources"].as_array().expect("f").iter().map(|s| s["id"].clone()).collect::<Vec<Value>>(),
                "acknowledged_rollback_services": ["web.container"]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        esperar(&entorno, &cuerpo).await;
    }

    #[tokio::test]
    async fn limpieza_no_ofrece_protegida_y_si_tras_descartar_o_caducar() {
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let (entorno, _systemd) = casa(reetiquetado, true, true).await;
        let ofrecidas = |cuerpo: &Value| -> Vec<String> {
            cuerpo["data"]["categories"]
                .as_array()
                .expect("categorías")
                .iter()
                .filter(|categoria| categoria["id"] == "images")
                .flat_map(|categoria| {
                    categoria["items"]
                        .as_array()
                        .expect("elementos")
                        .iter()
                        .map(|item| item["id"].as_str().expect("id").to_owned())
                        .collect::<Vec<String>>()
                })
                .collect()
        };
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/cleanup/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert!(
            !ofrecidas(&cuerpo).contains(&"sha256:vieja".to_owned()),
            "{cuerpo}"
        );

        // Caducada: la anotación vieja ya no protege.
        let mut caducada = anotacion("web.container", "web");
        caducada.updated_at_ms = ahora_ms() - 8 * crate::comprobacion::DIA_MS;
        anotar_actualizacion(&entorno.state().estado_actualizaciones, &[caducada])
            .expect("anota caducada");
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/cleanup/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert!(
            ofrecidas(&cuerpo).contains(&"sha256:vieja".to_owned()),
            "{cuerpo}"
        );
    }
}

//! Las rutas de Build separado.
//!
//! `POST /api/v1/model/cards/{id}/build/plan` resuelve el plan
//! ligero contra el modelo reconstruido sin tocar nada y
//! `POST /api/v1/model/cards/{id}/build` ejecuta solo la lista
//! confirmada, en el molde del Down: si la membresía cambió
//! desde el plan, bloquea sin ejecutar y dice qué cambió. La
//! ficha de un `.build` sigue la misma vía con un solo elemento
//! en `/api/v1/model/entities/{file}/build/plan|build`.
//!
//! Construir reinicia la unidad de cada `.build` por D-Bus en
//! secuencia como trabajo de acción, con plazo largo propio y
//! resultado por elemento; un fallo no detiene los demás y
//! ningún contenedor se reinicia por construir. Aplicar la
//! imagen nueva es Update o Restart. Sin reautenticación: no se
//! retira ni se reinicia nada que corra. Cada elemento se
//! registra en el journal con actor, tarjeta, acción y
//! resultado, nunca con contenido ni secretos, y la salida se
//! mezcla en el flujo de cada tarjeta afectada.

use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::api::borrado::BloqueoDelPlan;
use crate::api::modelo::{bloqueo_de_recurso, construir, fallo_publicable, unidades_de_tarjeta};
use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::SessionIdentity;
use crate::error::AppError;
use crate::modelo::{InstantaneaModelo, Recurso, Servicio};
use crate::state::AppState;
use crate::systemd::{UnitAction, UnitName};
use crate::trabajos::{ControlTrabajo, ElementoTrabajo, NuevoTrabajo};

/// Cuánto se espera a que una construcción termine.
///
/// El plazo ordinario del job es de 60 segundos, corto para
/// construir una imagen. Una hora por unidad: si vence, el
/// elemento se dice en error avisando de que la construcción
/// puede seguir en systemd, sin fingir fallo ni éxito. El
/// `TimeoutStartSec` de la propia unidad manda sobre este plazo.
const ESPERA_DE_BUILD: Duration = Duration::from_secs(60 * 60);

/// Una tarjeta afectada por construir un `.build`.
#[derive(Debug, Clone, Serialize)]
pub struct TarjetaAfectada {
    /// Identidad de la tarjeta.
    pub id: String,
    /// Nombre visible de la tarjeta.
    pub name: String,
}

/// Un `.build` dentro del plan, deduplicado.
#[derive(Debug, Clone, Serialize)]
pub struct BuildDelPlan {
    /// Archivo `.build` que se construiría.
    pub id: String,
    /// Unidad que se reiniciaría para construir.
    pub unit: String,
    /// Imagen resultante declarada, si el modelo la conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Si lo referencia más de una tarjeta.
    pub shared: bool,
    /// Las demás tarjetas que lo usan, por nombre.
    pub shared_with: Vec<String>,
    /// Todas las tarjetas cuya imagen cambiaría al construir.
    pub affected_cards: Vec<TarjetaAfectada>,
    /// Servicios que usarán la imagen nueva en su próximo reinicio.
    pub affected_services: Vec<String>,
}

/// El plan ligero de un Build, antes de tocar nada.
#[derive(Debug, Clone, Serialize)]
pub struct PlanDeBuild {
    /// `card` o `entity`, según desde dónde se pidió.
    pub target_type: String,
    /// Identidad de la tarjeta o del archivo `.build`.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// `.build` a construir, deduplicados y ordenados.
    pub builds: Vec<BuildDelPlan>,
    /// Avisos que no bloquean, dichos antes de confirmar.
    pub warnings: Vec<String>,
    /// Bloqueos del preflight: con alguno, ejecutar no toca nada.
    pub blockers: Vec<BloqueoDelPlan>,
    /// Si el plan se puede ejecutar tal cual se enseña.
    pub executable: bool,
}

/// La lista confirmada que la ejecución devuelve.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmarBuild {
    builds: Vec<String>,
}

/// Lo resuelto contra el modelo para planificar o ejecutar.
struct Resolucion {
    plan: PlanDeBuild,
    /// Tarjetas destino de la salida, con la membresía de su hub.
    destinos: Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)>,
}

/// Códigos de discrepancia que impiden fiarse de la lista.
const CODIGOS_QUE_BLOQUEAN: &[&str] = &[
    "name_conflict",
    "ambiguous_reference",
    "broken_reference",
    "unsupported_reference",
    "invalid_file",
];

/// Deserializa un cuerpo sin citar el valor recibido.
fn cuerpo(bytes: &[u8]) -> Result<ConfirmarBuild, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo de Build rechazado");
        AppError::BadRequest("el cuerpo no es una confirmación de Build válida".to_owned())
    })
}

/// El bloqueo de un servicio cuya referencia no es fiable.
///
/// Una referencia rota, ambigua o no soportada deja la lista de
/// builds incompleta: construir a medias en silencio sería
/// peor que bloquear diciendo qué servicio la rompe.
fn bloqueo_de_servicio(servicio: &Servicio) -> Option<BloqueoDelPlan> {
    bloqueo_de_servicio_para(servicio, "la lista de builds")
}

/// El mismo bloqueo, nombrando la lista que deja de ser fiable.
pub(crate) fn bloqueo_de_servicio_para(servicio: &Servicio, lista: &str) -> Option<BloqueoDelPlan> {
    let marca = servicio
        .discrepancies
        .iter()
        .find(|d| CODIGOS_QUE_BLOQUEAN.contains(&d.code.as_str()));
    if servicio.file.valid && marca.is_none() {
        return None;
    }
    Some(match marca {
        Some(marca) => BloqueoDelPlan {
            code: marca.code.clone(),
            message: marca.message.clone(),
            file_name: Some(servicio.id.clone()),
            used_by: Vec::new(),
        },
        None => BloqueoDelPlan {
            code: "invalid_file".to_owned(),
            message: format!(
                "{} no parsea sin errores: {lista} no es fiable",
                servicio.id
            ),
            file_name: Some(servicio.id.clone()),
            used_by: Vec::new(),
        },
    })
}

/// Un `.build` del plan, con afectadas y servicios que lo usan.
fn build_del_plan(recurso: &Recurso, tarjeta_objetivo: Option<&str>) -> BuildDelPlan {
    let mut afectadas: Vec<TarjetaAfectada> = Vec::new();
    let mut servicios: Vec<String> = Vec::new();
    for uso in &recurso.used_by {
        if !afectadas.iter().any(|otra| otra.id == uso.card_id) {
            afectadas.push(TarjetaAfectada {
                id: uso.card_id.clone(),
                name: uso.card_name.clone(),
            });
        }
        if !servicios.contains(&uso.service_id) {
            servicios.push(uso.service_id.clone());
        }
    }
    afectadas.sort_by(|a, b| a.id.cmp(&b.id));
    servicios.sort();
    let compartido_con: Vec<String> = afectadas
        .iter()
        .filter(|afectada| Some(afectada.id.as_str()) != tarjeta_objetivo)
        .map(|afectada| afectada.name.clone())
        .collect();
    BuildDelPlan {
        id: recurso.id.clone(),
        unit: recurso.systemd.expected_unit.clone(),
        image: recurso.image.clone(),
        shared: afectadas.len() > 1,
        shared_with: compartido_con,
        affected_cards: afectadas,
        affected_services: servicios,
    }
}

/// El objetivo de un plan: tarjeta o ficha, con sus avisos.
struct Objetivo<'a> {
    target_type: &'a str,
    target_id: &'a str,
    target_name: &'a str,
    tarjeta: Option<&'a str>,
    warnings: Vec<String>,
}

/// Cierra una resolución: bloqueos por build, destinos y plan.
fn cerrar(
    foto: &InstantaneaModelo,
    objetivo: Objetivo<'_>,
    recursos: Vec<Recurso>,
    mut bloqueos: Vec<BloqueoDelPlan>,
) -> Resolucion {
    for recurso in &recursos {
        if let Some((code, message)) = bloqueo_de_recurso(recurso) {
            bloqueos.push(BloqueoDelPlan {
                code,
                message,
                file_name: Some(recurso.id.clone()),
                used_by: Vec::new(),
            });
        }
    }
    let builds: Vec<BuildDelPlan> = recursos
        .iter()
        .map(|recurso| build_del_plan(recurso, objetivo.tarjeta))
        .collect();

    // Destinos de la salida: cada tarjeta afectada, con la
    // membresía exacta de su hub para no sustituirlo al publicar.
    let mut destinos: Vec<(String, Vec<crate::registros::UnidadDeTarjeta>)> = Vec::new();
    for build in &builds {
        for afectada in &build.affected_cards {
            if !destinos.iter().any(|(id, _)| id == &afectada.id) {
                destinos.push((afectada.id.clone(), unidades_de_tarjeta(foto, &afectada.id)));
            }
        }
    }
    if let Some(tarjeta) = objetivo.tarjeta
        && !destinos.iter().any(|(id, _)| id == tarjeta)
    {
        destinos.push((tarjeta.to_owned(), unidades_de_tarjeta(foto, tarjeta)));
    }
    destinos.sort_by(|a, b| a.0.cmp(&b.0));

    Resolucion {
        plan: PlanDeBuild {
            target_type: objetivo.target_type.to_owned(),
            target_id: objetivo.target_id.to_owned(),
            target_name: objetivo.target_name.to_owned(),
            builds,
            warnings: objetivo.warnings,
            executable: bloqueos.is_empty(),
            blockers: bloqueos,
        },
        destinos,
    }
}

/// Resuelve una tarjeta contra el modelo para construirla.
fn resolver_tarjeta(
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

    let mut bloqueos: Vec<BloqueoDelPlan> =
        servicios.iter().filter_map(bloqueo_de_servicio).collect();
    let mut recursos: Vec<Recurso> = tarjeta
        .resource_ids
        .iter()
        .filter_map(|id| foto.resources.iter().find(|r| &r.id == id).cloned())
        .filter(|recurso| recurso.kind == "build")
        .collect();
    recursos.sort_by(|a, b| a.id.cmp(&b.id));
    if recursos.is_empty() {
        bloqueos.push(BloqueoDelPlan {
            code: "no_builds".to_owned(),
            message: format!(
                "la tarjeta {} no referencia ningún .build: no hay imagen que construir",
                tarjeta.name
            ),
            file_name: None,
            used_by: Vec::new(),
        });
    }

    // La propia puede construir: no es Stop, Down ni borrar. El
    // aviso dice que la imagen nueva espera a su próximo reinicio.
    let mut warnings = Vec::new();
    if tarjeta.protected
        || servicios
            .iter()
            .any(|s| s.protected || state.identidad_actual().es_quadlet_propia(&s.id))
    {
        warnings.push(
            "esta es la tarjeta de podpot: construir no lo reinicia, pero la imagen \
             nueva afectará a podpot en su próximo reinicio"
                .to_owned(),
        );
    }

    Ok(cerrar(
        foto,
        Objetivo {
            target_type: "card",
            target_id: &tarjeta.id,
            target_name: &tarjeta.name,
            tarjeta: Some(&tarjeta.id),
            warnings,
        },
        recursos,
        bloqueos,
    ))
}

/// Resuelve la ficha de un `.build` contra el modelo.
fn resolver_entidad(foto: &InstantaneaModelo, archivo: &str) -> Result<Resolucion, AppError> {
    let recurso = foto
        .resources
        .iter()
        .find(|recurso| recurso.id == archivo && recurso.kind == "build")
        .cloned()
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "`{archivo}` no es un .build descubierto: no hay imagen que construir"
            ))
        })?;

    let mut warnings = Vec::new();
    let propia_afectada = recurso.used_by.iter().any(|uso| {
        foto.cards
            .iter()
            .any(|tarjeta| tarjeta.id == uso.card_id && tarjeta.protected)
    });
    if propia_afectada {
        warnings.push(
            "la imagen nueva afectará a podpot en su próximo reinicio; construir \
             no lo reinicia"
                .to_owned(),
        );
    }

    let (id, nombre) = (recurso.id.clone(), recurso.name.clone());
    Ok(cerrar(
        foto,
        Objetivo {
            target_type: "entity",
            target_id: &id,
            target_name: &nombre,
            tarjeta: None,
            warnings,
        },
        vec![recurso],
        Vec::new(),
    ))
}

/// Publica una línea de Build en el trabajo y en cada flujo.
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

/// El plan de Build, registrado como el resto de planes.
fn responder_plan(
    identidad: Option<&Extension<SessionIdentity>>,
    objetivo: &str,
    resolucion: Resolucion,
) -> ApiResponse<PlanDeBuild> {
    registrar_accion(
        identidad.map(|Extension(i)| i),
        "build-plan",
        objetivo,
        if resolucion.plan.executable {
            "ok"
        } else {
            "blocked"
        },
    );
    ApiResponse::new(resolucion.plan)
}

/// Ejecuta lo confirmado como trabajo y contesta `202`.
fn ejecutar(
    state: AppState,
    identidad: Option<Extension<SessionIdentity>>,
    objetivo: &str,
    confirmado: ConfirmarBuild,
    resolucion: Resolucion,
) -> Result<Response, AppError> {
    let plan = resolucion.plan.clone();

    let mut confirmados = confirmado.builds.clone();
    confirmados.sort();
    confirmados.dedup();
    let actuales: Vec<String> = plan.builds.iter().map(|build| build.id.clone()).collect();
    if confirmados != actuales {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "build",
            objetivo,
            "blocked",
        );
        return Err(AppError::BuildPlanChanged(format!(
            "la membresía cambió desde el plan y no se construyó nada: confirmado \
             [{}], ahora [{}]; pide el plan de nuevo y confirma la lista nueva",
            confirmados.join(", "),
            actuales.join(", ")
        )));
    }
    if !plan.blockers.is_empty() {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "build",
            objetivo,
            "blocked",
        );
        let motivos: Vec<&str> = plan.blockers.iter().map(|b| b.message.as_str()).collect();
        return Err(AppError::BuildBlocked(format!(
            "Build bloqueado sin construir nada: {}",
            motivos.join("; ")
        )));
    }

    let identidad = identidad.map(|Extension(i)| i);
    let actor = identidad
        .as_ref()
        .map(|identidad| identidad.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let mut claves: Vec<String> = plan
        .builds
        .iter()
        .map(|build| format!("entity:{}", build.id))
        .collect();
    let tarjetas: Vec<String> = resolucion
        .destinos
        .iter()
        .map(|(id, _)| id.clone())
        .collect();
    claves.extend(tarjetas.iter().map(|id| format!("card:{id}")));
    let elementos: Vec<ElementoTrabajo> = plan
        .builds
        .iter()
        .map(|build| ElementoTrabajo::pendiente(&build.id, &build.unit))
        .collect();
    let nuevo = NuevoTrabajo {
        kind: "build".to_owned(),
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
    let trabajo = state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            publicar_linea(
                &estado,
                &control,
                &destinos,
                None,
                &format!(
                    "construyendo {} imagen(es) de {}; ningún contenedor se reinicia",
                    plan.builds.len(),
                    plan.target_name
                ),
            );
            for aviso in &plan.warnings {
                publicar_linea(&estado, &control, &destinos, None, aviso);
            }

            // En secuencia y sin detenerse en el fallo de uno:
            // cada elemento tiene su resultado y el desenlace
            // dice el parcial.
            let mut hechas = 0usize;
            let mut fallidas = 0usize;
            for build in &plan.builds {
                let pendiente = ElementoTrabajo::pendiente(&build.id, &build.unit);
                let mut resultado = pendiente.clone();
                control.elemento_en_curso(&pendiente);
                if build.shared {
                    publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        Some(&build.id),
                        &format!(
                            "{} es compartido con {}: la imagen nueva afectará a esas \
                             tarjetas en su próximo reinicio",
                            build.id,
                            build.shared_with.join(", ")
                        ),
                    );
                }
                publicar_linea(
                    &estado,
                    &control,
                    &destinos,
                    Some(&build.id),
                    &format!("construyendo {} ({})", build.id, build.unit),
                );
                match UnitName::parse(&build.unit) {
                    Ok(unidad) => {
                        match estado
                            .systemd
                            .action_con_espera(&unidad, UnitAction::Restart, ESPERA_DE_BUILD)
                            .await
                        {
                            Ok(estado_unidad) => {
                                resultado.status = "ok".to_owned();
                                resultado.active_state =
                                    Some(estado_unidad.active_state.as_str().to_owned());
                                resultado.message = Some(
                                    "imagen construida; ningún contenedor se reinició".to_owned(),
                                );
                                hechas += 1;
                                publicar_linea(
                                    &estado,
                                    &control,
                                    &destinos,
                                    Some(&build.id),
                                    &format!(
                                        "{} construido{}; ningún contenedor se reinició",
                                        build.id,
                                        build
                                            .image
                                            .as_deref()
                                            .map(|imagen| format!(" ({imagen})"))
                                            .unwrap_or_default()
                                    ),
                                );
                            }
                            Err(error) => {
                                let (code, message) = fallo_publicable(&error, &build.unit);
                                let message = if code == "systemd_timeout" {
                                    format!(
                                        "la construcción de {} no terminó en 60 minutos: \
                                         puede seguir en systemd y su salida se lee en \
                                         el flujo",
                                        build.id
                                    )
                                } else {
                                    message
                                };
                                resultado.status = "error".to_owned();
                                resultado.code = Some(code);
                                resultado.message = Some(message.clone());
                                fallidas += 1;
                                publicar_linea(
                                    &estado,
                                    &control,
                                    &destinos,
                                    Some(&build.id),
                                    &format!("{} no se pudo construir: {message}", build.id),
                                );
                            }
                        }
                    }
                    Err(error) => {
                        let (code, message) = fallo_publicable(&error, &build.unit);
                        resultado.status = "error".to_owned();
                        resultado.code = Some(code);
                        resultado.message = Some(message);
                        fallidas += 1;
                    }
                }
                registrar_accion(
                    identidad_del_trabajo.as_ref(),
                    "build",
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
                &if fallidas == 0 {
                    format!(
                        "Build de {} hecho: {hechas} imagen(es) construida(s) y ningún \
                         contenedor reiniciado; para aplicar la imagen nueva, Update o \
                         Restart",
                        plan.target_name
                    )
                } else {
                    format!(
                        "Build de {} quedó a medias: {hechas} imagen(es) construida(s) y \
                         {fallidas} fallida(s); ningún contenedor se reinició",
                        plan.target_name
                    )
                },
            );
            avisar_modelo(&estado);
        })
    });
    registrar_accion(identidad.as_ref(), "build", objetivo, "accepted");
    Ok(ApiResponse::new(trabajo)
        .con_estado(StatusCode::ACCEPTED)
        .into_response())
}

/// `POST /api/v1/model/cards/{id}/build/plan` — el plan ligero.
pub async fn plan_build_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
) -> Result<ApiResponse<PlanDeBuild>, AppError> {
    let foto = construir(&state).await;
    let resolucion = resolver_tarjeta(&state, &foto, &id)?;
    Ok(responder_plan(identidad.as_ref(), &id, resolucion))
}

/// `POST /api/v1/model/cards/{id}/build` — ejecuta lo confirmado.
pub async fn ejecutar_build_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado = cuerpo(&bytes)?;
    let foto = construir(&state).await;
    let resolucion = resolver_tarjeta(&state, &foto, &id)?;
    ejecutar(state, identidad, &id, confirmado, resolucion)
}

/// `POST /api/v1/model/entities/{file}/build/plan` — la ficha.
pub async fn plan_build_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
) -> Result<ApiResponse<PlanDeBuild>, AppError> {
    let foto = construir(&state).await;
    let resolucion = resolver_entidad(&foto, &archivo)?;
    Ok(responder_plan(identidad.as_ref(), &archivo, resolucion))
}

/// `POST /api/v1/model/entities/{file}/build` — la ficha ejecuta.
pub async fn ejecutar_build_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(archivo): Path<String>,
    bytes: Bytes,
) -> Result<Response, AppError> {
    let confirmado = cuerpo(&bytes)?;
    let foto = construir(&state).await;
    let resolucion = resolver_entidad(&foto, &archivo)?;
    ejecutar(state, identidad, &archivo, confirmado, resolucion)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::podman::fake::{FakeBorrado, FakeInventario};
    use crate::podman::{ContenedorReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus,
    };
    use crate::test_support::{Entorno, entorno_con_borrado, peticion_json};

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

    /// La casa base: tarjeta web con dos servicios que comparten
    /// el mismo `.build`, todo lo demás en marcha.
    async fn casa() -> (Entorno, Arc<FakeSystemd>) {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("db.service", "db.container", true),
            unidad("app-build.service", "app.build", false),
        ]));
        let inventario = Inventario {
            contenedores: vec![contenedor("systemd-web"), contenedor("systemd-db")],
            ..Inventario::default()
        };
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(inventario)),
            Arc::new(FakeBorrado::new()),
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
            "db.container",
            "[Container]\nImage=app.build\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "app.build",
            "[Build]\nFile=Containerfile\nImageTag=localhost/app:latest\n",
        );
        escribir(&entorno, "Containerfile", "FROM scratch\n");
        (entorno, systemd)
    }

    /// Pide el plan de Build de una tarjeta.
    async fn plan(entorno: &Entorno, tarjeta: &str) -> (StatusCode, Value) {
        peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/model/cards/{tarjeta}/build/plan"),
            json!({}),
        )
        .await
    }

    /// El cuerpo confirmado que sale de un plan enseñado.
    fn confirmado(plan: &Value) -> Value {
        json!({
            "builds": plan["builds"]
                .as_array()
                .expect("builds del plan")
                .iter()
                .map(|build| build["id"].clone())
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

    /// Ejecuta el Build confirmado de una tarjeta y lo espera.
    async fn ejecutar_y_esperar(entorno: &Entorno, tarjeta: &str, plan: &Value) -> Value {
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/model/cards/{tarjeta}/build"),
            confirmado(plan),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert_eq!(cuerpo["data"]["kind"], "build", "{cuerpo}");
        esperar(entorno, &cuerpo).await
    }

    /// El `.build` compartido por dos servicios se construye una
    /// sola vez y ningún contenedor se reinicia.
    #[tokio::test]
    async fn build_de_tarjeta_deduplicado_sin_reiniciar() {
        let (entorno, systemd) = casa().await;

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["builds"].as_array().map(Vec::len), Some(1), "{plan}");
        assert_eq!(plan["builds"][0]["id"], "app.build");
        assert_eq!(plan["builds"][0]["unit"], "app-build.service");
        assert_eq!(plan["builds"][0]["image"], "localhost/app:latest");
        assert_eq!(plan["builds"][0]["shared"], false, "{plan}");
        assert_eq!(
            plan["builds"][0]["affected_services"],
            json!(["db.container", "web.container"]),
            "{plan}"
        );

        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(cuerpo["data"]["state"], "completed", "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("app-build.service".to_owned(), UnitAction::Restart)],
            "solo la unidad del build, ningún contenedor"
        );
        let salida = cuerpo["data"]["output"].to_string();
        assert!(salida.contains("ningún contenedor se reinició"), "{cuerpo}");
        assert!(salida.contains("Update o Restart"), "{cuerpo}");
    }

    /// Un `.build` compartido avisa de las tarjetas afectadas y
    /// el trabajo se sigue desde todas ellas.
    #[tokio::test]
    async fn el_build_compartido_avisa_de_las_afectadas() {
        let (entorno, systemd) = casa().await;
        escribir(
            &entorno,
            "solo.container",
            "[Container]\nImage=app.build\nLabel=podpot.stack=otra\n",
        );
        let _ = systemd;

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["builds"][0]["shared"], true, "{plan}");
        assert_eq!(plan["builds"][0]["shared_with"], json!(["otra"]), "{plan}");
        let afectadas: Vec<&str> = plan["builds"][0]["affected_cards"]
            .as_array()
            .expect("afectadas")
            .iter()
            .filter_map(|tarjeta| tarjeta["name"].as_str())
            .collect();
        assert_eq!(afectadas, ["otra", "web"], "{plan}");

        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", plan).await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        let tarjetas: Vec<&str> = cuerpo["data"]["card_ids"]
            .as_array()
            .expect("tarjetas del trabajo")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(tarjetas, ["label:otra", "label:web"], "{cuerpo}");
        assert!(
            cuerpo["data"]["output"]
                .to_string()
                .contains("es compartido con otra"),
            "{cuerpo}"
        );
    }

    /// Sin `.build` referenciado, el plan lo dice con el motivo
    /// y ejecutar bloquea sin crear trabajo.
    #[tokio::test]
    async fn sin_builds_el_plan_lo_dice_y_no_ejecuta() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            true,
        )]));
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
            Arc::new(FakeBorrado::new()),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], false, "{cuerpo}");
        assert_eq!(
            cuerpo["data"]["blockers"][0]["code"], "no_builds",
            "{cuerpo}"
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/build",
            confirmado(&cuerpo["data"]),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "build_blocked", "{cuerpo}");
        assert!(systemd.acciones_ejecutadas().is_empty());
    }

    /// Un build que falla se dice con su unidad y no detiene el
    /// otro del mismo trabajo.
    #[tokio::test]
    async fn un_fallo_no_detiene_los_demas() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container", true),
            unidad("extra.service", "extra.container", true),
            unidad("app-build.service", "app.build", false),
            unidad("extra-build.service", "extra.build", false),
        ]));
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
            Arc::new(FakeBorrado::new()),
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
            "extra.container",
            "[Container]\nImage=extra.build\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "app.build",
            "[Build]\nFile=Containerfile\nImageTag=localhost/app:latest\n",
        );
        escribir(
            &entorno,
            "extra.build",
            "[Build]\nFile=Containerfile\nImageTag=localhost/extra:latest\n",
        );
        escribir(&entorno, "Containerfile", "FROM scratch\n");
        systemd.fallar_al_accionar("app-build.service");

        let (_, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(cuerpo["data"]["executable"], true, "{cuerpo}");
        let cuerpo = ejecutar_y_esperar(&entorno, "label%3Aweb", &cuerpo["data"]).await;
        assert_eq!(cuerpo["data"]["outcome"], "partial", "{cuerpo}");
        let elementos = cuerpo["data"]["elements"].as_array().expect("elementos");
        let app = elementos
            .iter()
            .find(|e| e["id"] == "app.build")
            .expect("app");
        assert_eq!(app["status"], "error", "{cuerpo}");
        let extra = elementos
            .iter()
            .find(|e| e["id"] == "extra.build")
            .expect("extra");
        assert_eq!(extra["status"], "ok", "{cuerpo}");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("extra-build.service".to_owned(), UnitAction::Restart)],
            "el otro build se construyó igualmente"
        );
    }

    /// La membresía que cambia desde el plan bloquea sin ejecutar.
    #[tokio::test]
    async fn el_plan_cambiado_bloquea_sin_ejecutar() {
        let (entorno, systemd) = casa().await;
        let (_, cuerpo) = plan(&entorno, "label%3Aweb").await;
        let plan = cuerpo["data"].clone();
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aweb/build",
            confirmado(&plan),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "build_plan_changed", "{cuerpo}");
        assert!(systemd.acciones_ejecutadas().is_empty());
    }

    /// Una referencia rota bloquea el plan entero con su código.
    #[tokio::test]
    async fn la_referencia_rota_bloquea_el_plan() {
        let systemd = Arc::new(FakeSystemd::con([unidad(
            "web.service",
            "web.container",
            true,
        )]));
        let entorno = entorno_con_borrado(
            systemd,
            Arc::new(FakeInventario::con(Inventario::default())),
            Arc::new(FakeBorrado::new()),
            &[],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=missing.build\nLabel=podpot.stack=web\n",
        );

        let (status, cuerpo) = plan(&entorno, "label%3Aweb").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], false, "{cuerpo}");
        let codigos: Vec<&str> = cuerpo["data"]["blockers"]
            .as_array()
            .expect("bloqueos")
            .iter()
            .filter_map(|bloqueo| bloqueo["code"].as_str())
            .collect();
        assert!(codigos.contains(&"broken_reference"), "{cuerpo}");
    }

    /// La ficha del `.build` construye por la misma vía, y lo
    /// que no es un `.build` contesta `404`.
    #[tokio::test]
    async fn la_ficha_del_build_construye() {
        let (entorno, systemd) = casa().await;

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/app.build/build/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["target_type"], "entity", "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], true, "{cuerpo}");

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/app.build/build",
            confirmado(&cuerpo["data"]),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        let cuerpo = esperar(&entorno, &cuerpo).await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("app-build.service".to_owned(), UnitAction::Restart)]
        );

        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/build/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
    }

    /// La tarjeta propia puede construir, avisada de que la
    /// imagen nueva espera a su próximo reinicio.
    #[tokio::test]
    async fn la_propia_construye_con_aviso() {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("podpot.service", "podpot.container", true),
            unidad("podpot-build.service", "podpot.build", false),
        ]));
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
            Arc::new(FakeBorrado::new()),
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(
            &entorno,
            "podpot.container",
            "[Container]\nImage=podpot.build\n",
        );
        escribir(
            &entorno,
            "podpot.build",
            "[Build]\nFile=Containerfile\nImageTag=localhost/podpot:latest\n",
        );
        escribir(&entorno, "Containerfile", "FROM scratch\n");

        let (status, cuerpo) = plan(&entorno, "own%3Apodpot.container").await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["executable"], true, "{cuerpo}");
        assert!(
            cuerpo["data"]["warnings"]
                .to_string()
                .contains("próximo reinicio"),
            "{cuerpo}"
        );

        let cuerpo = ejecutar_y_esperar(&entorno, "own%3Apodpot.container", &cuerpo["data"]).await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(
            systemd.acciones_ejecutadas(),
            [("podpot-build.service".to_owned(), UnitAction::Restart)],
            "podpot no se reinició"
        );
    }
}

//! Las rutas de política `AutoUpdate=` gobernada.
//!
//! Plan y ejecución en dos llamadas por servicio, por
//! tarjeta y para aplicar el defecto de Ajustes a los
//! existentes, en el molde de Down y Build: el plan
//! lista los archivos exactos con huella, bloqueos,
//! avisos y exclusiones, y ejecutar devuelve la lista
//! confirmada y re-resuelve contra el modelo. Cambiar
//! la política reescribe solo esa línea validando con
//! el generador, con copias previas y una recarga, sin
//! reiniciar ni descargar nada: la marca pendiente
//! vive hasta recrear el contenedor.
//!
//! La propia no se activa desde el panel; quitarle la
//! política puesta a mano y aplicar el defecto a
//! existentes piden reautenticación reciente. El
//! interruptor ordinario no la pide. Cada plan y cada
//! ejecución se registran sin contenido.

use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::ajustes::PoliticaDefecto;
use crate::api::borrado::BloqueoDelPlan;
use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::editor::generador::EstadoGenerador;
use crate::editor::{ArchivoDelPlan, GuardadoSeguro, Huella, ResultadoPolitica};
use crate::error::AppError;
use crate::modelo::{self, InstantaneaModelo, Servicio};
use crate::state::AppState;

/// Un archivo del plan de política, con su huella.
#[derive(Debug, Clone, Serialize)]
pub struct ArchivoPlanPolitica {
    /// Archivo `.container` que se tocaría.
    pub file_name: String,
    /// Servicio dueño del archivo.
    pub service_id: String,
    /// Tarjeta del servicio.
    pub card_id: String,
    /// Nombre de la tarjeta.
    pub card_name: String,
    /// Política declarada normalizada de origen.
    pub current_policy: String,
    /// Huella al pedir el plan.
    pub fingerprint: Huella,
    /// Si ejecutar cambiaría el archivo.
    pub changes: bool,
}

/// El plan exacto de un cambio de política.
#[derive(Debug, Clone, Serialize)]
pub struct PlanPolitica {
    /// `service`, `card` o `default`.
    pub target_type: String,
    /// Identidad del objetivo.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// Política destino: `none`, `registry` o `local`.
    pub policy: String,
    /// Archivos exactos del plan, con huella.
    pub files: Vec<ArchivoPlanPolitica>,
    /// Servicios que ya están en la política destino
    /// al aplicar el defecto: no se tocan.
    pub unchanged_services: Vec<String>,
    /// Bloqueos: con alguno, ejecutar no toca nada en
    /// el interruptor.
    pub blockers: Vec<BloqueoDelPlan>,
    /// Exclusiones dichas al aplicar el defecto.
    pub exclusions: Vec<BloqueoDelPlan>,
    /// Avisos que no bloquean.
    pub warnings: Vec<String>,
    /// Si el plan se puede ejecutar tal cual.
    pub executable: bool,
    /// Si nada cambiaría.
    pub unchanged: bool,
    /// Si ejecutar pide reautenticación reciente.
    pub requires_reauth: bool,
    /// Estado del generador que validaría.
    pub generator: EstadoGenerador,
}

/// El resultado de ejecutar un plan de política.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoPlanPolitica {
    /// `service`, `card` o `default`.
    pub target_type: String,
    /// Identidad del objetivo.
    pub target_id: String,
    /// Nombre visible del objetivo.
    pub target_name: String,
    /// Política destino aplicada.
    pub policy: String,
    /// Resultado por archivo.
    pub files: Vec<crate::editor::ArchivoPoliticaResultado>,
    /// Si se pidió la única recarga.
    pub reloaded: bool,
    /// Si nada cambió.
    pub unchanged: bool,
    /// Si algún elemento falló y el resto se aplicó.
    pub partial: bool,
}

/// El cuerpo del plan de interruptor.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedirPlan {
    policy: String,
}

/// El cuerpo de ejecutar el interruptor.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EjecutarPlan {
    policy: String,
    files: Vec<ArchivoDelPlan>,
}

/// El cuerpo del plan de aplicar el defecto: vacío,
/// la política sale de Ajustes y no del cliente.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PedirAplicarDefecto {}

/// El pipeline compuesto desde el estado.
fn pipeline(state: &AppState) -> GuardadoSeguro<'_> {
    GuardadoSeguro::new(
        &state.config.quadlet_dir,
        state.config.backup_dir.as_deref(),
        state.generador.as_ref(),
        state.systemd.as_ref(),
    )
}

/// Quién actúa, para copias y registro.
fn actor(identidad: Option<&Extension<SessionIdentity>>) -> &str {
    identidad
        .map(|Extension(i)| i.sub.as_str())
        .unwrap_or("sin-sesion")
}

/// Deserializa un cuerpo sin citar el valor recibido.
fn cuerpo<T: for<'de> Deserialize<'de>>(bytes: &[u8], que: &str) -> Result<T, AppError> {
    serde_json::from_slice(bytes).map_err(|causa| {
        tracing::debug!(error = %causa, "cuerpo de política rechazado");
        AppError::BadRequest(format!("el cuerpo no es {que} válido"))
    })
}

/// La política destino del cuerpo, o el rechazo.
fn politica_destino(valor: &str) -> Result<PoliticaDefecto, AppError> {
    PoliticaDefecto::parse(valor).ok_or_else(|| {
        AppError::BadRequest("la política tiene que ser none, registry o local".to_owned())
    })
}

/// Si la imagen declarada es local sin registro.
fn es_local(imagen: &str) -> bool {
    let imagen = imagen.trim();
    if let Some(hex) = imagen.strip_prefix("sha256:") {
        return hex.len() >= 12 && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if imagen.len() == 64 && imagen.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    imagen.split('/').next() == Some("localhost")
}

/// Si la referencia está totalmente cualificada con
/// registro: primer tramo con punto o puerto, o
/// `localhost` con puerto.
fn cualificada(imagen: &str) -> bool {
    let nombre = imagen.trim().split('@').next().unwrap_or_default();
    let primero = nombre.split('/').next().unwrap_or_default();
    nombre.contains('/') && (primero.contains('.') || primero.contains(':'))
}

/// El bloqueo de referencia para una política, si lo
/// hay, con su salida. Solo `registry` bloquea;
/// `local` sobre registro avisa aparte.
fn bloqueo_de_referencia(
    foto: &InstantaneaModelo,
    servicio: &Servicio,
    destino: PoliticaDefecto,
) -> Option<BloqueoDelPlan> {
    if destino != PoliticaDefecto::Registry {
        return None;
    }
    let bloqueo = |code: &str, message: String| BloqueoDelPlan {
        code: code.to_owned(),
        message,
        file_name: Some(servicio.id.clone()),
        used_by: Vec::new(),
    };
    // Resuelta por .image o .build: registry no la
    // autoactualiza; su vía es local.
    if let Some(referencia) = servicio
        .references
        .iter()
        .find(|referencia| referencia.key == "Image")
        && let Some(destino_id) = &referencia.target_id
        && let Some(recurso) = foto.resources.iter().find(|recurso| {
            &recurso.id == destino_id && matches!(recurso.kind.as_str(), "image" | "build")
        })
    {
        return Some(bloqueo(
            "auto_update_registry_via_resource",
            format!(
                "{} resuelve su imagen por {} ({}): AutoUpdate=registry no la autoactualizaría; usa local para que Podman compare con la imagen ya descargada o construida",
                servicio.id, recurso.id, recurso.kind
            ),
        ));
    }
    let Some(imagen) = servicio
        .image
        .as_deref()
        .map(str::trim)
        .filter(|i| !i.is_empty())
    else {
        return Some(bloqueo(
            "auto_update_no_image",
            format!(
                "{} no declara Image=: sin imagen no hay política registry que aplicar; declara la imagen en el editor",
                servicio.id
            ),
        ));
    };
    if imagen.contains('@') {
        return Some(bloqueo(
            "auto_update_digest_pinned",
            format!(
                "{} fija su imagen por digest: AutoUpdate=registry no la movería nunca; quita el digest de Image= o usa local",
                servicio.id
            ),
        ));
    }
    if es_local(imagen) {
        return Some(bloqueo(
            "auto_update_local_image",
            format!(
                "{} usa una imagen local: AutoUpdate=registry no tiene registro que consultar; usa local",
                servicio.id
            ),
        ));
    }
    if !cualificada(imagen) {
        return Some(bloqueo(
            "auto_update_unqualified_image",
            format!(
                "{} declara una imagen sin cualificar: AutoUpdate=registry exige referencia totalmente cualificada; escribe el registro en Image=, por ejemplo docker.io/library/…",
                servicio.id
            ),
        ));
    }
    None
}

/// El aviso de `local` sobre fuente de registro sin
/// paso local, sin bloquear.
fn aviso_local_sin_paso(
    foto: &InstantaneaModelo,
    servicio: &Servicio,
    destino: PoliticaDefecto,
) -> Option<String> {
    if destino != PoliticaDefecto::Local {
        return None;
    }
    let por_recurso = servicio
        .references
        .iter()
        .find(|referencia| referencia.key == "Image")
        .and_then(|referencia| referencia.target_id.as_ref())
        .is_some_and(|destino_id| {
            foto.resources.iter().any(|recurso| {
                &recurso.id == destino_id && matches!(recurso.kind.as_str(), "image" | "build")
            })
        });
    if por_recurso {
        return None;
    }
    let imagen = servicio.image.as_deref().unwrap_or_default();
    if es_local(imagen) || imagen.is_empty() {
        return None;
    }
    Some(format!(
        "{} pasará a local sobre una imagen de registro sin paso local: solo se autoactualizará cuando la imagen nueva ya esté en disco, por ejemplo tras un Update manual",
        servicio.id
    ))
}

/// Lo resuelto para planificar: objetivo y servicios.
struct Resolucion {
    target_type: &'static str,
    target_id: String,
    target_name: String,
    servicios: Vec<Servicio>,
    /// Aplicar el defecto: parcial y exclusiones.
    aplicar_defecto: bool,
}

/// Compone el plan contra el modelo y el disco.
async fn componer_plan(
    state: &AppState,
    foto: &InstantaneaModelo,
    resolucion: &Resolucion,
    destino: PoliticaDefecto,
) -> PlanPolitica {
    let mut files = Vec::new();
    let mut blockers = Vec::new();
    let mut exclusions = Vec::new();
    let mut warnings = Vec::new();
    let mut unchanged_services = Vec::new();
    let tuberia = pipeline(state);

    for servicio in &resolucion.servicios {
        let propia = servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id);
        if resolucion.aplicar_defecto && propia {
            exclusions.push(BloqueoDelPlan {
                code: "protected_unit".to_owned(),
                message: format!(
                    "{} es la unidad propia de podpot: el defecto no se le aplica desde el panel",
                    servicio.id
                ),
                file_name: Some(servicio.id.clone()),
                used_by: Vec::new(),
            });
            continue;
        }
        match tuberia.candidato_politica(&servicio.id, destino).await {
            Ok(candidato) => {
                if resolucion.aplicar_defecto && !candidato.changes {
                    unchanged_services.push(servicio.id.clone());
                    continue;
                }
                if candidato.changes {
                    if !servicio.file.valid || servicio.blocked {
                        let motivo = if !servicio.file.valid {
                            format!(
                                "{} no parsea sin errores: arregla el archivo en el editor antes de cambiar su política",
                                servicio.id
                            )
                        } else {
                            format!(
                                "{} está bloqueado por una discrepancia: resuélvela antes de cambiar su política",
                                servicio.id
                            )
                        };
                        let bloqueo = BloqueoDelPlan {
                            code: "invalid_or_blocked".to_owned(),
                            message: motivo,
                            file_name: Some(servicio.id.clone()),
                            used_by: Vec::new(),
                        };
                        if resolucion.aplicar_defecto {
                            exclusions.push(bloqueo);
                            continue;
                        }
                        blockers.push(bloqueo);
                    }
                    if let Some(bloqueo) = bloqueo_de_referencia(foto, servicio, destino) {
                        if resolucion.aplicar_defecto {
                            exclusions.push(bloqueo);
                            continue;
                        }
                        blockers.push(bloqueo);
                    }
                    if let Some(aviso) = aviso_local_sin_paso(foto, servicio, destino) {
                        warnings.push(aviso);
                    }
                }
                files.push(ArchivoPlanPolitica {
                    file_name: candidato.file_name,
                    service_id: servicio.id.clone(),
                    card_id: servicio.card_id.clone(),
                    card_name: servicio.card_name.clone(),
                    current_policy: candidato.current_policy,
                    fingerprint: candidato.fingerprint,
                    changes: candidato.changes,
                });
            }
            Err(error) => {
                let bloqueo = BloqueoDelPlan {
                    code: "auto_update_blocked".to_owned(),
                    message: error.to_string(),
                    file_name: Some(servicio.id.clone()),
                    used_by: Vec::new(),
                };
                if resolucion.aplicar_defecto {
                    exclusions.push(bloqueo);
                } else {
                    blockers.push(bloqueo);
                }
            }
        }
    }

    let generator = state.generador.estado();
    let hay_cambios = files.iter().any(|archivo| archivo.changes);
    if hay_cambios && !generator.available {
        blockers.push(BloqueoDelPlan {
            code: "generator_unavailable".to_owned(),
            message: generator.message.clone().unwrap_or_else(|| {
                "sin generador alcanzable no se cambia ninguna política".to_owned()
            }),
            file_name: None,
            used_by: Vec::new(),
        });
    }
    if destino != PoliticaDefecto::None && hay_cambios {
        // El aviso sale del estado real del temporizador:
        // activo no avisa de mentira y parado o degradado
        // dice que la política no se aplicará sola.
        let aviso = match state.systemd.temporizador().await {
            Ok(estado) => estado.aviso_para_politica(),
            Err(_) => Some(crate::modelo::AVISO_TEMPORIZADOR_DESCONOCIDO.to_owned()),
        };
        if let Some(aviso) = aviso {
            warnings.push(format!(
                "{aviso}; la política queda declarada y pendiente hasta recrear cada contenedor"
            ));
        }
    }
    if destino == PoliticaDefecto::None
        && hay_cambios
        && resolucion.servicios.iter().any(|servicio| {
            servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id)
        })
    {
        warnings.push(
            "quitar la política de podpot no corta nada: el panel sigue en marcha".to_owned(),
        );
    }

    PlanPolitica {
        target_type: resolucion.target_type.to_owned(),
        target_id: resolucion.target_id.clone(),
        target_name: resolucion.target_name.clone(),
        policy: destino.as_str().to_owned(),
        unchanged: !hay_cambios,
        executable: blockers.is_empty(),
        requires_reauth: resolucion.aplicar_defecto
            || (destino == PoliticaDefecto::None
                && resolucion.servicios.iter().any(|servicio| {
                    (servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id))
                        && servicio.auto_update_policy.declared != "none"
                })),
        files,
        unchanged_services,
        blockers,
        exclusions,
        warnings,
        generator,
    }
}

/// Resuelve un servicio contra el modelo.
async fn resolver_servicio(
    state: &AppState,
    file_name: &str,
) -> Result<(InstantaneaModelo, Resolucion), AppError> {
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let servicio = foto
        .services
        .iter()
        .find(|servicio| servicio.id == file_name)
        .cloned()
        .ok_or_else(|| AppError::NotFound(format!("el servicio `{file_name}` no existe")))?;
    Ok((
        foto,
        Resolucion {
            target_type: "service",
            target_id: servicio.id.clone(),
            target_name: servicio.name.clone(),
            servicios: vec![servicio],
            aplicar_defecto: false,
        },
    ))
}

/// Resuelve una tarjeta contra el modelo.
async fn resolver_tarjeta(
    state: &AppState,
    card_id: &str,
) -> Result<(InstantaneaModelo, Resolucion), AppError> {
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let tarjeta = foto
        .cards
        .iter()
        .find(|tarjeta| tarjeta.id == card_id)
        .ok_or_else(|| AppError::NotFound(format!("la tarjeta `{card_id}` no existe")))?;
    let servicios: Vec<Servicio> = tarjeta
        .service_ids
        .iter()
        .filter_map(|id| foto.services.iter().find(|s| &s.id == id).cloned())
        .collect();
    Ok((
        foto.clone(),
        Resolucion {
            target_type: "card",
            target_id: tarjeta.id.clone(),
            target_name: tarjeta.name.clone(),
            servicios,
            aplicar_defecto: false,
        },
    ))
}

/// Resuelve aplicar el defecto: todos los servicios.
async fn resolver_defecto(state: &AppState) -> (InstantaneaModelo, Resolucion, PoliticaDefecto) {
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let destino = state.ajustes.foto().ajustes.default_auto_update;
    let servicios = foto.services.clone();
    (
        foto,
        Resolucion {
            target_type: "default",
            target_id: "default".to_owned(),
            target_name: "servicios existentes".to_owned(),
            servicios,
            aplicar_defecto: true,
        },
        destino,
    )
}

/// La guarda de la propia y de reautenticación según
/// el objetivo y el destino, antes de planificar o
/// ejecutar.
fn guarda(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    resolucion: &Resolucion,
    destino: PoliticaDefecto,
) -> Result<(), AppError> {
    if resolucion.aplicar_defecto {
        exigir_autenticacion_reciente(identidad.map(|Extension(i)| i))?;
        return Ok(());
    }
    // La propia solo bloquea si el destino cambiaría su
    // declarada a una política activa: ya declarada a
    // mano y destino igual no activa nada nuevo.
    let propia_cambia = resolucion.servicios.iter().any(|servicio| {
        (servicio.protected || state.identidad_actual().es_quadlet_propia(&servicio.id))
            && servicio.auto_update_policy.declared != destino.as_str()
    });
    if propia_cambia && destino != PoliticaDefecto::None {
        return Err(AppError::ProtectedUnit(
            "podpot no se activa la autoactualización a sí mismo desde el panel: si la quieres, declárala a mano en su Quadlet y asume el corte"
                .to_owned(),
        ));
    }
    if propia_cambia && destino == PoliticaDefecto::None {
        exigir_autenticacion_reciente(identidad.map(|Extension(i)| i))?;
    }
    Ok(())
}

/// El objetivo que se registra: destino y política,
/// nunca contenido.
fn objetivo(resolucion: &Resolucion, destino: PoliticaDefecto) -> String {
    format!(
        "{}:{} politica={}",
        resolucion.target_type,
        resolucion.target_id,
        destino.as_str()
    )
}

/// Planifica y registra el plan.
async fn planificar(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    foto: &InstantaneaModelo,
    resolucion: &Resolucion,
    destino: PoliticaDefecto,
    accion: &str,
) -> Result<PlanPolitica, AppError> {
    let resultado = guarda(state, identidad, resolucion, destino);
    let plan = match resultado {
        Ok(()) => Ok(componer_plan(state, foto, resolucion, destino).await),
        Err(error) => Err(error),
    };
    registrar_accion(
        identidad.map(|Extension(i)| i),
        accion,
        &objetivo(resolucion, destino),
        if plan.is_ok() { "ok" } else { "error" },
    );
    plan
}

/// Ejecuta el plan confirmado y registra el desenlace.
async fn ejecutar(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    foto: &InstantaneaModelo,
    resolucion: &Resolucion,
    destino: PoliticaDefecto,
    confirmados: &[ArchivoDelPlan],
    accion: &str,
) -> Result<ResultadoPlanPolitica, AppError> {
    let resultado =
        ejecutar_interno(state, identidad, foto, resolucion, destino, confirmados).await;
    let desenlace = match &resultado {
        Ok(resultado) if resultado.partial => "partial",
        Ok(_) => "ok",
        Err(_) => "error",
    };
    registrar_accion(
        identidad.map(|Extension(i)| i),
        accion,
        &objetivo(resolucion, destino),
        desenlace,
    );
    if resultado.is_ok() {
        avisar_modelo(state);
    }
    resultado
}

/// La ejecución sin registro: guarda, plan rehecho y
/// lista confirmada contra la rehecha.
async fn ejecutar_interno(
    state: &AppState,
    identidad: Option<&Extension<SessionIdentity>>,
    foto: &InstantaneaModelo,
    resolucion: &Resolucion,
    destino: PoliticaDefecto,
    confirmados: &[ArchivoDelPlan],
) -> Result<ResultadoPlanPolitica, AppError> {
    guarda(state, identidad, resolucion, destino)?;
    let plan = componer_plan(state, foto, resolucion, destino).await;
    if !plan.blockers.is_empty() {
        let motivos: Vec<String> = plan
            .blockers
            .iter()
            .map(|bloqueo| bloqueo.message.clone())
            .collect();
        return Err(AppError::AutoUpdateBlocked(motivos.join("; ")));
    }
    if !resolucion.aplicar_defecto {
        // Interruptor estricto: la membresía ejecutada
        // es la confirmada entera o no se escribe nada.
        let del_plan: Vec<&str> = plan
            .files
            .iter()
            .map(|archivo| archivo.file_name.as_str())
            .collect();
        let confirmados_nombres: Vec<&str> = confirmados
            .iter()
            .map(|archivo| archivo.file_name.as_str())
            .collect();
        if del_plan != confirmados_nombres {
            return Err(AppError::AutoUpdatePlanChanged(
                "la lista de archivos cambió desde el plan: vuelve a pedir el plan".to_owned(),
            ));
        }
        let resultado: ResultadoPolitica = pipeline(state)
            .ejecutar_politica(confirmados, destino, actor(identidad), false)
            .await?;
        return Ok(ResultadoPlanPolitica {
            target_type: resolucion.target_type.to_owned(),
            target_id: resolucion.target_id.clone(),
            target_name: resolucion.target_name.clone(),
            policy: destino.as_str().to_owned(),
            files: resultado.files,
            reloaded: resultado.reloaded,
            unchanged: resultado.unchanged,
            partial: resultado.partial,
        });
    }
    // Aplicar el defecto es parcial por elemento: solo
    // se toca lo confirmado; lo confirmado que ahora
    // está excluido —propia, inválido o referencia que
    // bloquea— falla dicho por elemento y el resto se
    // aplica; lo nuevo que cambiaría y no se confirmó
    // no se toca.
    let excluidos: std::collections::HashMap<&str, &str> = plan
        .exclusions
        .iter()
        .filter_map(|exclusion| {
            exclusion
                .file_name
                .as_deref()
                .map(|nombre| (nombre, exclusion.message.as_str()))
        })
        .collect();
    let mut ejecutables: Vec<ArchivoDelPlan> = Vec::new();
    let mut fallidos: Vec<crate::editor::ArchivoPoliticaResultado> = Vec::new();
    for confirmado in confirmados {
        match excluidos.get(confirmado.file_name.as_str()) {
            Some(motivo) => fallidos.push(crate::editor::ArchivoPoliticaResultado {
                file_name: confirmado.file_name.clone(),
                status: "failed".to_owned(),
                fingerprint: None,
                backup_id: None,
                message: Some((*motivo).to_owned()),
            }),
            None => ejecutables.push(confirmado.clone()),
        }
    }
    let resultado: ResultadoPolitica = pipeline(state)
        .ejecutar_politica(&ejecutables, destino, actor(identidad), true)
        .await?;
    let mut files = resultado.files;
    files.extend(fallidos);
    files.sort_by_key(|archivo| {
        confirmados
            .iter()
            .position(|confirmado| confirmado.file_name == archivo.file_name)
            .unwrap_or(usize::MAX)
    });
    let partial = resultado.partial || files.iter().any(|archivo| archivo.status == "failed");
    Ok(ResultadoPlanPolitica {
        target_type: resolucion.target_type.to_owned(),
        target_id: resolucion.target_id.clone(),
        target_name: resolucion.target_name.clone(),
        policy: destino.as_str().to_owned(),
        unchanged: resultado.unchanged && !partial,
        files,
        reloaded: resultado.reloaded,
        partial,
    })
}

/// `POST /api/v1/model/entities/{file}/auto-update/plan`
pub async fn plan_servicio(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<PlanPolitica>), AppError> {
    let peticion: PedirPlan = cuerpo(&bytes, "un plan de política")?;
    let destino = politica_destino(&peticion.policy)?;
    let (foto, resolucion) = resolver_servicio(&state, &nombre).await?;
    let plan = planificar(
        &state,
        identidad.as_ref(),
        &foto,
        &resolucion,
        destino,
        "auto-update-plan",
    )
    .await?;
    Ok((StatusCode::OK, ApiResponse::new(plan)))
}

/// `POST /api/v1/model/entities/{file}/auto-update`
pub async fn ejecutar_servicio(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(nombre): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<ResultadoPlanPolitica>), AppError> {
    let peticion: EjecutarPlan = cuerpo(&bytes, "una ejecución de política")?;
    let destino = politica_destino(&peticion.policy)?;
    let (foto, resolucion) = resolver_servicio(&state, &nombre).await?;
    let resultado = ejecutar(
        &state,
        identidad.as_ref(),
        &foto,
        &resolucion,
        destino,
        &peticion.files,
        "auto-update",
    )
    .await?;
    Ok((StatusCode::OK, ApiResponse::new(resultado)))
}

/// `POST /api/v1/model/cards/{id}/auto-update/plan`
pub async fn plan_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<PlanPolitica>), AppError> {
    let peticion: PedirPlan = cuerpo(&bytes, "un plan de política")?;
    let destino = politica_destino(&peticion.policy)?;
    let (foto, resolucion) = resolver_tarjeta(&state, &id).await?;
    let plan = planificar(
        &state,
        identidad.as_ref(),
        &foto,
        &resolucion,
        destino,
        "auto-update-plan",
    )
    .await?;
    Ok((StatusCode::OK, ApiResponse::new(plan)))
}

/// `POST /api/v1/model/cards/{id}/auto-update`
pub async fn ejecutar_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path(id): Path<String>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<ResultadoPlanPolitica>), AppError> {
    let peticion: EjecutarPlan = cuerpo(&bytes, "una ejecución de política")?;
    let destino = politica_destino(&peticion.policy)?;
    let (foto, resolucion) = resolver_tarjeta(&state, &id).await?;
    let resultado = ejecutar(
        &state,
        identidad.as_ref(),
        &foto,
        &resolucion,
        destino,
        &peticion.files,
        "auto-update",
    )
    .await?;
    Ok((StatusCode::OK, ApiResponse::new(resultado)))
}

/// `POST /api/v1/settings/default-auto-update/apply/plan`
pub async fn plan_aplicar_defecto(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<PlanPolitica>), AppError> {
    let _peticion: PedirAplicarDefecto = cuerpo(&bytes, "un plan de aplicar el defecto")?;
    let (foto, resolucion, destino) = resolver_defecto(&state).await;
    let plan = planificar(
        &state,
        identidad.as_ref(),
        &foto,
        &resolucion,
        destino,
        "auto-update-default-apply-plan",
    )
    .await?;
    Ok((StatusCode::OK, ApiResponse::new(plan)))
}

/// `POST /api/v1/settings/default-auto-update/apply`
pub async fn ejecutar_aplicar_defecto(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    bytes: Bytes,
) -> Result<(StatusCode, ApiResponse<ResultadoPlanPolitica>), AppError> {
    let peticion: EjecutarPlan = cuerpo(&bytes, "una ejecución de aplicar el defecto")?;
    let confirmada = politica_destino(&peticion.policy)?;
    let (foto, resolucion, destino) = resolver_defecto(&state).await;
    if confirmada != destino {
        registrar_accion(
            identidad.as_ref().map(|Extension(i)| i),
            "auto-update-default-apply",
            &objetivo(&resolucion, destino),
            "error",
        );
        return Err(AppError::AutoUpdatePlanChanged(
            "la política por defecto cambió en Ajustes desde el plan: vuelve a pedir el plan"
                .to_owned(),
        ));
    }
    let resultado = ejecutar(
        &state,
        identidad.as_ref(),
        &foto,
        &resolucion,
        destino,
        &peticion.files,
        "auto-update-default-apply",
    )
    .await?;
    Ok((StatusCode::OK, ApiResponse::new(resultado)))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::ajustes::{Ajustes, PoliticaDefecto};
    use crate::podman::fake::{FakeBorrado, FakeInventario};
    use crate::podman::{ContenedorReal, Inventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus,
    };
    use crate::test_support::{Entorno, entorno_con_borrado, peticion_json};

    fn unidad(nombre: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(nombre).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(archivo),
        }
    }

    fn contenedor(nombre: &str, etiqueta: Option<&str>) -> ContenedorReal {
        let mut contenedor = ContenedorReal {
            id: format!("id-{nombre}"),
            nombre: nombre.to_owned(),
            estado: "running".to_owned(),
            ..ContenedorReal::default()
        };
        if let Some(etiqueta) = etiqueta {
            contenedor
                .etiquetas
                .insert("io.containers.autoupdate".to_owned(), etiqueta.to_owned());
        }
        contenedor
    }

    fn escribir(entorno: &Entorno, nombre: &str, contenido: &str) {
        std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
    }

    fn leer(entorno: &Entorno, nombre: &str) -> String {
        std::fs::read_to_string(entorno.quadlet_dir().join(nombre)).expect("fixture")
    }

    /// Tarjeta web con web cualificada sin política y db
    /// con nombre corto y política local; propia con
    /// registry puesta a mano.
    async fn casa() -> (Entorno, Arc<FakeSystemd>) {
        let systemd = Arc::new(FakeSystemd::con([
            unidad("web.service", "web.container"),
            unidad("db.service", "db.container"),
            unidad("podpot.service", "podpot.container"),
        ]));
        let inventario = Inventario {
            contenedores: vec![
                contenedor("systemd-web", None),
                contenedor("systemd-db", Some("image")),
                contenedor("systemd-podpot", Some("registry")),
            ],
            ..Inventario::default()
        };
        let entorno = entorno_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(inventario)),
            Arc::new(FakeBorrado::new()),
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=docker.io/library/nginx:latest\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres:16\nAutoUpdate=local\nLabel=podpot.stack=web\n",
        );
        escribir(
            &entorno,
            "podpot.container",
            "[Container]\nImage=ghcr.io/atareao/podpot:latest\nAutoUpdate=registry\n",
        );
        (entorno, systemd)
    }

    async fn pedir(entorno: &Entorno, ruta: &str, cuerpo: Value) -> (StatusCode, Value) {
        peticion_json(&entorno.app(), Method::POST, ruta, cuerpo).await
    }

    fn confirmados(plan: &Value) -> Value {
        json!({
            "policy": plan["policy"],
            "files": plan["files"].as_array().expect("files").iter().map(|archivo| json!({
                "file_name": archivo["file_name"],
                "fingerprint": archivo["fingerprint"],
            })).collect::<Vec<Value>>(),
        })
    }

    /// El modelo enseña declarada, efectiva con alias,
    /// pendiente y tarjeta mezclada sin resumir de más.
    #[tokio::test]
    async fn modelo_politica_declarada_efectiva_y_mezclada() {
        let (entorno, _systemd) = casa().await;
        let (status, cuerpo) =
            peticion_json(&entorno.app(), Method::GET, "/api/v1/model", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let servicios = cuerpo["data"]["services"].as_array().expect("servicios");
        let db = servicios
            .iter()
            .find(|servicio| servicio["id"] == "db.container")
            .expect("db");
        assert_eq!(db["auto_update_policy"]["declared"], "local");
        assert_eq!(db["auto_update_policy"]["effective"], "registry");
        assert_eq!(db["auto_update_policy"]["pending"], true);
        let tarjeta = cuerpo["data"]["cards"]
            .as_array()
            .expect("tarjetas")
            .iter()
            .find(|tarjeta| tarjeta["name"] == "web")
            .expect("web")
            .clone();
        assert_eq!(tarjeta["auto_update_policy"]["status"], "mixed");
        assert_eq!(
            tarjeta["auto_update_policy"]["active_services"],
            json!(["db.container"])
        );
        assert_eq!(
            tarjeta["auto_update_policy"]["pending_services"],
            json!(["db.container"])
        );
    }

    /// Activar registry en un servicio cualificado:
    /// plan exacto, escritura validada, una recarga y
    /// ningún reinicio.
    #[tokio::test]
    async fn interruptor_de_servicio_sin_reiniciar() {
        let (entorno, systemd) = casa().await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/web.container/auto-update/plan",
            json!({"policy": "registry"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], true, "{plan}");
        assert_eq!(plan["files"][0]["current_policy"], "none");
        assert_eq!(plan["files"][0]["changes"], true);
        assert_eq!(plan["requires_reauth"], false);

        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/web.container/auto-update",
            confirmados(plan),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["files"][0]["status"], "changed");
        assert_eq!(cuerpo["data"]["reloaded"], true);
        assert!(
            leer(&entorno, "web.container")
                .contains("Image=docker.io/library/nginx:latest\nAutoUpdate=registry\n")
        );
        assert!(
            systemd
                .acciones_ejecutadas()
                .iter()
                .all(|(_, accion)| *accion != UnitAction::Restart),
            "ningún reinicio: {:?}",
            systemd.acciones_ejecutadas()
        );
    }

    /// Registry con nombre corto bloquea en el plan con
    /// motivo y salida, y ejecutar no escribe.
    #[tokio::test]
    async fn registry_con_nombre_corto_bloquea() {
        let (entorno, _systemd) = casa().await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/db.container/auto-update/plan",
            json!({"policy": "registry"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = &cuerpo["data"];
        assert_eq!(plan["executable"], false, "{plan}");
        assert_eq!(plan["blockers"][0]["code"], "auto_update_unqualified_image");

        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/db.container/auto-update",
            confirmados(plan),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "auto_update_blocked");
        assert!(leer(&entorno, "db.container").contains("AutoUpdate=local\n"));
    }

    /// Un archivo cambiado entre plan y ejecución
    /// bloquea el interruptor entero sin escribir.
    #[tokio::test]
    async fn plan_cambiado_no_escribe() {
        let (entorno, _systemd) = casa().await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/cards/label%3Aweb/auto-update/plan",
            json!({"policy": "local"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=docker.io/library/nginx:1.27\nLabel=podpot.stack=web\n",
        );
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/cards/label%3Aweb/auto-update",
            confirmados(&plan),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert!(!leer(&entorno, "web.container").contains("AutoUpdate="));
        assert!(leer(&entorno, "db.container").contains("AutoUpdate=local\n"));
    }

    /// Aplicar el defecto lista lo que cambiaría,
    /// excluye la propia y lo bloqueado por referencia,
    /// y aplica el resto con parcial dicho.
    #[tokio::test]
    async fn aplicar_defecto_con_exclusiones_y_parcial() {
        let (entorno, _systemd) = casa().await;
        let ajustes = Ajustes {
            default_auto_update: PoliticaDefecto::Registry,
            ..Ajustes::default()
        };
        entorno
            .state()
            .ajustes
            .guardar(ajustes, None)
            .expect("guardar defecto");

        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/settings/default-auto-update/apply/plan",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["policy"], "registry");
        assert_eq!(plan["requires_reauth"], true);
        let archivos: Vec<&str> = plan["files"]
            .as_array()
            .expect("files")
            .iter()
            .filter_map(|archivo| archivo["file_name"].as_str())
            .collect();
        assert_eq!(archivos, ["web.container"], "{plan}");
        let exclusiones = plan["exclusions"].to_string();
        assert!(exclusiones.contains("protected_unit"), "{plan}");
        assert!(
            exclusiones.contains("auto_update_unqualified_image"),
            "{plan}"
        );

        // db entra a mano en lo confirmado: ahora está
        // excluida y falla por elemento sin detener web.
        let mut cuerpo_ejecucion = confirmados(&plan);
        cuerpo_ejecucion["files"]
            .as_array_mut()
            .expect("files")
            .push(json!({
                "file_name": "db.container",
                "fingerprint": plan["files"][0]["fingerprint"],
            }));
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/settings/default-auto-update/apply",
            cuerpo_ejecucion,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["partial"], true, "{cuerpo}");
        assert!(leer(&entorno, "web.container").contains("AutoUpdate=registry\n"));
        assert!(leer(&entorno, "db.container").contains("AutoUpdate=local\n"));
        assert!(leer(&entorno, "podpot.container").contains("AutoUpdate=registry\n"));
    }

    /// La propia no se activa desde el panel; quitarle
    /// la puesta a mano se permite.
    #[tokio::test]
    async fn propia_no_se_activa_y_se_puede_quitar() {
        let (entorno, _systemd) = casa().await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/podpot.container/auto-update/plan",
            json!({"policy": "local"}),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "protected_unit");

        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/podpot.container/auto-update/plan",
            json!({"policy": "none"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let plan = cuerpo["data"].clone();
        assert_eq!(plan["requires_reauth"], true);
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/model/entities/podpot.container/auto-update",
            confirmados(&plan),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert!(!leer(&entorno, "podpot.container").contains("AutoUpdate="));
    }
}

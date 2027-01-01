//! Las rutas del temporizador nativo gobernado.
//!
//! Vista del temporizador y su servicio con las
//! políticas activas del modelo, activar y parar,
//! lanzar la inmediata como trabajo y cambiar o quitar
//! la hora propia con drop-in. Nombres fijos en el
//! código: ningún cuerpo acepta una unidad del cliente.
//! Las cuatro mutaciones piden reautenticación reciente
//! y se registran sin contenido ni secretos. La
//! comprobación en seco vive en la API de comprobación,
//! con el mismo motor y sin duplicarlo.

use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::editor::Huella;
use crate::error::AppError;
use crate::modelo;
use crate::state::AppState;
use crate::systemd::{
    CalendarioNativo, DegradadoNativo, EstadoTemporizador, SERVICIO_AUTOUPDATE,
    TEMPORIZADOR_AUTOUPDATE, UnidadNativa,
};
use crate::temporizador::{
    HorarioPropio, MONTAJE_DROP_INS, escribir_hora, hora_valida, leer_horario, quitar_hora,
};
use crate::trabajos::{ElementoTrabajo, NuevoTrabajo, Trabajo};

/// Plazo de la inmediata esperando el job nativo: puede
/// descargar y reiniciar media casa, como Update.
const ESPERA_INMEDIATA: Duration = Duration::from_secs(60 * 60);

/// Un servicio con política activa, para la página.
#[derive(Debug, Clone, Serialize)]
pub struct PoliticaActiva {
    /// Archivo `.container` del servicio.
    pub file_name: String,
    /// Nombre del servicio.
    pub service_id: String,
    /// Tarjeta del servicio.
    pub card_id: String,
    /// Nombre de la tarjeta.
    pub card_name: String,
    /// Política declarada: `registry` o `local`.
    pub declared: String,
    /// Política efectiva de la etiqueta, si hay contenedor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective: Option<String>,
    /// Si la declarada aún no es la efectiva.
    pub pending: bool,
}

/// La vista entera de la página de actualizaciones.
#[derive(Debug, Clone, Serialize)]
pub struct VistaTemporizador {
    /// El temporizador nativo.
    pub timer: UnidadNativa,
    /// El servicio que dispara.
    pub service: UnidadNativa,
    /// Calendarios declarados por systemd.
    pub calendars: Vec<CalendarioNativo>,
    /// Próximo disparo, en milisegundos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_elapse_at_ms: Option<i64>,
    /// Último disparo, en milisegundos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_trigger_at_ms: Option<i64>,
    /// Degradado del temporizador, si no se gobierna.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timer_degraded: Option<DegradadoNativo>,
    /// Degradado del servicio, si no se puede lanzar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_degraded: Option<DegradadoNativo>,
    /// Comando del servicio si D-Bus lo dio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_command: Option<Vec<Vec<String>>>,
    /// Si el servicio poda imágenes: leído, no deducido.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prunes_images: Option<bool>,
    /// El horario propio y sus bloqueos.
    pub schedule: HorarioPropio,
    /// Servicios con política activa declarada.
    pub active_policies: Vec<PoliticaActiva>,
    /// Aviso si hay política activa sin temporizador.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
    /// La comprobación en seco y su alcance.
    pub dry_run: String,
}

async fn componer_vista(
    state: &AppState,
    estado: EstadoTemporizador,
) -> Result<VistaTemporizador, AppError> {
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let active_policies: Vec<PoliticaActiva> = foto
        .services
        .iter()
        .filter(|servicio| {
            matches!(
                servicio.auto_update_policy.declared.as_str(),
                "registry" | "local"
            )
        })
        .map(|servicio| PoliticaActiva {
            file_name: servicio.id.clone(),
            service_id: servicio.name.clone(),
            card_id: servicio.card_id.clone(),
            card_name: servicio.card_name.clone(),
            declared: servicio.auto_update_policy.declared.clone(),
            effective: servicio.auto_update_policy.effective.clone(),
            pending: servicio.auto_update_policy.pending,
        })
        .collect();
    let warning = if active_policies.is_empty() {
        None
    } else {
        estado.aviso_para_politica()
    };
    let schedule = leer_horario(
        state.config.timer_drop_in_dir.as_deref(),
        &estado.timer.drop_in_paths,
    );
    Ok(VistaTemporizador {
        timer_degraded: estado.timer.degradado_temporizador(),
        service_degraded: estado.service.degradado_servicio(),
        prunes_images: estado.poda_imagenes(),
        timer: estado.timer,
        service: estado.service,
        calendars: estado.calendars,
        next_elapse_at_ms: estado.next_elapse_at_ms,
        last_trigger_at_ms: estado.last_trigger_at_ms,
        service_command: estado.service_command,
        schedule,
        active_policies,
        warning,
        dry_run: "la comprobación en seco mira solo los servicios con \
                  política efectiva registry o local, sin descargar nada; \
                  lo declarado pendiente de aplicar no entra, porque el \
                  temporizador aplica la etiqueta del contenedor"
            .to_owned(),
    })
}

async fn vista(state: &AppState) -> Result<VistaTemporizador, AppError> {
    let estado = state.systemd.temporizador().await?;
    componer_vista(state, estado).await
}

/// `GET /api/v1/auto-update/timer`
pub async fn obtener_temporizador(
    State(state): State<AppState>,
) -> Result<ApiResponse<VistaTemporizador>, AppError> {
    Ok(ApiResponse::new(vista(&state).await?))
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
            "el cuerpo no admite campos: el temporizador es el nativo de Podman \
             y ningún nombre de unidad entra del cliente"
                .to_owned(),
        )
    })?;
    Ok(())
}

fn identidad_reciente(
    identidad: Option<Extension<SessionIdentity>>,
) -> Result<Option<SessionIdentity>, AppError> {
    let identidad = identidad.map(|Extension(identidad)| identidad);
    exigir_autenticacion_reciente(identidad.as_ref())?;
    Ok(identidad)
}

/// `POST /api/v1/auto-update/timer/enable`
pub async fn activar_temporizador(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaTemporizador>, AppError> {
    let identidad = identidad_reciente(identidad)?;
    cuerpo_vacio(&cuerpo)?;
    let estado = state.systemd.temporizador().await?;
    if let Some(degradado) = estado.timer.degradado_temporizador() {
        registrar_accion(
            identidad.as_ref(),
            "timer-enable",
            TEMPORIZADOR_AUTOUPDATE,
            "blocked",
        );
        return Err(AppError::TimerBlocked(format!(
            "{} Remedio: {}",
            degradado.message, degradado.remedy
        )));
    }
    match state.systemd.activar_temporizador().await {
        Ok(estado) => {
            registrar_accion(
                identidad.as_ref(),
                "timer-enable",
                TEMPORIZADOR_AUTOUPDATE,
                "ok",
            );
            avisar_modelo(&state);
            Ok(ApiResponse::new(componer_vista(&state, estado).await?))
        }
        Err(error) => {
            registrar_accion(
                identidad.as_ref(),
                "timer-enable",
                TEMPORIZADOR_AUTOUPDATE,
                "failed",
            );
            Err(error.into())
        }
    }
}

/// `POST /api/v1/auto-update/timer/disable`
pub async fn parar_temporizador(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaTemporizador>, AppError> {
    let identidad = identidad_reciente(identidad)?;
    cuerpo_vacio(&cuerpo)?;
    let estado = state.systemd.temporizador().await?;
    if let Some(degradado) = estado.timer.degradado_temporizador() {
        registrar_accion(
            identidad.as_ref(),
            "timer-disable",
            TEMPORIZADOR_AUTOUPDATE,
            "blocked",
        );
        return Err(AppError::TimerBlocked(format!(
            "{} Remedio: {}",
            degradado.message, degradado.remedy
        )));
    }
    match state.systemd.parar_temporizador().await {
        Ok(estado) => {
            registrar_accion(
                identidad.as_ref(),
                "timer-disable",
                TEMPORIZADOR_AUTOUPDATE,
                "ok",
            );
            avisar_modelo(&state);
            Ok(ApiResponse::new(componer_vista(&state, estado).await?))
        }
        Err(error) => {
            registrar_accion(
                identidad.as_ref(),
                "timer-disable",
                TEMPORIZADOR_AUTOUPDATE,
                "failed",
            );
            Err(error.into())
        }
    }
}

/// `POST /api/v1/auto-update/timer/run`
pub async fn lanzar_inmediata(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<(StatusCode, ApiResponse<Trabajo>), AppError> {
    let identidad = identidad_reciente(identidad)?;
    cuerpo_vacio(&cuerpo)?;
    let estado = state.systemd.temporizador().await?;
    if let Some(degradado) = estado.service.degradado_servicio() {
        registrar_accion(
            identidad.as_ref(),
            "timer-run",
            SERVICIO_AUTOUPDATE,
            "blocked",
        );
        return Err(AppError::TimerBlocked(format!(
            "{} Remedio: {}",
            degradado.message, degradado.remedy
        )));
    }
    // Las tarjetas con política activa quedan excluidas
    // mientras corre: la inmediata puede reiniciarlas y
    // accionarlas a la vez sería pelearse con Podman.
    let foto = modelo::construir(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    let mut tarjetas: Vec<String> = Vec::new();
    for servicio in &foto.services {
        if matches!(
            servicio.auto_update_policy.declared.as_str(),
            "registry" | "local"
        ) && !tarjetas.contains(&servicio.card_id)
        {
            tarjetas.push(servicio.card_id.clone());
        }
    }
    let actor = identidad
        .as_ref()
        .map(|identidad| identidad.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let mut claves = vec!["auto-update-timer".to_owned()];
    claves.extend(tarjetas.iter().map(|id| format!("card:{id}")));
    let nuevo = NuevoTrabajo {
        kind: "auto-update-run".to_owned(),
        actor,
        target_type: "timer".to_owned(),
        target_id: SERVICIO_AUTOUPDATE.to_owned(),
        card_ids: tarjetas,
        claves,
        elementos: vec![ElementoTrabajo::pendiente(
            SERVICIO_AUTOUPDATE,
            SERVICIO_AUTOUPDATE,
        )],
    };
    let identidad_del_trabajo = identidad.clone();
    let estado_app = state.clone();
    let trabajo = state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            let pendiente = ElementoTrabajo::pendiente(SERVICIO_AUTOUPDATE, SERVICIO_AUTOUPDATE);
            control.elemento_en_curso(&pendiente);
            control.linea(
                Some(SERVICIO_AUTOUPDATE),
                "pidiendo a Podman su actualización automática, con su vuelta \
                 atrás nativa; el detalle por contenedor sale del modelo, el \
                 journal y la siguiente foto, no de una salida que D-Bus no da",
            );
            let mut resultado = pendiente.clone();
            match estado_app
                .systemd
                .lanzar_autoactualizacion(ESPERA_INMEDIATA)
                .await
            {
                Ok(_) => {
                    resultado.status = "ok".to_owned();
                    resultado.message = Some(
                        "el servicio nativo terminó; el detalle por contenedor \
                         se lee en el modelo y el journal"
                            .to_owned(),
                    );
                    control.linea(
                        Some(SERVICIO_AUTOUPDATE),
                        "actualización inmediata terminada: revisa el modelo y \
                         el journal para el detalle por contenedor",
                    );
                    registrar_accion(
                        identidad_del_trabajo.as_ref(),
                        "timer-run",
                        SERVICIO_AUTOUPDATE,
                        "ok",
                    );
                }
                Err(error) => {
                    resultado.status = "error".to_owned();
                    resultado.code = Some("auto_update_run_failed".to_owned());
                    resultado.message = Some(format!(
                        "el servicio nativo no terminó bien ({error}); su \
                         detalle se lee en el journal de la unidad"
                    ));
                    control.linea(
                        Some(SERVICIO_AUTOUPDATE),
                        "la actualización inmediata falló: el detalle se lee \
                         en el journal de la unidad",
                    );
                    registrar_accion(
                        identidad_del_trabajo.as_ref(),
                        "timer-run",
                        SERVICIO_AUTOUPDATE,
                        "failed",
                    );
                }
            }
            control.elemento_terminado(resultado);
            avisar_modelo(&estado_app);
        })
    });
    Ok((StatusCode::ACCEPTED, ApiResponse::new(trabajo)))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CuerpoHora {
    time: String,
    #[serde(default)]
    fingerprint: Option<Huella>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CuerpoQuitarHora {
    #[serde(default)]
    fingerprint: Option<Huella>,
}

/// Comprueba bloqueos de horario antes de tocar nada.
fn exigir_horario_libre(
    state: &AppState,
    estado: &EstadoTemporizador,
) -> Result<std::path::PathBuf, AppError> {
    let Some(directorio) = state.config.timer_drop_in_dir.clone() else {
        return Err(AppError::TimerReadOnly {
            reason: "el directorio de drop-ins del temporizador no se pudo \
                     resolver: la hora se enseña en solo lectura"
                .to_owned(),
            missing_mount: MONTAJE_DROP_INS.to_owned(),
        });
    };
    let horario = leer_horario(Some(&directorio), &estado.timer.drop_in_paths);
    if horario.read_only {
        return Err(AppError::TimerReadOnly {
            reason: "el directorio de drop-ins del temporizador no es \
                     escribible desde podpot: la hora se enseña en solo lectura"
                .to_owned(),
            missing_mount: MONTAJE_DROP_INS.to_owned(),
        });
    }
    let bloqueos: Vec<String> = horario
        .blockers
        .iter()
        .filter(|bloqueo| bloqueo.code != "timer_drop_in_read_only")
        .map(|bloqueo| format!("{} Remedio: {}", bloqueo.message, bloqueo.remedy))
        .collect();
    if !bloqueos.is_empty() {
        return Err(AppError::TimerBlocked(bloqueos.join("; ")));
    }
    Ok(directorio)
}

/// Verifica tras recargar que systemd declara el
/// calendario esperado y, si el temporizador está
/// activo, un próximo disparo. Sin verificación no se
/// dice hecho.
fn verificar_calendario(estado: &EstadoTemporizador, hora: Option<&str>) -> Result<(), AppError> {
    match hora {
        Some(hora) => {
            let esperado = format!("*-*-* {hora}:00");
            let declarado = estado
                .calendars
                .iter()
                .any(|calendario| calendario.spec == esperado);
            if !declarado {
                return Err(AppError::TimerBlocked(format!(
                    "el drop-in se escribió y se recargó, pero systemd no \
                     declara el calendario {esperado}: no se dice hecho; \
                     míralo en Actualizaciones y en el journal"
                )));
            }
            if estado.timer.activa() && estado.next_elapse_at_ms.is_none() {
                return Err(AppError::TimerBlocked(
                    "el calendario nuevo está declarado pero el temporizador \
                     activo no enseña próximo disparo: no se dice hecho"
                        .to_owned(),
                ));
            }
            Ok(())
        }
        None => Ok(()),
    }
}

/// `POST /api/v1/auto-update/timer/schedule`
pub async fn cambiar_hora(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaTemporizador>, AppError> {
    let identidad = identidad_reciente(identidad)?;
    let peticion: CuerpoHora = serde_json::from_slice(&cuerpo).map_err(|_| {
        AppError::BadRequest("el cuerpo lleva la hora y la huella enseñada, nada más".to_owned())
    })?;
    if !hora_valida(&peticion.time) {
        return Err(AppError::TimerInvalid(
            "la hora tiene que ser diaria en formato HH:MM, de 00:00 a 23:59".to_owned(),
        ));
    }
    let estado = state.systemd.temporizador().await?;
    if let Some(degradado) = estado.timer.degradado_temporizador() {
        registrar_accion(
            identidad.as_ref(),
            "timer-schedule",
            TEMPORIZADOR_AUTOUPDATE,
            "blocked",
        );
        return Err(AppError::TimerBlocked(format!(
            "{} Remedio: {}",
            degradado.message, degradado.remedy
        )));
    }
    let directorio = exigir_horario_libre(&state, &estado)?;
    let estaba_activo = estado.timer.activa();
    if let Err(motivo) = escribir_hora(&directorio, &peticion.time, peticion.fingerprint.as_ref()) {
        registrar_accion(
            identidad.as_ref(),
            "timer-schedule",
            TEMPORIZADOR_AUTOUPDATE,
            "blocked",
        );
        return Err(AppError::TimerBlocked(motivo));
    }
    state.systemd.reload().await?;
    let estado = if estaba_activo {
        state.systemd.reiniciar_temporizador().await?
    } else {
        state.systemd.temporizador().await?
    };
    if let Err(error) = verificar_calendario(&estado, Some(&peticion.time)) {
        registrar_accion(
            identidad.as_ref(),
            "timer-schedule",
            TEMPORIZADOR_AUTOUPDATE,
            "failed",
        );
        return Err(error);
    }
    registrar_accion(
        identidad.as_ref(),
        "timer-schedule",
        &format!("{TEMPORIZADOR_AUTOUPDATE} {}", peticion.time),
        "ok",
    );
    avisar_modelo(&state);
    Ok(ApiResponse::new(componer_vista(&state, estado).await?))
}

/// `POST /api/v1/auto-update/timer/schedule/remove`
pub async fn quitar_hora_propia(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    cuerpo: Bytes,
) -> Result<ApiResponse<VistaTemporizador>, AppError> {
    let identidad = identidad_reciente(identidad)?;
    let peticion: CuerpoQuitarHora = if cuerpo.is_empty() {
        CuerpoQuitarHora { fingerprint: None }
    } else {
        serde_json::from_slice(&cuerpo).map_err(|_| {
            AppError::BadRequest("el cuerpo lleva solo la huella enseñada".to_owned())
        })?
    };
    let estado = state.systemd.temporizador().await?;
    let horario = leer_horario(
        state.config.timer_drop_in_dir.as_deref(),
        &estado.timer.drop_in_paths,
    );
    let hora_previa = horario.own_time.clone();
    if hora_previa.is_none() {
        return Err(AppError::TimerBlocked(
            "no hay hora propia de podpot que quitar".to_owned(),
        ));
    }
    let directorio = exigir_horario_libre(&state, &estado)?;
    let estaba_activo = estado.timer.activa();
    if let Err(motivo) = quitar_hora(&directorio, peticion.fingerprint.as_ref()) {
        registrar_accion(
            identidad.as_ref(),
            "timer-schedule-remove",
            TEMPORIZADOR_AUTOUPDATE,
            "blocked",
        );
        return Err(AppError::TimerBlocked(motivo));
    }
    state.systemd.reload().await?;
    let estado = if estaba_activo {
        state.systemd.reiniciar_temporizador().await?
    } else {
        state.systemd.temporizador().await?
    };
    // Verificación: el calendario propio ya no puede ser
    // el único declarado tras quitar el drop-in.
    if let Some(hora) = &hora_previa {
        let propio = format!("*-*-* {hora}:00");
        if estado.calendars.len() == 1 && estado.calendars[0].spec == propio {
            registrar_accion(
                identidad.as_ref(),
                "timer-schedule-remove",
                TEMPORIZADOR_AUTOUPDATE,
                "failed",
            );
            return Err(AppError::TimerBlocked(
                "el drop-in propio se borró y se recargó, pero systemd sigue \
                 declarando solo la hora propia: no se dice hecho"
                    .to_owned(),
            ));
        }
    }
    registrar_accion(
        identidad.as_ref(),
        "timer-schedule-remove",
        TEMPORIZADOR_AUTOUPDATE,
        "ok",
    );
    avisar_modelo(&state);
    Ok(ApiResponse::new(componer_vista(&state, estado).await?))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};

    use crate::podman::Inventario;
    use crate::podman::fake::{FakeBorrado, FakeInventario};
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{
        ActiveState, CalendarioNativo, EstadoTemporizador, SERVICIO_AUTOUPDATE,
        TEMPORIZADOR_AUTOUPDATE, UnidadNativa, UnitFileState,
    };
    use crate::test_support::{
        Entorno, cookie_de_sesion_con_auth_time_hace, entorno_con_modelo, entorno_oidc_con_borrado,
        peticion_json, peticion_json_con_cookie,
    };

    fn unidad(nombre: &str, archivo: UnitFileState, activo: bool) -> UnidadNativa {
        UnidadNativa {
            name: nombre.to_owned(),
            exists: true,
            load_state: Some("loaded".to_owned()),
            active_state: Some(if activo {
                ActiveState::Active
            } else {
                ActiveState::Inactive
            }),
            sub_state: Some(if activo { "waiting" } else { "dead" }.to_owned()),
            unit_file_state: Some(archivo),
            fragment_path: Some(format!("/usr/lib/systemd/user/{nombre}")),
            drop_in_paths: Vec::new(),
        }
    }

    fn estado(
        temporizador: UnidadNativa,
        servicio: UnidadNativa,
        calendario: &str,
        comando: Option<Vec<Vec<String>>>,
    ) -> EstadoTemporizador {
        EstadoTemporizador {
            timer: temporizador,
            service: servicio,
            calendars: vec![CalendarioNativo {
                base: "OnCalendar".to_owned(),
                spec: calendario.to_owned(),
                next_elapse_at_ms: Some(1_800_000_000_000),
            }],
            next_elapse_at_ms: Some(1_800_000_000_000),
            last_trigger_at_ms: Some(1_799_000_000_000),
            service_command: comando,
        }
    }

    fn parado() -> EstadoTemporizador {
        estado(
            unidad(TEMPORIZADOR_AUTOUPDATE, UnitFileState::Disabled, false),
            unidad(SERVICIO_AUTOUPDATE, UnitFileState::Static, false),
            "*-*-* 00:00:00",
            Some(vec![vec![
                "/usr/bin/podman".to_owned(),
                "auto-update".to_owned(),
            ]]),
        )
    }

    async fn casa(estado: EstadoTemporizador) -> (Entorno, Arc<FakeSystemd>) {
        let systemd = Arc::new(FakeSystemd::new());
        systemd.fijar_temporizador(estado);
        let entorno = entorno_con_modelo(
            systemd.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        // El montaje del ejemplo crea el directorio en el
        // anfitrión: en la prueba lo crea la casa temporal.
        if let Some(directorio) = &entorno.state().config.timer_drop_in_dir {
            std::fs::create_dir_all(directorio).expect("directorio de drop-ins");
        }
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=docker.io/library/nginx:latest\nAutoUpdate=registry\nLabel=podpot.stack=web\n",
        )
        .expect("fixture");
        (entorno, systemd)
    }

    async fn pedir(entorno: &Entorno, ruta: &str, cuerpo: Value) -> (StatusCode, Value) {
        peticion_json(&entorno.app(), Method::POST, ruta, cuerpo).await
    }

    /// Parado con política activa: aviso real, poda leída
    /// como no y en seco con su alcance dicho.
    #[tokio::test]
    async fn la_vista_enseña_parado_politicas_y_poda() {
        let (entorno, _systemd) = casa(parado()).await;
        let (status, cuerpo) = peticion_json(
            &entorno.app(),
            Method::GET,
            "/api/v1/auto-update/timer",
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let datos = &cuerpo["data"];
        assert_eq!(datos["timer"]["unit_file_state"], "disabled");
        assert_eq!(datos["calendars"][0]["spec"], "*-*-* 00:00:00");
        assert_eq!(datos["prunes_images"], false);
        assert_eq!(datos["active_policies"][0]["file_name"], "web.container");
        assert!(
            datos["warning"]
                .as_str()
                .expect("aviso")
                .contains("está parado"),
            "{datos}"
        );
        assert!(
            datos["dry_run"]
                .as_str()
                .expect("en seco")
                .contains("política efectiva"),
            "{datos}"
        );
    }

    /// Activo: sin aviso de mentira en vista ni modelo.
    #[tokio::test]
    async fn con_temporizador_activo_no_se_avisa() {
        let activo = estado(
            unidad(TEMPORIZADOR_AUTOUPDATE, UnitFileState::Enabled, true),
            unidad(SERVICIO_AUTOUPDATE, UnitFileState::Static, false),
            "*-*-* 00:00:00",
            None,
        );
        let (entorno, _systemd) = casa(activo).await;
        let (status, cuerpo) =
            peticion_json(&entorno.app(), Method::GET, "/api/v1/model", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        let avisos = cuerpo["data"]["services"][0]["auto_update_policy"]["warnings"]
            .as_array()
            .expect("avisos");
        assert!(
            avisos
                .iter()
                .all(|aviso| !aviso.as_str().unwrap_or_default().contains("temporizador")),
            "{avisos:?}"
        );
    }

    /// Activar y parar por el puerto, con operaciones
    /// anotadas y estado rehecho.
    #[tokio::test]
    async fn activar_y_parar_gobiernan_el_temporizador() {
        let (entorno, systemd) = casa(parado()).await;
        let (status, cuerpo) = pedir(&entorno, "/api/v1/auto-update/timer/enable", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["timer"]["unit_file_state"], "enabled");
        assert_eq!(cuerpo["data"]["timer"]["active_state"], "active");
        let (status, cuerpo) =
            pedir(&entorno, "/api/v1/auto-update/timer/disable", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["timer"]["unit_file_state"], "disabled");
        assert_eq!(
            systemd.operaciones_temporizador(),
            vec!["activar".to_owned(), "parar".to_owned()]
        );
    }

    /// Ausente, enmascarado y estático degradan con
    /// remedio y no se toca nada.
    #[tokio::test]
    async fn los_degradados_bloquean_con_remedio() {
        for (nombre, estado) in [
            (
                "ausente",
                EstadoTemporizador {
                    timer: UnidadNativa::ausente(TEMPORIZADOR_AUTOUPDATE),
                    service: UnidadNativa::ausente(SERVICIO_AUTOUPDATE),
                    calendars: Vec::new(),
                    next_elapse_at_ms: None,
                    last_trigger_at_ms: None,
                    service_command: None,
                },
            ),
            (
                "enmascarado",
                estado(
                    unidad(TEMPORIZADOR_AUTOUPDATE, UnitFileState::Masked, false),
                    unidad(SERVICIO_AUTOUPDATE, UnitFileState::Static, false),
                    "*-*-* 00:00:00",
                    None,
                ),
            ),
            (
                "estatico",
                estado(
                    unidad(TEMPORIZADOR_AUTOUPDATE, UnitFileState::Static, false),
                    unidad(SERVICIO_AUTOUPDATE, UnitFileState::Static, false),
                    "*-*-* 00:00:00",
                    None,
                ),
            ),
        ] {
            let (entorno, systemd) = casa(estado).await;
            let (status, cuerpo) =
                pedir(&entorno, "/api/v1/auto-update/timer/enable", json!({})).await;
            assert_eq!(status, StatusCode::CONFLICT, "{nombre}: {cuerpo}");
            assert_eq!(cuerpo["error"]["code"], "timer_blocked", "{nombre}");
            assert!(
                cuerpo["error"]["message"]
                    .as_str()
                    .expect("mensaje")
                    .contains("Remedio:"),
                "{nombre}: {cuerpo}"
            );
            assert!(systemd.operaciones_temporizador().is_empty(), "{nombre}");
        }
    }

    /// Ningún nombre de unidad del cliente entra.
    #[tokio::test]
    async fn el_cliente_no_nombra_unidades() {
        let (entorno, systemd) = casa(parado()).await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/auto-update/timer/enable",
            json!({"unit": "otra.service"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{cuerpo}");
        assert!(systemd.operaciones_temporizador().is_empty());
    }

    /// La inmediata nace como trabajo y espera el job.
    #[tokio::test]
    async fn la_inmediata_es_trabajo() {
        let (entorno, systemd) = casa(parado()).await;
        let (status, cuerpo) = pedir(&entorno, "/api/v1/auto-update/timer/run", json!({})).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        assert_eq!(cuerpo["data"]["kind"], "auto-update-run");
        let id = cuerpo["data"]["id"].as_str().expect("id").to_owned();
        // Esperar por condición, sin reloj de pared.
        for _ in 0..200 {
            let (status, cuerpo) = peticion_json(
                &entorno.app(),
                Method::GET,
                &format!("/api/v1/jobs/{id}"),
                json!({}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{cuerpo}");
            if cuerpo["data"]["state"] == "completed" {
                assert_eq!(cuerpo["data"]["elements"][0]["status"], "ok");
                assert_eq!(
                    systemd.operaciones_temporizador(),
                    vec!["lanzar".to_owned()]
                );
                return;
            }
            tokio::task::yield_now().await;
        }
        panic!("el trabajo no terminó");
    }

    /// Cambiar la hora escribe el drop-in con reset y
    /// verifica el calendario declarado.
    #[tokio::test]
    async fn cambiar_la_hora_escribe_drop_in_con_reset() {
        // El doble declara ya el calendario destino, como
        // systemd tras recargar el drop-in escrito.
        let mut estado = parado();
        estado.calendars[0].spec = "*-*-* 04:30:00".to_owned();
        let (entorno, _systemd) = casa(estado).await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/auto-update/timer/schedule",
            json!({"time": "04:30"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["schedule"]["own_time"], "04:30");
        let directorio = entorno
            .state()
            .config
            .timer_drop_in_dir
            .clone()
            .expect("directorio");
        let contenido =
            std::fs::read_to_string(directorio.join("50-podpot.conf")).expect("drop-in");
        assert!(contenido.contains("[Timer]\nOnCalendar=\nOnCalendar=*-*-* 04:30:00\n"));
    }

    /// Sin verificación no se dice hecho.
    #[tokio::test]
    async fn sin_verificacion_no_se_dice_hecho() {
        let (entorno, _systemd) = casa(parado()).await;
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/auto-update/timer/schedule",
            json!({"time": "04:30"}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert!(
            cuerpo["error"]["message"]
                .as_str()
                .expect("mensaje")
                .contains("no se dice hecho"),
            "{cuerpo}"
        );
    }

    /// Drop-in ajeno bloquea sin escribir.
    #[tokio::test]
    async fn el_drop_in_ajeno_bloquea_la_hora() {
        let (entorno, _systemd) = casa(parado()).await;
        let directorio = entorno
            .state()
            .config
            .timer_drop_in_dir
            .clone()
            .expect("directorio");
        std::fs::create_dir_all(&directorio).expect("directorio");
        std::fs::write(directorio.join("10-mio.conf"), "[Timer]\n").expect("ajeno");
        let (status, cuerpo) = pedir(
            &entorno,
            "/api/v1/auto-update/timer/schedule",
            json!({"time": "04:30"}),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{cuerpo}");
        assert!(!directorio.join("50-podpot.conf").exists());
    }

    /// Reautenticación reciente para activar.
    #[tokio::test]
    async fn activar_pide_reautenticacion_reciente() {
        let systemd = Arc::new(FakeSystemd::new());
        systemd.fijar_temporizador(parado());
        let entorno = entorno_oidc_con_borrado(
            systemd.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
            Arc::new(FakeBorrado::new()),
            &[],
        )
        .await;
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/timer/enable",
            &vieja,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "reauth_required", "{cuerpo}");
        assert!(systemd.operaciones_temporizador().is_empty());
        let reciente = cookie_de_sesion_con_auth_time_hace(60);
        let (status, cuerpo) = peticion_json_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/auto-update/timer/enable",
            &reciente,
            json!({}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
    }
}

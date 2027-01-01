//! La API del modelo: `GET /api/v1/model` y su canal en vivo.
//!
//! La instantánea se reconstruye en cada petición uniendo archivos,
//! systemd y Podman. Una capa caída no es un error HTTP: viaja
//! declarada como degradada dentro de la instantánea, porque el panel
//! tiene que enseñar la casa con la capa que falta marcada, no una
//! pantalla de error entera.
//!
//! El canal empuja instantáneas completas reconstruidas: el primer
//! evento al conectar y uno nuevo tras
//! cada aviso —cambio de unidad oído por el fan-out o acción
//! conocida de podpot—. Al reconectar se reconstruye de nuevo; una
//! instantánea vieja nunca se enseña como actual.

use std::time::Duration;

use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive};
use axum::response::{IntoResponse, Response, Sse};
use futures_util::stream::{self, Stream};
use tokio::sync::{broadcast, watch};

use serde::Serialize;

use crate::api::response::ApiResponse;
use crate::api::{avisar_modelo, cancelar_observacion_manual, registrar_accion};
use crate::auth::middleware::{SessionIdentity, exigir_autenticacion_reciente};
use crate::error::AppError;
use crate::modelo::{self, Discrepancia, InstantaneaModelo, Recurso, Servicio};
use crate::state::AppState;
use crate::systemd::{SystemdError, UnitAction, UnitName};
use crate::trabajos::{ControlTrabajo, ElementoTrabajo, NuevoTrabajo, Trabajo};

/// El nombre del evento que viaja por el flujo del modelo.
const EVENTO: &str = "model";

/// Cuánto espera el cliente antes de reconectar si el flujo se corta.
const RETRY: Duration = Duration::from_secs(3);

/// Cada cuánto se manda un latido cuando no hay nada que contar.
const LATIDO: Duration = Duration::from_secs(15);

/// `GET /api/v1/model` — la instantánea completa, reconstruida ahora.
pub async fn instantanea(
    State(state): State<AppState>,
) -> Result<ApiResponse<InstantaneaModelo>, AppError> {
    Ok(ApiResponse::new(construir(&state).await))
}

/// `GET /api/v1/model/stream` — la instantánea, en vivo.
///
/// La suscripción va antes de construir la inicial: un cambio entre
/// la construcción y la suscripción no puede
/// perderse. La inicial nunca falla por una capa caída, así que el
/// flujo abre siempre tras el gate.
pub async fn stream(
    State(state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static>, AppError> {
    let avisos = state.avisos_modelo.subscribe();
    let inicial = construir(&state).await;

    Ok(flujo(inicial, avisos, state.apagado.clone(), state, LATIDO))
}

/// Reconstruye la instantánea desde el estado compartido.
pub(crate) async fn construir(state: &AppState) -> InstantaneaModelo {
    let (mut foto, inventario) = modelo::construir_con_inventario(
        &state.config,
        state.systemd.as_ref(),
        state.inventario.as_ref(),
    )
    .await;
    // Las marcas salen del estado anotado y caducan solas:
    // disponible si cambió la imagen, revertida si caducó
    // el bloqueo, vuelta atrás si la anterior ya no está.
    state.recordar_identidad(foto.self_identity.clone());
    crate::comprobacion::aplicar_marcas(
        &mut foto,
        &state.estado_actualizaciones,
        inventario.as_ref(),
        state.ajustes.actuales().rollback_retention_days,
        crate::comprobacion::ahora_ms(),
    );
    foto
}

/// Compone la respuesta SSE: inicial primero, reconstruida tras aviso.
fn flujo(
    inicial: InstantaneaModelo,
    avisos: broadcast::Receiver<()>,
    apagado: watch::Receiver<bool>,
    state: AppState,
    latido: Duration,
) -> Sse<impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static> {
    Sse::new(instantaneas(inicial, avisos, apagado, state))
        .keep_alive(KeepAlive::new().interval(latido).text("latido"))
}

/// El flujo de eventos del modelo.
fn instantaneas(
    inicial: InstantaneaModelo,
    avisos: broadcast::Receiver<()>,
    apagado: watch::Receiver<bool>,
    state: AppState,
) -> impl Stream<Item = Result<Event, std::io::Error>> + Send + 'static {
    stream::unfold(
        (Some(inicial), avisos, apagado, state),
        |(mut pendiente, mut avisos, mut apagado, state)| async move {
            if let Some(instantanea) = pendiente.take() {
                return Some((evento(instantanea), (pendiente, avisos, apagado, state)));
            }

            loop {
                let seguir = tokio::select! {
                    biased;

                    cierre = apagado.wait_for(|apagado| *apagado) => {
                        let _ = cierre;
                        false
                    }
                    aviso = avisos.recv() => match aviso {
                        Ok(()) => true,
                        // Avisos perdidos por atraso: la reconstrucción
                        // es entera, así que el siguiente pone al día.
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => false,
                    },
                };

                if !seguir {
                    return None;
                }

                let instantanea = construir(&state).await;
                return Some((evento(instantanea), (pendiente, avisos, apagado, state)));
            }
        },
    )
}

/// Traduce una instantánea a evento SSE con la envoltura `{data}`.
fn evento(instantanea: InstantaneaModelo) -> Result<Event, std::io::Error> {
    let cuerpo = serde_json::to_string(&ApiResponse::new(instantanea)).map_err(|error| {
        tracing::error!(%error, "no se pudo serializar la instantánea del modelo");
        std::io::Error::other(error)
    })?;

    Ok(Event::default().event(EVENTO).retry(RETRY).data(cuerpo))
}

/// El resultado de accionar un elemento: servicio o recurso.
#[derive(Debug, Serialize)]
pub struct ResultadoElemento {
    /// Identidad del elemento: su nombre de archivo.
    pub id: String,
    /// Unidad accionada o que se habría accionado.
    pub unit: String,
    /// `ok`, `error`, `blocked` o `skipped`.
    pub status: String,
    /// Estado en el que quedó, si se accionó.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_state: Option<String>,
    /// Código estable del motivo, si no se accionó o falló.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Motivo en lenguaje llano, si no se accionó o falló.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// El resultado bloqueado de una acción de tarjeta o de entidad.
///
/// Solo contesta el preflight que no pasa: lo bloqueado no crea
/// trabajo que finja ejecutarse y se dice por elemento, con los
/// demás saltados, como antes de que existieran los trabajos.
#[derive(Debug, Serialize)]
pub struct ResultadoAccionModelo {
    /// `start`, `stop` o `restart`.
    pub action: String,
    /// `card` o `entity`.
    pub target_type: String,
    /// Identidad de la tarjeta o del archivo accionado.
    pub target_id: String,
    /// `blocked`: es el único desenlace sin trabajo.
    pub outcome: String,
    /// Un resultado por elemento, en orden de ejecución.
    pub results: Vec<ResultadoElemento>,
}

/// La respuesta de accionar: trabajo aceptado o bloqueo dicho.
///
/// Con el preflight superado contesta `202` con el trabajo y la
/// ejecución sigue en segundo plano; bloqueado contesta `200`
/// con el resultado por elemento, porque no se aceptó trabajo
/// alguno. Las dos formas viajan en la envoltura de la casa y el
/// panel las distingue por su contenido.
pub enum RespuestaAccion {
    /// Trabajo creado: seguirlo por el canal o por su identidad.
    Trabajo(Trabajo),
    /// Preflight bloqueado: ningún elemento se accionó.
    Bloqueada(ResultadoAccionModelo),
}

impl IntoResponse for RespuestaAccion {
    fn into_response(self) -> Response {
        match self {
            Self::Trabajo(trabajo) => ApiResponse::new(trabajo).con_estado(StatusCode::ACCEPTED),
            Self::Bloqueada(resultado) => ApiResponse::new(resultado).into_response(),
        }
    }
}

/// La vista común de un servicio o recurso para accionar.
struct Vista<'a> {
    id: &'a str,
    unidad: &'a str,
    valido: bool,
    bloqueado: bool,
    cargada: Option<bool>,
    origen_casa: Option<bool>,
    protegido: bool,
    discrepancias: &'a [Discrepancia],
}

impl<'a> From<&'a Servicio> for Vista<'a> {
    fn from(servicio: &'a Servicio) -> Self {
        Self {
            id: &servicio.id,
            unidad: &servicio.systemd.expected_unit,
            valido: servicio.file.valid,
            bloqueado: servicio.blocked,
            cargada: servicio.systemd.loaded,
            origen_casa: servicio.systemd.origin_matches,
            protegido: servicio.protected,
            discrepancias: &servicio.discrepancies,
        }
    }
}

impl<'a> From<&'a Recurso> for Vista<'a> {
    fn from(recurso: &'a Recurso) -> Self {
        Self {
            id: &recurso.id,
            unidad: &recurso.systemd.expected_unit,
            valido: recurso.file.valid,
            bloqueado: recurso.blocked,
            cargada: recurso.systemd.loaded,
            origen_casa: recurso.systemd.origin_matches,
            protegido: false,
            discrepancias: &recurso.discrepancies,
        }
    }
}

/// Códigos de discrepancia que impiden actuar con seguridad.
const CODIGOS_QUE_BLOQUEAN: &[&str] = &[
    "name_conflict",
    "ambiguous_reference",
    "broken_reference",
    "unsupported_reference",
    "invalid_file",
];

/// El bloqueo de un elemento, si lo hay: código y motivo escrito.
///
/// El orden es el de las guardas de la casa: primero la unidad propia
/// —pararla no se puede ni reautenticando, reiniciarla pide step-up— y
/// después lo que el modelo sabe: archivo con error, discrepancia que
/// bloquea, unidad no cargada o de otra procedencia y capa caída.
fn bloqueo(
    vista: &Vista<'_>,
    accion: UnitAction,
    identidad: Option<&SessionIdentity>,
) -> Option<(String, String)> {
    if vista.protegido {
        match accion {
            UnitAction::Stop => {
                return Some((
                    "protected_unit".to_owned(),
                    "esta es la unidad de podpot y no se puede parar desde el panel".to_owned(),
                ));
            }
            UnitAction::Restart => {
                if exigir_autenticacion_reciente(identidad).is_err() {
                    return Some((
                        "reauth_required".to_owned(),
                        "reiniciar la unidad de podpot exige reautenticarse: la autenticación tiene más de 15 minutos".to_owned(),
                    ));
                }
            }
            UnitAction::Start => {}
        }
    }

    if !vista.valido || vista.bloqueado {
        let marca = vista
            .discrepancias
            .iter()
            .find(|d| CODIGOS_QUE_BLOQUEAN.contains(&d.code.as_str()));
        return Some(match marca {
            Some(marca) => (marca.code.clone(), marca.message.clone()),
            None => (
                "action_blocked".to_owned(),
                format!("{} está bloqueado por una discrepancia", vista.id),
            ),
        });
    }

    match (vista.cargada, vista.origen_casa) {
        (None, _) => Some((
            "layer_unavailable".to_owned(),
            "la capa systemd no respondió: no se acciona a ciegas".to_owned(),
        )),
        (Some(false), _) | (_, Some(false)) => Some((
            "unit_not_loaded".to_owned(),
            format!(
                "la unidad {} no está cargada desde {}: pendiente de daemon-reload",
                vista.unidad, vista.id
            ),
        )),
        _ => None,
    }
}

/// Código y mensaje publicables de un fallo de systemd, sin causa cruda.
pub(crate) fn fallo_publicable(error: &SystemdError, unidad: &str) -> (String, String) {
    match error {
        SystemdError::UnitNotFound { .. } => (
            "unit_not_found".to_owned(),
            format!("la unidad `{unidad}` no existe"),
        ),
        SystemdError::OperationFailed { .. } => (
            "systemd_operation_failed".to_owned(),
            format!("no se pudo completar la operación sobre la unidad `{unidad}`"),
        ),
        SystemdError::UnitRejected { .. } => (
            "systemd_unit_rejected".to_owned(),
            format!("el gestor de systemd rechazó la operación sobre la unidad `{unidad}`"),
        ),
        SystemdError::TimedOut { .. } => (
            "systemd_timeout".to_owned(),
            format!("la operación sobre la unidad `{unidad}` no terminó a tiempo"),
        ),
        _ => (
            "systemd_unavailable".to_owned(),
            "el gestor de systemd del usuario no está disponible".to_owned(),
        ),
    }
}

/// Un elemento ya juzgado por el preflight, propio para que el
/// trabajo lo ejecute cuando le toque sin la foto que lo aprobó.
struct ElementoAccion {
    id: String,
    unidad: String,
    bloqueo: Option<(String, String)>,
}

/// Dónde escribe el trabajo su salida: tarjeta y unidades de su
/// hub, con la misma membresía que el flujo de logs.
struct DestinoSalida {
    tarjeta: String,
    unidades: Vec<crate::registros::UnidadDeTarjeta>,
}

/// El verbo en curso de cada acción, para las líneas de salida.
fn verbo_en_curso(accion: UnitAction) -> &'static str {
    match accion {
        UnitAction::Start => "arrancando",
        UnitAction::Stop => "parando",
        UnitAction::Restart => "reiniciando",
    }
}

/// El verbo hecho de cada acción, para las líneas de salida.
fn verbo_hecho(accion: UnitAction) -> &'static str {
    match accion {
        UnitAction::Start => "arrancado",
        UnitAction::Stop => "parado",
        UnitAction::Restart => "reiniciado",
    }
}

/// Publica una línea de acción en el trabajo y en el hub de cada
/// tarjeta afectada, con el elemento como servicio cuando lo es.
fn publicar_linea(
    state: &AppState,
    control: &ControlTrabajo,
    destinos: &[DestinoSalida],
    elemento: Option<&str>,
    texto: &str,
) {
    control.linea(elemento, texto);
    for destino in destinos {
        state
            .registros
            .publicar_accion(&destino.tarjeta, &destino.unidades, elemento, texto);
    }
}

/// Juzga el preflight entero y, si pasa, crea el trabajo.
///
/// Lo bloqueado no crea trabajo: contesta el resultado bloqueado
/// por elemento y se registra elemento a elemento, como antes.
/// Sin bloqueos nace el trabajo serializado por sus claves y la
/// secuencia corre en segundo plano contando progreso en el
/// trabajo, salida en el flujo de cada tarjeta afectada y
/// registro por elemento en el journal.
#[allow(clippy::too_many_arguments)]
fn accionar(
    state: &AppState,
    identidad: Option<SessionIdentity>,
    accion: UnitAction,
    target_type: &str,
    target_id: &str,
    vistas: Vec<Vista<'_>>,
    claves: Vec<String>,
    card_ids: Vec<String>,
    destinos: Vec<DestinoSalida>,
) -> RespuestaAccion {
    let elementos: Vec<ElementoAccion> = vistas
        .iter()
        .map(|vista| ElementoAccion {
            id: vista.id.to_owned(),
            unidad: vista.unidad.to_owned(),
            bloqueo: bloqueo(vista, accion, identidad.as_ref()),
        })
        .collect();

    if elementos.is_empty() || elementos.iter().any(|e| e.bloqueo.is_some()) {
        let resultados = elementos
            .iter()
            .map(|elemento| match &elemento.bloqueo {
                Some((code, message)) => ResultadoElemento {
                    id: elemento.id.clone(),
                    unit: elemento.unidad.clone(),
                    status: "blocked".to_owned(),
                    active_state: None,
                    code: Some(code.clone()),
                    message: Some(message.clone()),
                },
                None => ResultadoElemento {
                    id: elemento.id.clone(),
                    unit: elemento.unidad.clone(),
                    status: "skipped".to_owned(),
                    active_state: None,
                    code: Some("blocked_by_other".to_owned()),
                    message: Some(
                        "no se ejecutó: otro elemento de la tarjeta está bloqueado".to_owned(),
                    ),
                },
            })
            .collect::<Vec<_>>();
        for resultado in &resultados {
            registrar_accion(
                identidad.as_ref(),
                accion.as_str(),
                &format!("{target_id}/{}", resultado.id),
                &resultado.status,
            );
        }
        return RespuestaAccion::Bloqueada(ResultadoAccionModelo {
            action: accion.as_str().to_owned(),
            target_type: target_type.to_owned(),
            target_id: target_id.to_owned(),
            outcome: "blocked".to_owned(),
            results: resultados,
        });
    }

    // Parar o reiniciar a mano durante la ventana cancela
    // la observación antes de accionar, dicho en registro.
    if matches!(accion, UnitAction::Stop | UnitAction::Restart) {
        let ids: Vec<String> = elementos
            .iter()
            .map(|elemento| elemento.id.clone())
            .filter(|id| id.ends_with(".container"))
            .collect();
        cancelar_observacion_manual(state, identidad.as_ref(), &ids);
    }
    let actor = identidad
        .as_ref()
        .map(|identidad| identidad.sub.clone())
        .unwrap_or_else(|| "sin-sesion".to_owned());
    let nuevo = NuevoTrabajo {
        kind: accion.as_str().to_owned(),
        actor,
        target_type: target_type.to_owned(),
        target_id: target_id.to_owned(),
        card_ids,
        claves,
        elementos: elementos
            .iter()
            .map(|elemento| ElementoTrabajo::pendiente(&elemento.id, &elemento.unidad))
            .collect(),
    };
    let estado = state.clone();
    let objetivo = target_id.to_owned();
    let trabajo = state.trabajos.crear(nuevo, move |control| {
        Box::pin(async move {
            publicar_linea(
                &estado,
                &control,
                &destinos,
                None,
                &format!(
                    "{} {}: {} elemento{}",
                    verbo_en_curso(accion),
                    objetivo,
                    elementos.len(),
                    if elementos.len() == 1 { "" } else { "s" }
                ),
            );
            let mut bien = 0usize;
            let mut mal = 0usize;
            for elemento in &elementos {
                let pendiente = ElementoTrabajo::pendiente(&elemento.id, &elemento.unidad);
                control.elemento_en_curso(&pendiente);
                publicar_linea(
                    &estado,
                    &control,
                    &destinos,
                    Some(&elemento.id),
                    &format!("{} {}", verbo_en_curso(accion), elemento.id),
                );
                let mut resultado = pendiente;
                match UnitName::parse(&elemento.unidad) {
                    Ok(unidad) => match estado.systemd.action(&unidad, accion).await {
                        Ok(estado_unidad) => {
                            resultado.status = "ok".to_owned();
                            resultado.active_state =
                                Some(estado_unidad.active_state.as_str().to_owned());
                        }
                        Err(error) => {
                            let (code, message) = fallo_publicable(&error, &elemento.unidad);
                            resultado.status = "error".to_owned();
                            resultado.code = Some(code);
                            resultado.message = Some(message);
                        }
                    },
                    Err(error) => {
                        let (code, message) = fallo_publicable(&error, &elemento.unidad);
                        resultado.status = "error".to_owned();
                        resultado.code = Some(code);
                        resultado.message = Some(message);
                    }
                }
                if resultado.status == "ok" {
                    bien += 1;
                    publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        Some(&elemento.id),
                        &format!("{} {}", elemento.id, verbo_hecho(accion)),
                    );
                } else {
                    mal += 1;
                    publicar_linea(
                        &estado,
                        &control,
                        &destinos,
                        Some(&elemento.id),
                        &format!(
                            "{} no se pudo {}: {}",
                            elemento.id,
                            match accion {
                                UnitAction::Start => "arrancar",
                                UnitAction::Stop => "parar",
                                UnitAction::Restart => "reiniciar",
                            },
                            resultado.message.as_deref().unwrap_or("error")
                        ),
                    );
                }
                registrar_accion(
                    identidad.as_ref(),
                    accion.as_str(),
                    &format!("{objetivo}/{}", resultado.id),
                    &resultado.status,
                );
                control.elemento_terminado(resultado);
            }
            publicar_linea(
                &estado,
                &control,
                &destinos,
                None,
                &if mal == 0 {
                    format!("{objetivo} {}", verbo_hecho(accion))
                } else if bien > 0 {
                    format!("{objetivo} quedó a medias: {bien} bien, {mal} mal")
                } else {
                    format!("{objetivo} no se pudo accionar: {mal} mal")
                },
            );
            avisar_modelo(&estado);
        })
    });
    RespuestaAccion::Trabajo(trabajo)
}

/// La acción de la ruta, o el `404` que dice cuáles valen.
fn accion_de_ruta(accion: &str) -> Result<UnitAction, AppError> {
    UnitAction::parse(accion).ok_or_else(|| {
        AppError::NotFound(format!(
            "la acción `{accion}` no existe: se esperaba `start`, `stop` o `restart`"
        ))
    })
}

/// El bloqueo de accionar un recurso, con el mismo orden de
/// guardas que el resto de acciones sobre el grafo.
///
/// Lo usa Build para su preflight: un `.build` inválido, con
/// conflicto, con la capa caída o sin cargar bloquea con el
/// código de la casa, sin inventar uno paralelo.
pub(crate) fn bloqueo_de_recurso(recurso: &Recurso) -> Option<(String, String)> {
    bloqueo(&Vista::from(recurso), UnitAction::Restart, None)
}

/// Las unidades de una tarjeta para su hub, con el criterio del
/// flujo de logs: fuera la unidad cargada desde otra ruta.
///
/// Entran los servicios y los `.build` y `.image` que la
/// tarjeta referencia: la salida del journal de una construcción
/// o una descarga se lee en el flujo de la tarjeta, y la
/// membresía es una sola lista para suscripción y publicación,
/// para que publicar nunca sustituya el hub que un visor abierto
/// está leyendo.
pub(crate) fn unidades_de_tarjeta(
    foto: &InstantaneaModelo,
    tarjeta: &str,
) -> Vec<crate::registros::UnidadDeTarjeta> {
    let mut unidades: Vec<crate::registros::UnidadDeTarjeta> = foto
        .services
        .iter()
        .filter(|servicio| servicio.card_id == tarjeta)
        .filter(|servicio| servicio.systemd.origin_matches != Some(false))
        .map(|servicio| crate::registros::UnidadDeTarjeta {
            file: servicio.id.clone(),
            unit: servicio.systemd.expected_unit.clone(),
        })
        .collect();
    if let Some(tarjeta) = foto.cards.iter().find(|candidata| candidata.id == tarjeta) {
        for recurso in tarjeta
            .resource_ids
            .iter()
            .filter_map(|id| foto.resources.iter().find(|r| &r.id == id))
            .filter(|recurso| recurso.kind == "build" || recurso.kind == "image")
            .filter(|recurso| recurso.systemd.origin_matches != Some(false))
        {
            unidades.push(crate::registros::UnidadDeTarjeta {
                file: recurso.id.clone(),
                unit: recurso.systemd.expected_unit.clone(),
            });
        }
    }
    unidades
}

/// `POST /api/v1/model/cards/{id}/{action}` — la tarjeta, solo
/// sus `.container`, como trabajo serializado por la tarjeta.
pub async fn accionar_tarjeta(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path((id, accion)): Path<(String, String)>,
) -> Result<RespuestaAccion, AppError> {
    let accion = accion_de_ruta(&accion)?;
    let foto = construir(&state).await;
    let tarjeta = foto
        .cards
        .iter()
        .find(|tarjeta| tarjeta.id == id)
        .ok_or_else(|| AppError::NotFound(format!("la tarjeta `{id}` no existe")))?;

    let vistas: Vec<Vista<'_>> = tarjeta
        .service_ids
        .iter()
        .filter_map(|servicio_id| {
            foto.services
                .iter()
                .find(|servicio| &servicio.id == servicio_id)
        })
        .map(Vista::from)
        .collect();
    let destinos = vec![DestinoSalida {
        tarjeta: id.clone(),
        unidades: unidades_de_tarjeta(&foto, &id),
    }];

    Ok(accionar(
        &state,
        identidad.map(|Extension(i)| i),
        accion,
        "card",
        &id,
        vistas,
        vec![format!("card:{id}")],
        vec![id.clone()],
        destinos,
    ))
}

/// `POST /api/v1/model/entities/{file}/{action}` — un servicio o
/// un recurso desde su ficha, por nombre de archivo, como
/// trabajo. El servicio se serializa con su tarjeta; el recurso,
/// con cada tarjeta que lo usa y consigo mismo.
pub async fn accionar_entidad(
    State(state): State<AppState>,
    identidad: Option<Extension<SessionIdentity>>,
    Path((archivo, accion)): Path<(String, String)>,
) -> Result<RespuestaAccion, AppError> {
    let accion = accion_de_ruta(&accion)?;
    let foto = construir(&state).await;

    let (vista, claves, card_ids) =
        if let Some(servicio) = foto.services.iter().find(|servicio| servicio.id == archivo) {
            (
                Vista::from(servicio),
                vec![format!("card:{}", servicio.card_id)],
                vec![servicio.card_id.clone()],
            )
        } else if let Some(recurso) = foto.resources.iter().find(|recurso| recurso.id == archivo) {
            let mut card_ids: Vec<String> = Vec::new();
            for uso in &recurso.used_by {
                if !card_ids.contains(&uso.card_id) {
                    card_ids.push(uso.card_id.clone());
                }
            }
            let mut claves = vec![format!("entity:{archivo}")];
            claves.extend(card_ids.iter().map(|tarjeta| format!("card:{tarjeta}")));
            (Vista::from(recurso), claves, card_ids)
        } else {
            return Err(AppError::NotFound(format!(
                "`{archivo}` no es un servicio ni un recurso del modelo"
            )));
        };
    let destinos = card_ids
        .iter()
        .map(|tarjeta| DestinoSalida {
            tarjeta: tarjeta.clone(),
            unidades: unidades_de_tarjeta(&foto, tarjeta),
        })
        .collect();

    Ok(accionar(
        &state,
        identidad.map(|Extension(i)| i),
        accion,
        "entity",
        &archivo,
        vec![vista],
        claves,
        card_ids,
        destinos,
    ))
}

/// Las unidades de una tarjeta del modelo, para pedir sus logs.
///
/// Solo una tarjeta del modelo —por su identidad— tiene flujo: una
/// identidad desconocida contesta `unit_not_found` sin abrirlo. Un
/// servicio cuya unidad cargada viene de otra ruta queda fuera del
/// lector con el mismo criterio que la guarda de raíz de acciones:
/// su journal no es el de esta casa. Con la capa systemd degradada
/// se devuelven las unidades esperadas: journald sobrevive al
/// contenedor y al gestor que no contesta.
pub(crate) async fn tarjeta_para_logs(
    state: &AppState,
    tarjeta: &str,
) -> Result<Vec<crate::registros::UnidadDeTarjeta>, AppError> {
    let foto = construir(state).await;
    if !foto.cards.iter().any(|candidata| candidata.id == tarjeta) {
        return Err(SystemdError::UnitNotFound {
            unit: tarjeta.to_owned(),
        }
        .into());
    }
    Ok(unidades_de_tarjeta(&foto, tarjeta))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use axum::body::BodyDataStream;
    use axum::http::{Method, StatusCode};
    use futures_util::StreamExt;

    use crate::podman::fake::FakeInventario;
    use crate::podman::{ContenedorReal, Inventario};
    use crate::systemd::UnitAction;
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};
    use crate::test_support::{
        DobleQueFalla, EMISOR_CAIDO, cookie_de_sesion_con_auth_time_hace, entorno,
        entorno_con_modelo, entorno_oidc, entorno_oidc_con_extra, peticion, peticion_con_cookie,
        peticion_cruda,
    };

    /// El plazo de las esperas del flujo.
    const ESPERA: Duration = Duration::from_secs(5);

    /// Una unidad generada desde un archivo de la raíz de prueba.
    fn unidad(raiz: &std::path::Path, nombre: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(nombre).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(&raiz.join(archivo).display().to_string()),
        }
    }

    /// Lee del cuerpo hasta tener un cuadro SSE completo.
    async fn leer_cuadro(cuerpo: &mut BodyDataStream) -> String {
        let mut cuadro = String::new();
        loop {
            let trozo = tokio::time::timeout(ESPERA, cuerpo.next())
                .await
                .expect("el cuadro tiene que llegar")
                .expect("el flujo sigue vivo")
                .expect("el trozo se lee");
            cuadro.push_str(&String::from_utf8_lossy(&trozo));
            if cuadro.contains("\n\n") {
                return cuadro;
            }
        }
    }

    /// El `data` de un cuadro SSE como JSON.
    fn data_del_cuadro(cuadro: &str) -> serde_json::Value {
        let linea = cuadro
            .lines()
            .find(|linea| linea.starts_with("data:"))
            .expect("el cuadro lleva data");
        serde_json::from_str(linea.trim_start_matches("data:").trim()).expect("el data es JSON")
    }

    /// La instantánea trae tarjetas por etiqueta con la envoltura.
    #[tokio::test]
    async fn la_instantanea_trae_tarjetas_por_etiqueta() {
        let inventario = Inventario {
            contenedores: vec![ContenedorReal {
                id: "c1".to_owned(),
                nombre: "systemd-web".to_owned(),
                estado: "running".to_owned(),
                ..ContenedorReal::default()
            }],
            ..Inventario::default()
        };
        let entorno = entorno_con_modelo(
            Arc::new(FakeSystemd::con([unidad(
                std::path::Path::new("/raiz"),
                "web.service",
                "web.container",
            )])),
            Arc::new(FakeInventario::con(inventario)),
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["layers"]["podman"]["status"], "ok");
        assert_eq!(cuerpo["data"]["cards"][0]["name"], "atareao");
        assert_eq!(cuerpo["data"]["services"][0]["id"], "web.container");
        assert_eq!(cuerpo["data"]["services"][0]["podman"]["present"], true);
    }

    /// Sin sesión en modo OIDC, el modelo da 401 con la envoltura.
    #[tokio::test]
    async fn sin_sesion_el_modelo_da_401() {
        let entorno = entorno_oidc().await;

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::UNAUTHORIZED, "{cuerpo}");
        assert!(cuerpo.get("error").is_some(), "{cuerpo}");
    }

    /// Una capa caída degrada la instantánea, no la convierte en 500.
    #[tokio::test]
    async fn una_capa_caida_degrada_sin_500() {
        let entorno = entorno_con_modelo(
            Arc::new(DobleQueFalla::con(|| {
                crate::systemd::SystemdError::Transport {
                    causa: Box::new(std::io::Error::other("sin bus")),
                }
            })),
            Arc::new(FakeInventario::caido()),
        )
        .await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\n",
        )
        .expect("fixture");

        let (status, cuerpo) = peticion(&entorno.app(), Method::GET, "/api/v1/model").await;

        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["layers"]["systemd"]["status"], "degraded");
        assert_eq!(cuerpo["data"]["layers"]["podman"]["status"], "degraded");
        assert_eq!(
            cuerpo["data"]["services"][0]["systemd"]["loaded"],
            serde_json::Value::Null
        );
        assert_eq!(
            cuerpo["data"]["externals"].as_array().map(Vec::len),
            Some(0)
        );
    }

    /// El canal empuja la inicial y una reconstruida tras el aviso.
    #[tokio::test]
    async fn el_canal_empuja_inicial_y_reconstruida() {
        let entorno = entorno().await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");

        let respuesta = peticion_cruda(&entorno.app(), Method::GET, "/api/v1/model/stream").await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let mut cuerpo = respuesta.into_body().into_data_stream();

        let primero = leer_cuadro(&mut cuerpo).await;
        assert!(primero.contains("event: model"), "{primero}");
        assert_eq!(
            data_del_cuadro(&primero)["data"]["cards"][0]["name"],
            "atareao"
        );

        // Un archivo nuevo y el aviso: la siguiente instantánea lo trae
        // sin reconectar, reconstruida entera.
        std::fs::write(
            entorno.quadlet_dir().join("db.container"),
            "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");
        entorno
            .state()
            .avisos_modelo
            .send(())
            .expect("hay un suscriptor");

        let segundo = leer_cuadro(&mut cuerpo).await;
        let datos = data_del_cuadro(&segundo);
        assert_eq!(
            datos["data"]["services"].as_array().map(Vec::len),
            Some(2),
            "{datos}"
        );

        entorno.cerrar();
    }
    /// Una unidad cargada cuya procedencia es el archivo dado.
    fn cargada(unidad_nombre: &str, archivo: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(unidad_nombre).expect("nombre válido"),
            active_state: ActiveState::Active,
            sub_state: "running".to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde(archivo),
        }
    }

    /// Escribe un archivo en la raíz del entorno.
    fn escribir(entorno: &crate::test_support::Entorno, nombre: &str, contenido: &str) {
        std::fs::write(entorno.quadlet_dir().join(nombre), contenido).expect("fixture");
    }

    /// Acciona y espera el trabajo por condición: la respuesta
    /// es `202` con el trabajo y el desenlace llega por él.
    async fn accionar_y_esperar(
        entorno: &crate::test_support::Entorno,
        ruta: &str,
    ) -> serde_json::Value {
        let (status, cuerpo) = peticion(&entorno.app(), Method::POST, ruta).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        let id = cuerpo["data"]["id"]
            .as_str()
            .expect("id del trabajo")
            .to_owned();
        tokio::time::timeout(ESPERA, async {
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
        let (status, cuerpo) =
            peticion(&entorno.app(), Method::GET, &format!("/api/v1/jobs/{id}")).await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        cuerpo
    }

    /// Escenario «Stop con recurso compartido»: solo paran los
    /// contenedores de la tarjeta y la red compartida queda viva.
    #[tokio::test]
    async fn parar_tarjeta_no_toca_la_red_compartida() {
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("db.service", "db.container"),
            cargada("solo.service", "solo.container"),
            cargada("app-network.service", "app.network"),
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nNetwork=app.network\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\nNetwork=app.network\n",
        );
        escribir(
            &entorno,
            "solo.container",
            "[Container]\nImage=redis\nLabel=podpot.stack=otra\nNetwork=app.network\n",
        );
        escribir(&entorno, "app.network", "[Network]\n");

        let cuerpo = accionar_y_esperar(&entorno, "/api/v1/model/cards/label%3Aatareao/stop").await;

        assert_eq!(cuerpo["data"]["state"], "completed", "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(cuerpo["data"]["elements"].as_array().map(Vec::len), Some(2));
        let ejecutadas = fake.acciones_ejecutadas();
        assert_eq!(
            ejecutadas,
            [
                ("db.service".to_owned(), UnitAction::Stop),
                ("web.service".to_owned(), UnitAction::Stop),
            ],
            "solo los contenedores de la tarjeta, ningún recurso"
        );
    }

    /// Escenario «Start no acciona el volumen»: systemd tira de él.
    #[tokio::test]
    async fn arrancar_tarjeta_no_acciona_el_volumen() {
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("datos-volume.service", "datos.volume"),
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nVolume=datos.volume:/data\n",
        );
        escribir(&entorno, "datos.volume", "[Volume]\n");

        let cuerpo =
            accionar_y_esperar(&entorno, "/api/v1/model/cards/label%3Aatareao/start").await;

        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(
            fake.acciones_ejecutadas(),
            [("web.service".to_owned(), UnitAction::Start)]
        );
    }

    /// Escenario «Fallo parcial»: dicho por servicio, sin resumir éxito.
    #[tokio::test]
    async fn fallo_parcial_se_dice_por_servicio() {
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("db.service", "db.container"),
        ]));
        fake.fallar_al_accionar("db.service");
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\n",
        );

        let cuerpo =
            accionar_y_esperar(&entorno, "/api/v1/model/cards/label%3Aatareao/restart").await;

        assert_eq!(
            cuerpo["data"]["state"], "completed_with_failures",
            "{cuerpo}"
        );
        assert_eq!(cuerpo["data"]["outcome"], "partial", "{cuerpo}");
        let resultados = cuerpo["data"]["elements"].as_array().expect("elementos");
        let por_id = |id: &str| {
            resultados
                .iter()
                .find(|r| r["id"] == id)
                .expect("resultado del servicio")
        };
        assert_eq!(por_id("web.container")["status"], "ok");
        assert_eq!(por_id("db.container")["status"], "error");
        assert_eq!(por_id("db.container")["code"], "systemd_operation_failed");
    }

    /// Bloqueos del plan: conflicto, inválido, no cargada y referencia
    /// no soportada dan motivo y no llaman a systemd.
    #[tokio::test]
    async fn bloqueos_con_motivo_no_ejecutan_nada() {
        // Conflicto de nombre real entre dos servicios de la tarjeta.
        let fake = Arc::new(FakeSystemd::con([
            cargada("web.service", "web.container"),
            cargada("db.service", "db.container"),
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nContainerName=igual\nLabel=podpot.stack=atareao\n",
        );
        escribir(
            &entorno,
            "db.container",
            "[Container]\nImage=postgres\nContainerName=igual\nLabel=podpot.stack=atareao\n",
        );
        let (_, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/stop",
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert!(
            cuerpo["data"]["results"]
                .as_array()
                .expect("resultados")
                .iter()
                .any(|r| r["code"] == "name_conflict"),
            "{cuerpo}"
        );
        assert_eq!(fake.acciones(), 0, "el conflicto no ejecuta ni a medias");

        // Archivo inválido, unidad no cargada y Pod= no soportado.
        for (contenido, unidades, codigo) in [
            (
                "[Container]\nImage nginx\n",
                vec![cargada("web.service", "web.container")],
                "invalid_file",
            ),
            ("[Container]\nImage=nginx\n", Vec::new(), "unit_not_loaded"),
            (
                "[Container]\nImage=nginx\nPod=algo.pod\n",
                vec![cargada("web.service", "web.container")],
                "unsupported_reference",
            ),
        ] {
            let fake = Arc::new(FakeSystemd::con(unidades));
            let entorno = entorno_con_modelo(
                fake.clone(),
                Arc::new(FakeInventario::con(Inventario::default())),
            )
            .await;
            escribir(&entorno, "web.container", contenido);
            let (_, cuerpo) = peticion(
                &entorno.app(),
                Method::POST,
                "/api/v1/model/entities/web.container/start",
            )
            .await;
            assert_eq!(cuerpo["data"]["outcome"], "blocked", "{codigo}: {cuerpo}");
            assert_eq!(cuerpo["data"]["results"][0]["code"], codigo, "{cuerpo}");
            assert!(
                cuerpo["data"]["results"][0]["message"]
                    .as_str()
                    .is_some_and(|mensaje| !mensaje.is_empty()),
                "el bloqueo dice su motivo: {cuerpo}"
            );
            assert_eq!(fake.acciones(), 0, "{codigo} no ejecuta");
        }
    }

    /// Tarjeta propia: Stop bloqueado y Restart con reautenticación,
    /// también por las rutas del modelo.
    #[tokio::test]
    async fn tarjeta_propia_protegida_en_el_modelo() {
        let fake = Arc::new(FakeSystemd::con([cargada(
            "podpot.service",
            "podpot.container",
        )]));
        let entorno = entorno_oidc_con_extra(
            fake.clone(),
            EMISOR_CAIDO,
            &[
                ("PODPOT_SELF_UNIT", "podpot.service"),
                ("PODPOT_SELF_QUADLET", "podpot.container"),
            ],
        )
        .await;
        escribir(&entorno, "podpot.container", "[Container]\nImage=podpot\n");
        let reciente = cookie_de_sesion_con_auth_time_hace(60);
        let vieja = cookie_de_sesion_con_auth_time_hace(16 * 60);

        let (_, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/podpot.container/stop",
            &reciente,
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert_eq!(cuerpo["data"]["results"][0]["code"], "protected_unit");

        let (_, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/own%3Apodpot.container/restart",
            &vieja,
        )
        .await;
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        assert_eq!(cuerpo["data"]["results"][0]["code"], "reauth_required");
        assert_eq!(fake.acciones(), 0, "nada se ejecutó");

        let (status, cuerpo) = peticion_con_cookie(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/own%3Apodpot.container/restart",
            &reciente,
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{cuerpo}");
        let id = cuerpo["data"]["id"].as_str().expect("id").to_owned();
        tokio::time::timeout(ESPERA, async {
            loop {
                if entorno
                    .state()
                    .trabajos
                    .obtener(&id)
                    .expect("está")
                    .state
                    .terminado()
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("el trabajo termina");
        assert_eq!(fake.acciones(), 1);
    }

    /// Guarda de raíz: la API vieja ya no existe, accionar por el
    /// modelo lo bloqueado no ejecuta, los logs de una tarjeta cuya
    /// única unidad viene de otra ruta abren degradados sin leerla y
    /// una tarjeta desconocida da `unit_not_found`.
    #[tokio::test]
    async fn unidad_fuera_de_la_raiz_no_se_acciona_ni_da_logs() {
        let fake = Arc::new(FakeSystemd::con([
            UnitStatus {
                name: UnitName::parse("ajena.service").expect("válido"),
                active_state: ActiveState::Active,
                sub_state: "running".to_owned(),
                unit_file_state: UnitFileState::Generated,
                origin: UnitOrigin::desde("/otra/ruta/ajena.container"),
            },
            UnitStatus {
                name: UnitName::parse("web.service").expect("válido"),
                active_state: ActiveState::Active,
                sub_state: "running".to_owned(),
                unit_file_state: UnitFileState::Generated,
                origin: UnitOrigin::desde("/otra/ruta/web.container"),
            },
        ]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        // El archivo existe en la raíz, pero la unidad cargada viene de
        // otra ruta: no es la suya.
        escribir(&entorno, "web.container", "[Container]\nImage=nginx\n");

        // La API vieja murió con el modelo anterior.
        for ruta in ["/api/v1/units", "/api/v1/units/stream"] {
            let (status, cuerpo) = peticion(&entorno.app(), Method::GET, ruta).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{ruta}: {cuerpo}");
            assert_eq!(cuerpo["error"]["code"], "not_found");
        }
        // Accionar el servicio cuya unidad viene de otra ruta queda
        // bloqueado con motivo, sin ejecutar.
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/entities/web.container/stop",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cuerpo}");
        assert_eq!(cuerpo["data"]["outcome"], "blocked", "{cuerpo}");
        // Y sus logs: la tarjeta existe pero su única unidad viene de
        // otra ruta, así que el flujo abre degradado sin leerla; una
        // tarjeta desconocida da `unit_not_found` sin abrir el flujo.
        let respuesta = peticion_cruda(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/cards/own%3Aweb.container/logs/stream",
        )
        .await;
        assert_eq!(respuesta.status(), StatusCode::OK);
        let mut cuerpo = respuesta.into_body().into_data_stream();
        let mut degradado = String::new();
        for _ in 0..4 {
            degradado = leer_cuadro(&mut cuerpo).await;
            if degradado.contains("degraded") {
                break;
            }
        }
        assert!(
            degradado.contains("degraded"),
            "sin unidad gobernada el flujo degrada dicho: {degradado:?}"
        );
        drop(cuerpo);
        let (status, cuerpo) = peticion(
            &entorno.app(),
            Method::GET,
            "/api/v1/model/cards/label%3Aajena/logs/stream",
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "unit_not_found");
        assert_eq!(fake.acciones(), 0, "fuera de la raíz no se ejecuta");
    }

    /// Un recurso se acciona desde su ficha por nombre de archivo.
    #[tokio::test]
    async fn recurso_desde_su_ficha_se_acciona_por_archivo() {
        let fake = Arc::new(FakeSystemd::con([cargada(
            "datos-volume.service",
            "datos.volume",
        )]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(&entorno, "datos.volume", "[Volume]\n");

        let cuerpo =
            accionar_y_esperar(&entorno, "/api/v1/model/entities/datos.volume/restart").await;

        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert_eq!(
            fake.acciones_ejecutadas(),
            [("datos-volume.service".to_owned(), UnitAction::Restart)]
        );
    }

    /// Dos acciones sobre la misma tarjeta se serializan: la
    /// segunda nace en cola dicha como en cola, cancelarla en
    /// cola no ejecuta nada y la primera termina al abrir la
    /// puerta del doble.
    #[tokio::test]
    async fn segunda_accion_misma_tarjeta_en_cola_y_cancelable() {
        let fake = Arc::new(FakeSystemd::con([cargada("web.service", "web.container")]));
        let abrir = fake.detener_acciones();
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        );

        let (status, primero) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/restart",
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{primero}");
        let (status, segundo) = peticion(
            &entorno.app(),
            Method::POST,
            "/api/v1/model/cards/label%3Aatareao/stop",
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{segundo}");
        assert_eq!(segundo["data"]["state"], "queued", "{segundo}");
        let segundo_id = segundo["data"]["id"].as_str().expect("id").to_owned();

        let (status, cancelado) = peticion(
            &entorno.app(),
            Method::POST,
            &format!("/api/v1/jobs/{segundo_id}/cancel"),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{cancelado}");
        assert_eq!(cancelado["data"]["state"], "cancelled");
        assert_eq!(cancelado["data"]["elements"][0]["status"], "cancelled");

        abrir.send(true).expect("hay una acción esperando");
        let primero_id = primero["data"]["id"].as_str().expect("id").to_owned();
        tokio::time::timeout(ESPERA, async {
            loop {
                if entorno
                    .state()
                    .trabajos
                    .obtener(&primero_id)
                    .expect("está")
                    .state
                    .terminado()
                {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("el primero termina");
        assert_eq!(
            fake.acciones_ejecutadas(),
            [("web.service".to_owned(), UnitAction::Restart)],
            "lo cancelado en cola no se ejecutó"
        );
    }

    /// La salida del trabajo llega al flujo de la tarjeta como
    /// líneas de acción distinguibles del journal.
    #[tokio::test]
    async fn salida_del_trabajo_en_el_flujo_de_la_tarjeta() {
        let fake = Arc::new(FakeSystemd::con([cargada("web.service", "web.container")]));
        let entorno = entorno_con_modelo(
            fake.clone(),
            Arc::new(FakeInventario::con(Inventario::default())),
        )
        .await;
        escribir(
            &entorno,
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        );

        let cuerpo =
            accionar_y_esperar(&entorno, "/api/v1/model/cards/label%3Aatareao/restart").await;
        assert_eq!(cuerpo["data"]["outcome"], "ok", "{cuerpo}");
        assert!(
            cuerpo["data"]["output"]
                .as_array()
                .expect("salida")
                .iter()
                .any(|linea| linea["line"] == "web.container reiniciado"),
            "{cuerpo}"
        );

        // El hub de la tarjeta guarda las líneas de acción en su
        // anillo: suscribirse las enseña con origen de acción.
        let unidades = super::tarjeta_para_logs(entorno.state(), "label:atareao")
            .await
            .expect("tarjeta del modelo");
        let mut flujo = entorno
            .state()
            .registros
            .suscribir("label:atareao", &unidades, None);
        let mut de_accion = Vec::new();
        while let Ok(evento) = flujo.try_recv() {
            if let crate::registros::EventoDeRegistros::Linea(linea) = evento
                && linea.origin == crate::registros::OrigenDeLinea::Action
            {
                de_accion.push(linea.line);
            }
        }
        assert!(
            de_accion
                .iter()
                .any(|linea| linea == "web.container reiniciado"),
            "{de_accion:?}"
        );
    }
}

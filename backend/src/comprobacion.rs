//! Comprobación de actualizaciones sin descargar.
//!
//! Pregunta al registro por el digest de la etiqueta con
//! la API v2 directa —el endpoint compat de distribución
//! no existe en el suelo Podman 5.2— y compara en local
//! para `local`, `.image` y `.build` sin ejecutar nada.
//! Comprobar no descarga capas, no ejecuta unidades y no
//! reinicia: lista disponible, al día o no comprobable
//! con motivo y salida, y anota la última comprobación
//! en el estado persistente para que la marca de la
//! tarjeta sobreviva al reinicio sin base de datos.
//!
//! La credencial, cuando la hay, sale del `AuthFile=`
//! declarado y alcanzable o del archivo de autenticación
//! del usuario montado, vive solo en memoria durante el
//! flujo de token y nunca entra en registro, errores ni
//! estado.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::{Mutex, Semaphore};

use crate::ajustes::{AjustesError, EstadoActualizaciones};
use crate::modelo::{
    EstadoObservacion, EstadoVueltaAtras, InstantaneaModelo, Referencia, Servicio,
    identificador_resuelto,
};
use crate::podman::Inventario;

/// Plazo por fuente de registro: una casa con muchos
/// registros no cuelga la comprobación entera.
pub const PLAZO_FUENTE: Duration = Duration::from_secs(20);
/// Fuentes a la vez como máximo, como el colector.
const CONCURRENCIA: usize = 4;
/// Cuerpo de manifiesto más grande que se lee en GET.
const TOPE_MANIFIESTO: usize = 4 * 1024 * 1024;
/// Redirecciones que se siguen a mano como máximo.
const MAX_REDIRECCIONES: usize = 5;
/// `Accept` de índice y manifiesto, OCI y Docker.
const ACCEPT_MANIFIESTO: &str = "application/vnd.oci.image.index.v1+json, \
    application/vnd.docker.distribution.manifest.list.v2+json, \
    application/vnd.oci.image.manifest.v1+json, \
    application/vnd.docker.distribution.manifest.v2+json";

/// El resultado de comprobar un servicio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultadoServicio {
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
    /// Imagen declarada en `Image=`, si la hay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_image: Option<String>,
    /// Vía: `registry`, `image`, `build` o `local`.
    pub source_kind: String,
    /// `available`, `up_to_date` o `not_checkable`.
    pub status: String,
    /// Código estable del motivo, si no está al día.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Motivo en lenguaje llano.
    pub message: String,
    /// Salida en lenguaje llano, si la hay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<String>,
    /// Digest remoto conocido, si el registro lo dio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_digest: Option<String>,
    /// Identificador de la imagen del contenedor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_image_id: Option<String>,
    /// Digest de la imagen del contenedor al comprobar:
    /// si cambia, la marca caduca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_image_digest: Option<String>,
    /// Identificador que resuelve la imagen declarada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_image_id: Option<String>,
    /// Cuándo se comprobó, en milisegundos.
    pub checked_at_ms: i64,
    /// Si hay imagen anterior guardada de una
    /// actualización anterior por podpot.
    #[serde(default)]
    pub previous_image_saved: bool,
    /// Actualización revertida con bloqueo vigente.
    #[serde(default)]
    pub reverted: bool,
    /// Bloqueo de la candidata hasta, si está revertido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollback_blocked_until_ms: Option<i64>,
}

/// La última comprobación anotada, con su resumen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UltimaComprobacion {
    /// Cuándo terminó, en milisegundos.
    pub checked_at_ms: i64,
    /// `manual` o `dry_run`.
    pub origin: String,
    /// Servicios con actualización disponible.
    pub available: usize,
    /// Servicios al día.
    pub up_to_date: usize,
    /// Servicios no comprobables.
    pub not_checkable: usize,
    /// Si se pudo anotar en el estado persistente.
    pub annotated: bool,
    /// Por qué no se pudo anotar, si es el caso.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation_error: Option<String>,
    /// Montaje exacto que falta para anotar, si falta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing_mount: Option<String>,
    /// Servicios omitidos por el temporizador nativo.
    #[serde(default)]
    pub skipped: usize,
    /// Archivos omitidos por el temporizador nativo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped_services: Vec<String>,
}

/// La imagen anterior guardada de un servicio: lo que
/// la vuelta atrás manual usa, anotado antes de descargar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImagenAnteriorGuardada {
    /// Archivo `.container` del servicio.
    pub service_id: String,
    /// Nombre visible del servicio.
    #[serde(default)]
    pub service_name: String,
    /// Tarjeta del servicio.
    #[serde(default)]
    pub card_id: String,
    /// Nombre de la tarjeta.
    #[serde(default)]
    pub card_name: String,
    /// Unidad del servicio.
    #[serde(default)]
    pub unit: String,
    /// Referencia declarada al actualizar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_image: Option<String>,
    /// Identificador de la imagen anterior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_image_id: Option<String>,
    /// Digest de la imagen anterior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_image_digest: Option<String>,
    /// Digests de repositorio de la anterior.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub previous_repo_digests: Vec<String>,
    /// Identificador de la candidata tras descargar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate_image_id: Option<String>,
    /// Digest de la candidata conocida.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate_digest: Option<String>,
    /// Cuándo se anotó la actualización.
    #[serde(default)]
    pub updated_at_ms: i64,
    /// Origen: `card`, `entity`, `selected` o
    /// `all_available`.
    #[serde(default)]
    pub origin: String,
    /// Marca de revertida tras volver atrás.
    #[serde(default)]
    pub reverted: bool,
    /// Cuándo se revirtió, si se revirtió.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverted_at_ms: Option<i64>,
    /// Bloqueo de reintento vigente hasta, si lo hay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollback_blocked_until_ms: Option<i64>,
    /// Protección en limpieza hasta, calculada al enseñar:
    /// no se guarda, sale del plazo y de la anotación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protection_until_ms: Option<i64>,
    /// Último digest avisado por webhook.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notified_digest: Option<String>,
    /// Observación automática: `watching`, `cancelled`,
    /// `expired`, `reverted_auto` o `reverted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_status: Option<String>,
    /// Inicio de la ventana de observación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_started_at_ms: Option<i64>,
    /// Fin de la ventana de observación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_until_ms: Option<i64>,
    /// Señal que disparó o cerró la observación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_signal: Option<String>,
    /// Mensaje en llano de la observación.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_message: Option<String>,
    /// Origen observado: `podpot` o `native_timer`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_origin: Option<String>,
    /// Contenedor observado al armar, si se conocía.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_container_id: Option<String>,
    /// Contador de reinicios base al armar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_restart_count: Option<i64>,
}

/// El estado de la comprobación periódica para la página.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoPeriodica {
    /// Frecuencia de Ajustes.
    pub frequency: String,
    /// Hora diaria o semanal de Ajustes.
    pub time: String,
    /// Próxima comprobación debida, si está armada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_check_at_ms: Option<i64>,
    /// Zona horaria del sistema aplicada.
    pub timezone: String,
    /// Omitidas por temporizador en la última.
    pub skipped_services: Vec<String>,
}

/// La vista de comprobación para la página.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VistaComprobacion {
    /// La última comprobación, si la hubo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_check: Option<UltimaComprobacion>,
    /// Resultado anotado por servicio, ordenado.
    pub services: Vec<ResultadoServicio>,
    /// Imágenes anteriores guardadas, ordenadas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub previous_images: Vec<ImagenAnteriorGuardada>,
    /// Estado de la periódica, si la API lo compone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periodic: Option<EstadoPeriodica>,
}

/// El digest pelado de un `repositorio@sha256:...` de
/// Podman; si ya viene pelado, tal cual.
fn digest_pelado(digest: &str) -> String {
    digest
        .rsplit_once('@')
        .map(|(_, pelado)| pelado.to_owned())
        .unwrap_or_else(|| digest.to_owned())
}

/// La versión de podpot comprobada al pulsar.
///
/// Sin anotar en estado ni marca persistente: nace de
/// una pulsación y muere con la respuesta. El digest es
/// la verdad del veredicto; el número de la última
/// versión semántica es ayuda para nombrarla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VistaVersionPodpot {
    /// Versión del binario que corre.
    pub current_version: String,
    /// `available`, `up_to_date` o `not_checkable`.
    pub status: String,
    /// Código estable si no se pudo comprobar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Veredicto o motivo en lenguaje llano.
    pub message: String,
    /// Salida en lenguaje llano, si la hay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remedy: Option<String>,
    /// Archivo Quadlet de la propia, si se resolvió.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_id: Option<String>,
    /// Imagen declarada de la propia, tal cual.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_image: Option<String>,
    /// Digest de la imagen que corre, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_digest: Option<String>,
    /// Digest de `latest` en su repositorio, si respondió.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_digest: Option<String>,
    /// Última versión semántica mayor que la actual.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_version: Option<String>,
    /// Cuándo se comprobó, en milisegundos.
    pub checked_at_ms: i64,
}

impl VistaVersionPodpot {
    fn no_comprobable(
        code: &str,
        message: String,
        remedy: Option<String>,
        servicio: Option<&Servicio>,
    ) -> Self {
        Self {
            current_version: env!("CARGO_PKG_VERSION").to_owned(),
            status: "not_checkable".to_owned(),
            code: Some(code.to_owned()),
            message,
            remedy,
            service_id: servicio.map(|s| s.id.clone()),
            declared_image: servicio.and_then(|s| s.image.clone()),
            current_digest: servicio
                .and_then(|s| s.podman.image_digest.clone())
                .map(|d| digest_pelado(&d)),
            available_digest: None,
            available_version: None,
            checked_at_ms: ahora_ms(),
        }
    }
}

/// Una referencia de registro ya parseada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciaRegistro {
    /// Host del registro, con puerto si lo lleva.
    pub registry: String,
    /// Repositorio sin registro ni etiqueta.
    pub repository: String,
    /// Etiqueta pedida.
    pub tag: String,
    /// Digest fijado en la referencia, si va por digest.
    pub pinned_digest: Option<String>,
}

impl ReferenciaRegistro {
    /// La clave de deduplicación y del doble.
    pub fn clave(&self) -> String {
        format!("{}/{}:{}", self.registry, self.repository, self.tag)
    }

    /// El host que sirve la API v2: Docker Hub responde
    /// en su host de registro, no en el de la referencia.
    fn host_api(&self) -> &str {
        match self.registry.as_str() {
            "docker.io" | "index.docker.io" | "registry-1.docker.io" => "registry-1.docker.io",
            otro => otro,
        }
    }

    /// Si el registro es loopback: solo ahí vale HTTP.
    fn es_loopback(&self) -> bool {
        let host = self
            .registry
            .rsplit_once(':')
            .filter(|(_, puerto)| puerto.chars().all(|c| c.is_ascii_digit()))
            .map(|(host, _)| host)
            .unwrap_or(&self.registry);
        matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1") || host.starts_with("127.")
    }
}

/// Por qué una referencia no se puede comprobar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorComprobacion {
    /// Código estable.
    pub code: String,
    /// Motivo en lenguaje llano, sin credenciales.
    pub message: String,
    /// Salida en lenguaje llano, si la hay.
    pub remedy: Option<String>,
    /// Espera de `Retry-After`, si el registro la dio.
    pub retry_after_secs: Option<u64>,
}

impl ErrorComprobacion {
    fn nuevo(code: &str, message: String, remedy: Option<String>) -> Self {
        Self {
            code: code.to_owned(),
            message,
            remedy,
            retry_after_secs: None,
        }
    }
}

/// Una credencial de registro en memoria.
///
/// El `Debug` no la enseña: ni usuario ni secreto salen
/// por un registro descuidado.
pub struct Credencial {
    usuario: String,
    secreto: String,
}

impl fmt::Debug for Credencial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credencial").finish_non_exhaustive()
    }
}

/// El puerto de comprobación de registro.
///
/// Solo sabe pedir el digest de una etiqueta y listar
/// las etiquetas de un repositorio sin descargar capas:
/// ni pull, ni token persistido, ni credenciales fuera
/// de la llamada.
#[async_trait]
pub trait ComprobadorRegistro: Send + Sync + fmt::Debug {
    /// El digest que el registro da para la etiqueta.
    async fn digest_remoto(
        &self,
        referencia: &ReferenciaRegistro,
        credencial: Option<&Credencial>,
    ) -> Result<String, ErrorComprobacion>;

    /// Las etiquetas del repositorio, paginadas con tope.
    async fn etiquetas(
        &self,
        referencia: &ReferenciaRegistro,
        credencial: Option<&Credencial>,
    ) -> Result<Vec<String>, ErrorComprobacion>;
}

/// Parsea una referencia cualificada de registro.
///
/// Nombre corto sin cualificar es error dicho: Podman lo
/// resolvería con su configuración de registros no
/// cualificados, que podpot no lee, y asumir Docker Hub
/// inventaría el digest.
pub fn parsear_referencia(imagen: &str) -> Result<ReferenciaRegistro, ErrorComprobacion> {
    let imagen = imagen.trim();
    let (nombre, pinned_digest) = match imagen.split_once('@') {
        Some((nombre, digest)) => (nombre, Some(digest.to_owned())),
        None => (imagen, None),
    };
    if let Some(digest) = &pinned_digest
        && !digest_valido(digest)
    {
        return Err(ErrorComprobacion::nuevo(
            "invalid_reference",
            format!("la referencia {imagen} lleva un digest que no casa con sha256"),
            Some("corrige la referencia en el Quadlet".to_owned()),
        ));
    }
    let (sin_etiqueta, tag) = match nombre.rsplit_once(':') {
        Some((base, etiqueta)) if !base.ends_with('/') && !etiqueta.contains('/') => {
            (base, etiqueta.to_owned())
        }
        _ => (nombre, "latest".to_owned()),
    };
    let (registry, repository) = match sin_etiqueta.split_once('/') {
        Some((primero, resto))
            if primero.contains('.') || primero.contains(':') || primero == "localhost" =>
        {
            (primero.to_lowercase(), resto.to_owned())
        }
        _ => {
            return Err(ErrorComprobacion::nuevo(
                "short_name",
                format!(
                    "la imagen {imagen} no está cualificada con su registro y podpot no asume cuál es"
                ),
                Some(
                    "cualifica la imagen con su registro, por ejemplo docker.io/library/nginx:latest"
                        .to_owned(),
                ),
            ));
        }
    };
    if repository.is_empty()
        || !repository
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._-/".contains(c))
        || tag.is_empty()
    {
        return Err(ErrorComprobacion::nuevo(
            "invalid_reference",
            format!("la referencia {imagen} no es una referencia de registro utilizable"),
            Some("corrige la referencia en el Quadlet".to_owned()),
        ));
    }
    Ok(ReferenciaRegistro {
        registry,
        repository,
        tag,
        pinned_digest,
    })
}

/// Si un digest casa con `sha256:` y 64 hexadecimales.
fn digest_valido(digest: &str) -> bool {
    digest
        .strip_prefix("sha256:")
        .is_some_and(|hex| hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Si la imagen declarada es local sin registro.
pub fn es_local(imagen: &str) -> bool {
    let imagen = imagen.trim();
    if let Some(hex) = imagen.strip_prefix("sha256:") {
        return hex.len() >= 12 && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if imagen.len() == 64 && imagen.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    imagen.split('/').next() == Some("localhost")
}

/// Una versión semántica `X.Y.Z` de una etiqueta, si lo es.
fn version_semantica(etiqueta: &str) -> Option<(u64, u64, u64)> {
    let limpia = etiqueta.strip_prefix('v').unwrap_or(etiqueta);
    let mut partes = limpia.split('.');
    let mayor: u64 = partes.next()?.parse().ok()?;
    let menor: u64 = partes.next()?.parse().ok()?;
    let parche: u64 = partes.next()?.parse().ok()?;
    if partes.next().is_some() {
        return None;
    }
    Some((mayor, menor, parche))
}

/// Comprueba la versión de podpot contra su registro.
///
/// Solo la llama la pulsación del botón: sin pulsar no
/// hay llamada. Pregunta por `latest` del repositorio de
/// la imagen declarada de la propia —fijar una versión
/// en el Quadlet no debe cegar el botón— y por las
/// etiquetas para nombrar la última semántica. Sin
/// credenciales nuevas: token anónimo, como la imagen
/// pública que es.
pub async fn comprobar_version_propia(
    foto: &InstantaneaModelo,
    comprobador: &dyn ComprobadorRegistro,
) -> VistaVersionPodpot {
    let protegidos: Vec<&Servicio> = foto
        .services
        .iter()
        .filter(|servicio| servicio.protected)
        .collect();
    let servicio = match protegidos.as_slice() {
        [] => {
            return VistaVersionPodpot::no_comprobable(
                "self_not_identified",
                "la unidad propia de podpot no está identificada y no se adivina cuál es"
                    .to_owned(),
                Some(
                    "declara PODPOT_SELF_UNIT y PODPOT_SELF_QUADLET o revisa la zona de despliegue"
                        .to_owned(),
                ),
                None,
            );
        }
        [uno] => *uno,
        _ => {
            return VistaVersionPodpot::no_comprobable(
                "self_ambiguous",
                "hay varias candidatas a unidad propia en conflicto y no se elige en silencio"
                    .to_owned(),
                Some("resuelve el conflicto de identidad en la zona de despliegue".to_owned()),
                None,
            );
        }
    };
    let Some(declarada) = servicio.image.as_deref() else {
        return VistaVersionPodpot::no_comprobable(
            "no_declared_image",
            "la propia no declara imagen en su Quadlet y no hay registro al que preguntar"
                .to_owned(),
            Some("declara Image= con la imagen de podpot en su Quadlet".to_owned()),
            Some(servicio),
        );
    };
    if es_local(declarada) {
        return VistaVersionPodpot::no_comprobable(
            "local_image",
            format!("la imagen declarada {declarada} es local y no hay registro al que preguntar"),
            Some("con una imagen construida en casa la versión se sigue a mano".to_owned()),
            Some(servicio),
        );
    }
    let referencia = match parsear_referencia(declarada) {
        Ok(referencia) => referencia,
        Err(error) => {
            return VistaVersionPodpot::no_comprobable(
                &error.code,
                error.message,
                error.remedy,
                Some(servicio),
            );
        }
    };
    let mut latest = referencia.clone();
    latest.tag = "latest".to_owned();
    latest.pinned_digest = None;
    let digest_disponible = match comprobador.digest_remoto(&latest, None).await {
        Ok(digest) => digest,
        Err(error) => {
            let remedy = if error.code == "image_not_found" {
                Some(
                    "si aún no hay release publicada es lo esperable hasta cruzar la puerta de release; revisa también el nombre y la etiqueta en el Quadlet"
                        .to_owned(),
                )
            } else {
                error.remedy
            };
            return VistaVersionPodpot::no_comprobable(
                &error.code,
                error.message,
                remedy,
                Some(servicio),
            );
        }
    };
    let actual = version_semantica(env!("CARGO_PKG_VERSION"));
    let (version_disponible, etiquetas_fallaron) = match comprobador.etiquetas(&latest, None).await
    {
        Ok(etiquetas) => {
            let mayor = etiquetas
                .iter()
                .filter_map(|etiqueta| version_semantica(etiqueta).map(|v| (v, etiqueta)))
                .filter(|(version, _)| actual.is_some_and(|actual| *version > actual))
                .max_by_key(|(version, _)| *version)
                .map(|(_, etiqueta)| etiqueta.strip_prefix('v').unwrap_or(etiqueta).to_owned());
            (mayor, false)
        }
        Err(_) => (None, true),
    };
    let digest_actual = servicio
        .podman
        .image_digest
        .clone()
        .map(|digest| digest_pelado(&digest))
        .or_else(|| referencia.pinned_digest.clone());
    let mut vista = VistaVersionPodpot {
        current_version: env!("CARGO_PKG_VERSION").to_owned(),
        status: String::new(),
        code: None,
        message: String::new(),
        remedy: None,
        service_id: Some(servicio.id.clone()),
        declared_image: Some(declarada.to_owned()),
        current_digest: digest_actual.clone(),
        available_digest: Some(digest_disponible.clone()),
        available_version: version_disponible.clone(),
        checked_at_ms: ahora_ms(),
    };
    let nota_etiquetas = if etiquetas_fallaron {
        " No se pudieron listar las etiquetas, así que la versión disponible queda sin nombrar."
    } else {
        ""
    };
    match digest_actual {
        None => {
            vista.status = "not_checkable".to_owned();
            vista.code = Some("current_digest_unknown".to_owned());
            vista.message = format!(
                "el registro da un digest para latest, pero no se conoce el digest de la imagen que corre y no se da veredicto.{nota_etiquetas}"
            );
            vista.remedy = Some(
                "con la propia en marcha y Podman respondiendo el digest se lee del inventario"
                    .to_owned(),
            );
        }
        Some(digest) if digest == digest_disponible => {
            vista.status = "up_to_date".to_owned();
            vista.message = format!(
                "podpot {} está al día: el digest de latest casa con el que corre.{nota_etiquetas}",
                vista.current_version
            );
        }
        Some(_) => {
            vista.status = "available".to_owned();
            vista.message = match &version_disponible {
                Some(version) => format!(
                    "hay versión nueva de podpot: {version}, y corres {}. Actualiza a mano con el procedimiento de la guía; el panel se cortará al reiniciar.{nota_etiquetas}",
                    vista.current_version
                ),
                None => format!(
                    "el digest de latest difiere del que corre, sin una versión semántica mayor que nombrar: puede ser una reconstrucción. Actualiza a mano con el procedimiento de la guía; el panel se cortará al reiniciar.{nota_etiquetas}"
                ),
            };
        }
    }
    vista
}

/// El cliente real de registro v2 sobre `reqwest`.
#[derive(Debug)]
pub struct ClienteRegistro {
    http: reqwest::Client,
}

impl Default for ClienteRegistro {
    fn default() -> Self {
        Self::new()
    }
}

impl ClienteRegistro {
    /// Cliente sin redirecciones automáticas: se siguen
    /// a mano para no mandar la autorización a otro host
    /// ni bajar a HTTP fuera de loopback.
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(PLAZO_FUENTE)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { http }
    }

    /// Una petición de manifiesto siguiendo redirecciones
    /// seguras y el flujo de token una sola vez.
    async fn manifiesto(
        &self,
        referencia: &ReferenciaRegistro,
        credencial: Option<&Credencial>,
    ) -> Result<String, ErrorComprobacion> {
        let esquema = if referencia.es_loopback() {
            "http"
        } else {
            "https"
        };
        let mut url = format!(
            "{esquema}://{}/v2/{}/manifests/{}",
            referencia.host_api(),
            referencia.repository,
            referencia.tag
        );
        let mut metodo_get = false;
        let mut token: Option<String> = None;
        let mut redirecciones = 0;
        loop {
            let mut peticion = if metodo_get {
                self.http.get(&url)
            } else {
                self.http.head(&url)
            }
            .header(reqwest::header::ACCEPT, ACCEPT_MANIFIESTO);
            // La autorización solo viaja al host del
            // registro o al que el token ya autorizó en la
            // misma petición: tras redirigir a otro host
            // no se reenvía.
            let mismo_host = mismo_host(&url, referencia.host_api());
            if mismo_host {
                if let Some(token) = &token {
                    peticion = peticion.bearer_auth(token);
                } else if let Some(credencial) = credencial {
                    peticion = peticion.basic_auth(&credencial.usuario, Some(&credencial.secreto));
                }
            }
            let respuesta = peticion.send().await.map_err(|error| {
                if error.is_timeout() {
                    ErrorComprobacion::nuevo(
                        "registry_timeout",
                        format!(
                            "el registro {} no contestó en {} segundos",
                            referencia.registry,
                            PLAZO_FUENTE.as_secs()
                        ),
                        Some("reintenta la comprobación cuando el registro responda".to_owned()),
                    )
                } else {
                    ErrorComprobacion::nuevo(
                        "registry_unavailable",
                        format!("no se pudo hablar con el registro {}", referencia.registry),
                        Some("revisa que el registro esté en pie y alcanzable".to_owned()),
                    )
                }
            })?;
            let estado = respuesta.status();
            if estado.is_redirection() {
                redirecciones += 1;
                if redirecciones > MAX_REDIRECCIONES {
                    return Err(ErrorComprobacion::nuevo(
                        "registry_redirect",
                        format!(
                            "el registro {} redirige demasiadas veces",
                            referencia.registry
                        ),
                        None,
                    ));
                }
                let destino = respuesta
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|valor| valor.to_str().ok())
                    .ok_or_else(|| {
                        ErrorComprobacion::nuevo(
                            "registry_redirect",
                            format!(
                                "el registro {} redirige sin destino utilizable",
                                referencia.registry
                            ),
                            None,
                        )
                    })?;
                let base = reqwest::Url::parse(&url).map_err(|_| {
                    ErrorComprobacion::nuevo(
                        "registry_redirect",
                        "la redirección del registro no se pudo resolver".to_owned(),
                        None,
                    )
                })?;
                let nueva = base.join(destino).map_err(|_| {
                    ErrorComprobacion::nuevo(
                        "registry_redirect",
                        "la redirección del registro no se pudo resolver".to_owned(),
                        None,
                    )
                })?;
                let destino_loopback = nueva
                    .host_str()
                    .is_some_and(|h| h == "localhost" || h.starts_with("127."));
                if nueva.scheme() != "https" && !destino_loopback {
                    return Err(ErrorComprobacion::nuevo(
                        "registry_redirect",
                        format!(
                            "el registro {} redirige a HTTP fuera de loopback y no se sigue",
                            referencia.registry
                        ),
                        Some("revisa la configuración del registro".to_owned()),
                    ));
                }
                url = nueva.to_string();
                continue;
            }
            if estado == reqwest::StatusCode::UNAUTHORIZED && token.is_none() {
                let desafio = respuesta
                    .headers()
                    .get(reqwest::header::WWW_AUTHENTICATE)
                    .and_then(|valor| valor.to_str().ok())
                    .map(str::to_owned);
                match desafio {
                    Some(desafio) => {
                        token = Some(self.token(&desafio, referencia, credencial).await?);
                        continue;
                    }
                    None => {
                        return Err(credencial_rechazada(referencia));
                    }
                }
            }
            if (estado == reqwest::StatusCode::METHOD_NOT_ALLOWED
                || estado == reqwest::StatusCode::NOT_IMPLEMENTED)
                && !metodo_get
            {
                metodo_get = true;
                continue;
            }
            if estado == reqwest::StatusCode::TOO_MANY_REQUESTS {
                let espera = respuesta
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|valor| valor.to_str().ok())
                    .and_then(|valor| valor.trim().parse::<u64>().ok());
                let mut error = ErrorComprobacion::nuevo(
                    "rate_limited",
                    format!(
                        "el registro {} limita el ritmo de comprobaciones{}",
                        referencia.registry,
                        espera
                            .map(|s| format!(" y pide esperar {s} segundos"))
                            .unwrap_or_default()
                    ),
                    Some(
                        "espera lo que pide el registro y vuelve a comprobar; no se reintenta solo"
                            .to_owned(),
                    ),
                );
                error.retry_after_secs = espera;
                return Err(error);
            }
            if estado == reqwest::StatusCode::NOT_FOUND {
                return Err(ErrorComprobacion::nuevo(
                    "image_not_found",
                    format!(
                        "el registro {} no conoce {}/{}:{}",
                        referencia.registry,
                        referencia.registry,
                        referencia.repository,
                        referencia.tag
                    ),
                    Some("revisa el nombre y la etiqueta en el Quadlet".to_owned()),
                ));
            }
            if estado == reqwest::StatusCode::UNAUTHORIZED
                || estado == reqwest::StatusCode::FORBIDDEN
            {
                return Err(credencial_rechazada(referencia));
            }
            if !estado.is_success() {
                return Err(ErrorComprobacion::nuevo(
                    if estado.is_server_error() {
                        "registry_unavailable"
                    } else {
                        "registry_error"
                    },
                    format!(
                        "el registro {} contestó {} al pedir el manifiesto",
                        referencia.registry,
                        estado.as_u16()
                    ),
                    Some("reintenta cuando el registro responda bien".to_owned()),
                ));
            }
            if let Some(digest) = respuesta
                .headers()
                .get("docker-content-digest")
                .and_then(|valor| valor.to_str().ok())
            {
                let digest = digest.trim().to_lowercase();
                if digest_valido(&digest) {
                    return Ok(digest);
                }
            }
            if !metodo_get {
                // Sin cabecera en HEAD no hay digest que
                // fiar: se cae a GET acotado y se calcula.
                metodo_get = true;
                continue;
            }
            let mut respuesta = respuesta;
            let mut cuerpo: Vec<u8> = Vec::new();
            while let Some(trozo) = respuesta.chunk().await.map_err(|_| {
                ErrorComprobacion::nuevo(
                    "registry_unavailable",
                    format!(
                        "el registro {} cortó el manifiesto a medias",
                        referencia.registry
                    ),
                    None,
                )
            })? {
                cuerpo.extend_from_slice(&trozo);
                if cuerpo.len() > TOPE_MANIFIESTO {
                    return Err(ErrorComprobacion::nuevo(
                        "registry_error",
                        format!(
                            "el manifiesto de {} supera el tope de lectura",
                            referencia.registry
                        ),
                        None,
                    ));
                }
            }
            let calculado = Sha256::digest(&cuerpo);
            return Ok(format!("sha256:{}", hex(&calculado)));
        }
    }

    /// El flujo de token del desafío Bearer.
    async fn token(
        &self,
        desafio: &str,
        referencia: &ReferenciaRegistro,
        credencial: Option<&Credencial>,
    ) -> Result<String, ErrorComprobacion> {
        let parametros = parametros_desafio(desafio);
        let Some(realm) = parametros.get("realm") else {
            return Err(credencial_rechazada(referencia));
        };
        let mut url = reqwest::Url::parse(realm).map_err(|_| credencial_rechazada(referencia))?;
        let destino_loopback = url
            .host_str()
            .is_some_and(|h| h == "localhost" || h.starts_with("127."));
        if url.scheme() != "https" && !destino_loopback {
            return Err(ErrorComprobacion::nuevo(
                "registry_redirect",
                "el registro pide el token por HTTP fuera de loopback y no se sigue".to_owned(),
                Some("revisa la configuración del registro".to_owned()),
            ));
        }
        {
            let mut query = url.query_pairs_mut();
            if let Some(service) = parametros.get("service") {
                query.append_pair("service", service);
            }
            let scope = parametros
                .get("scope")
                .cloned()
                .unwrap_or_else(|| format!("repository:{}:pull", referencia.repository));
            query.append_pair("scope", &scope);
        }
        let mut peticion = self.http.get(url);
        if let Some(credencial) = credencial {
            peticion = peticion.basic_auth(&credencial.usuario, Some(&credencial.secreto));
        }
        let respuesta = peticion.send().await.map_err(|_| {
            ErrorComprobacion::nuevo(
                "registry_unavailable",
                format!(
                    "no se pudo pedir el token al registro {}",
                    referencia.registry
                ),
                None,
            )
        })?;
        if !respuesta.status().is_success() {
            return Err(credencial_rechazada(referencia));
        }
        let cuerpo: serde_json::Value = respuesta.json().await.map_err(|_| {
            ErrorComprobacion::nuevo(
                "registry_error",
                format!("el registro {} dio un token ilegible", referencia.registry),
                None,
            )
        })?;
        cuerpo
            .get("token")
            .or_else(|| cuerpo.get("access_token"))
            .and_then(|valor| valor.as_str())
            .map(str::to_owned)
            .ok_or_else(|| credencial_rechazada(referencia))
    }
}

/// El destino `next` de una cabecera `Link`, si lo hay.
fn siguiente_enlace(enlace: &str) -> Option<String> {
    enlace.split(',').find_map(|parte| {
        let (destino, parametros) = parte.split_once(';')?;
        if !parametros.contains("rel=\"next\"") && !parametros.contains("rel=next") {
            return None;
        }
        let destino = destino.trim().strip_prefix('<')?.strip_suffix('>')?;
        Some(destino.to_owned())
    })
}

#[async_trait]
impl ComprobadorRegistro for ClienteRegistro {
    async fn digest_remoto(
        &self,
        referencia: &ReferenciaRegistro,
        credencial: Option<&Credencial>,
    ) -> Result<String, ErrorComprobacion> {
        self.manifiesto(referencia, credencial).await
    }

    async fn etiquetas(
        &self,
        referencia: &ReferenciaRegistro,
        credencial: Option<&Credencial>,
    ) -> Result<Vec<String>, ErrorComprobacion> {
        // Paginado con tope: un repositorio con miles de
        // etiquetas no cuelga la pulsación ni la memoria.
        const MAX_PAGINAS: usize = 10;
        let esquema = if referencia.es_loopback() {
            "http"
        } else {
            "https"
        };
        let mut url = format!(
            "{esquema}://{}/v2/{}/tags/list?n=100",
            referencia.host_api(),
            referencia.repository
        );
        let mut token: Option<String> = None;
        let mut etiquetas: Vec<String> = Vec::new();
        for _ in 0..MAX_PAGINAS {
            let mut redirecciones = 0;
            let (cuerpo, siguiente) = loop {
                let mut peticion = self.http.get(&url);
                if mismo_host(&url, referencia.host_api()) {
                    if let Some(token) = &token {
                        peticion = peticion.bearer_auth(token);
                    } else if let Some(credencial) = credencial {
                        peticion =
                            peticion.basic_auth(&credencial.usuario, Some(&credencial.secreto));
                    }
                }
                let respuesta = peticion.send().await.map_err(|error| {
                    if error.is_timeout() {
                        ErrorComprobacion::nuevo(
                            "registry_timeout",
                            format!(
                                "el registro {} no contestó en {} segundos",
                                referencia.registry,
                                PLAZO_FUENTE.as_secs()
                            ),
                            Some(
                                "reintenta la comprobación cuando el registro responda".to_owned(),
                            ),
                        )
                    } else {
                        ErrorComprobacion::nuevo(
                            "registry_unavailable",
                            format!("no se pudo hablar con el registro {}", referencia.registry),
                            Some("revisa que el registro esté en pie y alcanzable".to_owned()),
                        )
                    }
                })?;
                let estado = respuesta.status();
                if estado.is_redirection() {
                    redirecciones += 1;
                    if redirecciones > MAX_REDIRECCIONES {
                        return Err(ErrorComprobacion::nuevo(
                            "registry_redirect",
                            format!(
                                "el registro {} redirige demasiadas veces",
                                referencia.registry
                            ),
                            None,
                        ));
                    }
                    let destino = respuesta
                        .headers()
                        .get(reqwest::header::LOCATION)
                        .and_then(|valor| valor.to_str().ok())
                        .ok_or_else(|| {
                            ErrorComprobacion::nuevo(
                                "registry_redirect",
                                format!(
                                    "el registro {} redirige sin destino utilizable",
                                    referencia.registry
                                ),
                                None,
                            )
                        })?;
                    let base = reqwest::Url::parse(&url).map_err(|_| {
                        ErrorComprobacion::nuevo(
                            "registry_redirect",
                            "la redirección del registro no se pudo resolver".to_owned(),
                            None,
                        )
                    })?;
                    let nueva = base.join(destino).map_err(|_| {
                        ErrorComprobacion::nuevo(
                            "registry_redirect",
                            "la redirección del registro no se pudo resolver".to_owned(),
                            None,
                        )
                    })?;
                    let destino_loopback = nueva
                        .host_str()
                        .is_some_and(|h| h == "localhost" || h.starts_with("127."));
                    if nueva.scheme() != "https" && !destino_loopback {
                        return Err(ErrorComprobacion::nuevo(
                            "registry_redirect",
                            format!(
                                "el registro {} redirige a HTTP fuera de loopback y no se sigue",
                                referencia.registry
                            ),
                            Some("revisa la configuración del registro".to_owned()),
                        ));
                    }
                    url = nueva.to_string();
                    continue;
                }
                if estado == reqwest::StatusCode::UNAUTHORIZED && token.is_none() {
                    let desafio = respuesta
                        .headers()
                        .get(reqwest::header::WWW_AUTHENTICATE)
                        .and_then(|valor| valor.to_str().ok())
                        .map(str::to_owned);
                    match desafio {
                        Some(desafio) => {
                            token = Some(self.token(&desafio, referencia, credencial).await?);
                            continue;
                        }
                        None => return Err(credencial_rechazada(referencia)),
                    }
                }
                if estado == reqwest::StatusCode::TOO_MANY_REQUESTS {
                    let espera = respuesta
                        .headers()
                        .get(reqwest::header::RETRY_AFTER)
                        .and_then(|valor| valor.to_str().ok())
                        .and_then(|valor| valor.trim().parse::<u64>().ok());
                    let mut error = ErrorComprobacion::nuevo(
                        "rate_limited",
                        format!(
                            "el registro {} limita el ritmo de comprobaciones{}",
                            referencia.registry,
                            espera
                                .map(|s| format!(" y pide esperar {s} segundos"))
                                .unwrap_or_default()
                        ),
                        Some(
                            "espera lo que pide el registro y vuelve a comprobar; no se reintenta solo"
                                .to_owned(),
                        ),
                    );
                    error.retry_after_secs = espera;
                    return Err(error);
                }
                if estado == reqwest::StatusCode::NOT_FOUND {
                    return Err(ErrorComprobacion::nuevo(
                        "image_not_found",
                        format!(
                            "el registro {} no conoce {}/{}",
                            referencia.registry, referencia.registry, referencia.repository
                        ),
                        Some("revisa el nombre en el Quadlet".to_owned()),
                    ));
                }
                if estado == reqwest::StatusCode::UNAUTHORIZED
                    || estado == reqwest::StatusCode::FORBIDDEN
                {
                    return Err(credencial_rechazada(referencia));
                }
                if !estado.is_success() {
                    return Err(ErrorComprobacion::nuevo(
                        if estado.is_server_error() {
                            "registry_unavailable"
                        } else {
                            "registry_error"
                        },
                        format!(
                            "el registro {} contestó {} al listar etiquetas",
                            referencia.registry,
                            estado.as_u16()
                        ),
                        Some("reintenta cuando el registro responda bien".to_owned()),
                    ));
                }
                let siguiente = respuesta
                    .headers()
                    .get(reqwest::header::LINK)
                    .and_then(|valor| valor.to_str().ok())
                    .and_then(siguiente_enlace);
                let mut respuesta = respuesta;
                let mut cuerpo: Vec<u8> = Vec::new();
                while let Some(trozo) = respuesta.chunk().await.map_err(|_| {
                    ErrorComprobacion::nuevo(
                        "registry_unavailable",
                        format!(
                            "el registro {} cortó la lista de etiquetas a medias",
                            referencia.registry
                        ),
                        None,
                    )
                })? {
                    cuerpo.extend_from_slice(&trozo);
                    if cuerpo.len() > TOPE_MANIFIESTO {
                        return Err(ErrorComprobacion::nuevo(
                            "registry_error",
                            format!(
                                "la lista de etiquetas de {} supera el tope de lectura",
                                referencia.registry
                            ),
                            None,
                        ));
                    }
                }
                break (cuerpo, siguiente);
            };
            let valor: serde_json::Value = serde_json::from_slice(&cuerpo).map_err(|_| {
                ErrorComprobacion::nuevo(
                    "registry_error",
                    format!(
                        "el registro {} dio una lista de etiquetas ilegible",
                        referencia.registry
                    ),
                    None,
                )
            })?;
            if let Some(lista) = valor.get("tags").and_then(|tags| tags.as_array()) {
                etiquetas.extend(
                    lista
                        .iter()
                        .filter_map(|etiqueta| etiqueta.as_str().map(str::to_owned)),
                );
            }
            match siguiente {
                Some(destino) => {
                    let base = reqwest::Url::parse(&url).map_err(|_| {
                        ErrorComprobacion::nuevo(
                            "registry_redirect",
                            "la paginación del registro no se pudo resolver".to_owned(),
                            None,
                        )
                    })?;
                    let nueva = base.join(&destino).map_err(|_| {
                        ErrorComprobacion::nuevo(
                            "registry_redirect",
                            "la paginación del registro no se pudo resolver".to_owned(),
                            None,
                        )
                    })?;
                    let destino_loopback = nueva
                        .host_str()
                        .is_some_and(|h| h == "localhost" || h.starts_with("127."));
                    if nueva.scheme() != "https" && !destino_loopback {
                        return Err(ErrorComprobacion::nuevo(
                            "registry_redirect",
                            format!(
                                "el registro {} pagina a HTTP fuera de loopback y no se sigue",
                                referencia.registry
                            ),
                            Some("revisa la configuración del registro".to_owned()),
                        ));
                    }
                    url = nueva.to_string();
                }
                None => break,
            }
        }
        Ok(etiquetas)
    }
}

/// Si la URL sigue en el host y puerto del registro.
fn mismo_host(url: &str, host_api: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(url) else {
        return false;
    };
    let (host, puerto) = match host_api.rsplit_once(':') {
        Some((host, puerto)) if puerto.chars().all(|c| c.is_ascii_digit()) => {
            (host, puerto.parse::<u16>().ok())
        }
        _ => (host_api, None),
    };
    url.host_str() == Some(host) && url.port() == puerto
}

fn credencial_rechazada(referencia: &ReferenciaRegistro) -> ErrorComprobacion {
    ErrorComprobacion::nuevo(
        "credential_rejected",
        format!(
            "el registro {} rechazó la credencial o pide una que podpot no tiene",
            referencia.registry
        ),
        Some(
            "revisa el AuthFile= declarado o el archivo de autenticación del usuario montado"
                .to_owned(),
        ),
    )
}

/// Parámetros `clave="valor"` de un desafío Bearer.
fn parametros_desafio(desafio: &str) -> BTreeMap<String, String> {
    let mut parametros = BTreeMap::new();
    let resto = desafio.trim().strip_prefix("Bearer").unwrap_or(desafio);
    for parte in resto.split(',') {
        if let Some((clave, valor)) = parte.trim().split_once('=') {
            parametros.insert(
                clave.trim().to_lowercase(),
                valor.trim().trim_matches('"').to_owned(),
            );
        }
    }
    parametros
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// La credencial para un registro: `AuthFile=` declarado
/// primero, archivo del usuario montado después.
///
/// Declarado y no alcanzable es error dicho, no anónimo
/// fingido. Sin declarado y sin archivo, anónimo.
pub fn credencial_para(
    registro: &str,
    auth_files: &[Referencia],
    home: Option<&Path>,
    runtime: Option<&Path>,
) -> Result<Option<Credencial>, ErrorComprobacion> {
    let mut no_alcanzable: Option<ErrorComprobacion> = None;
    for referencia in auth_files {
        let ruta = referencia
            .real_path
            .as_deref()
            .or(referencia.file_path.as_deref());
        let alcanzable = referencia.resolution == "accessible" && ruta.is_some();
        if !alcanzable {
            let montaje = referencia
                .missing_mount
                .clone()
                .unwrap_or_else(|| format!("Volume={}:{}", referencia.value, referencia.value));
            no_alcanzable = Some(ErrorComprobacion::nuevo(
                "auth_file_unreachable",
                format!(
                    "el AuthFile= declarado ({}) no es alcanzable desde podpot",
                    referencia.value
                ),
                Some(format!(
                    "monta el archivo en el Quadlet de podpot ({montaje}) o declara un .image para su imagen"
                )),
            ));
            continue;
        }
        let ruta = Path::new(ruta.expect("alcanzable lleva ruta"));
        match leer_credencial(ruta, registro) {
            Ok(credencial) => return Ok(Some(credencial)),
            Err(error) if error.code == "credential_missing" => {
                no_alcanzable = Some(ErrorComprobacion::nuevo(
                    "credential_missing",
                    format!("el AuthFile= declarado no trae credencial para {registro}"),
                    Some("añade la credencial de ese registro al archivo declarado".to_owned()),
                ));
            }
            Err(error) => return Err(error),
        }
    }
    if let Some(error) = no_alcanzable {
        return Err(error);
    }
    for ruta in rutas_auth_usuario(home, runtime) {
        if ruta.exists() {
            match leer_credencial(&ruta, registro) {
                Ok(credencial) => return Ok(Some(credencial)),
                Err(error) if error.code == "credential_missing" => continue,
                Err(error) => return Err(error),
            }
        }
    }
    Ok(None)
}

/// Rutas conocidas del archivo de autenticación del usuario.
fn rutas_auth_usuario(home: Option<&Path>, runtime: Option<&Path>) -> Vec<PathBuf> {
    let mut rutas = Vec::new();
    if let Some(runtime) = runtime {
        rutas.push(runtime.join("containers/auth.json"));
    }
    if let Some(home) = home {
        rutas.push(home.join(".config/containers/auth.json"));
        rutas.push(home.join(".docker/config.json"));
    }
    rutas
}

/// Lee la credencial de un registro de un archivo `auths`.
fn leer_credencial(ruta: &Path, registro: &str) -> Result<Credencial, ErrorComprobacion> {
    let texto = std::fs::read_to_string(ruta).map_err(|_| {
        ErrorComprobacion::nuevo(
            "auth_file_unreachable",
            "el archivo de credenciales no se pudo leer desde podpot".to_owned(),
            Some(format!(
                "monta el archivo en el Quadlet de podpot (Volume={}:{})",
                ruta.display(),
                ruta.display()
            )),
        )
    })?;
    let valor: serde_json::Value = serde_json::from_str(&texto).map_err(|_| {
        ErrorComprobacion::nuevo(
            "credential_unreadable",
            "el archivo de credenciales no es JSON utilizable".to_owned(),
            Some("revisa el formato del archivo de autenticación".to_owned()),
        )
    })?;
    let auths = valor.get("auths").and_then(|a| a.as_object());
    let Some(auths) = auths else {
        return Err(ErrorComprobacion::nuevo(
            "credential_missing",
            format!("el archivo de credenciales no trae credencial para {registro}"),
            None,
        ));
    };
    let claves = [
        registro.to_owned(),
        format!("https://{registro}"),
        format!("https://{registro}/v1/"),
        "docker.io".to_owned(),
        "https://index.docker.io/v1/".to_owned(),
        "registry-1.docker.io".to_owned(),
    ];
    let entrada = claves
        .iter()
        .filter(|clave| {
            registro == clave.as_str()
                || clave.contains(registro)
                || (matches!(
                    registro,
                    "docker.io" | "index.docker.io" | "registry-1.docker.io"
                ) && clave.contains("docker.io"))
        })
        .find_map(|clave| auths.get(clave));
    let Some(entrada) = entrada else {
        return Err(ErrorComprobacion::nuevo(
            "credential_missing",
            format!("el archivo de credenciales no trae credencial para {registro}"),
            None,
        ));
    };
    if let Some(auth) = entrada.get("auth").and_then(|a| a.as_str()) {
        let decodificado = base64::engine::general_purpose::STANDARD
            .decode(auth.trim())
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok());
        if let Some((usuario, secreto)) = decodificado
            .as_deref()
            .and_then(|texto| texto.split_once(':'))
        {
            return Ok(Credencial {
                usuario: usuario.to_owned(),
                secreto: secreto.to_owned(),
            });
        }
    }
    let usuario = entrada.get("username").and_then(|u| u.as_str());
    let secreto = entrada.get("password").and_then(|p| p.as_str());
    match (usuario, secreto) {
        (Some(usuario), Some(secreto)) => Ok(Credencial {
            usuario: usuario.to_owned(),
            secreto: secreto.to_owned(),
        }),
        _ => Err(ErrorComprobacion::nuevo(
            "credential_unreadable",
            format!("la credencial de {registro} no lleva usuario y secreto utilizables"),
            Some("revisa el formato del archivo de autenticación".to_owned()),
        )),
    }
}

/// Ahora en milisegundos desde la época.
pub fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default()
}

/// Milisegundos de un día, para el plazo de protección.
pub const DIA_MS: i64 = 24 * 60 * 60 * 1000;

/// Hasta cuándo protege una anotación en limpieza.
///
/// Revertida manda su bloqueo ya puesto; sin revertir, el
/// plazo vigente de Ajustes desde la actualización anotada:
/// cambiar el plazo mueve lo no revertido y no reescribe
/// bloqueos ya puestos.
pub fn proteccion_hasta_ms(anotacion: &ImagenAnteriorGuardada, plazo_dias: u32) -> Option<i64> {
    if anotacion.previous_image_id.is_none()
        && anotacion.previous_image_digest.is_none()
        && anotacion.candidate_image_id.is_none()
        && anotacion.candidate_digest.is_none()
    {
        return None;
    }
    if anotacion.reverted
        && let Some(hasta) = anotacion.rollback_blocked_until_ms
    {
        return Some(hasta);
    }
    if anotacion.updated_at_ms <= 0 {
        return None;
    }
    Some(
        anotacion
            .updated_at_ms
            .saturating_add(i64::from(plazo_dias).saturating_mul(DIA_MS)),
    )
}

/// Si el bloqueo de la candidata revertida sigue vigente.
pub fn bloqueo_vigente(anotacion: &ImagenAnteriorGuardada, ahora: i64) -> bool {
    anotacion.reverted
        && anotacion
            .rollback_blocked_until_ms
            .is_some_and(|hasta| hasta > ahora)
}

/// Si la anotación sigue protegiendo en limpieza.
pub fn proteccion_vigente(anotacion: &ImagenAnteriorGuardada, plazo_dias: u32, ahora: i64) -> bool {
    proteccion_hasta_ms(anotacion, plazo_dias).is_some_and(|hasta| hasta > ahora)
}

/// Si la imagen anotada sigue en el inventario, por
/// identificador o por digest de repositorio.
pub fn imagen_en_disco(
    inventario: &Inventario,
    id: Option<&str>,
    digest: Option<&str>,
    repo_digests: &[String],
) -> Option<String> {
    if let Some(id) = id
        && inventario.imagenes.iter().any(|imagen| imagen.id == id)
    {
        return Some(id.to_owned());
    }
    inventario
        .imagenes
        .iter()
        .find(|imagen| {
            imagen.digests.iter().any(|conocido| {
                repo_digests.iter().any(|buscado| buscado == conocido)
                    || digest.is_some_and(|buscado| {
                        conocido == buscado
                            || conocido
                                .rsplit_once('@')
                                .is_some_and(|(_, valor)| valor == buscado)
                    })
            })
        })
        .map(|imagen| imagen.id.clone())
}

/// Las anotaciones de anterior guardadas en el estado.
pub fn anteriores_guardadas(estado: &EstadoActualizaciones) -> Vec<ImagenAnteriorGuardada> {
    let tabla = estado.tabla();
    let mut anteriores: Vec<ImagenAnteriorGuardada> = tabla
        .get("updates")
        .and_then(|valor| valor.as_table())
        .map(|actualizaciones| {
            actualizaciones
                .values()
                .filter_map(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
                .filter(|anterior| {
                    anterior.previous_image_id.is_some() || anterior.previous_image_digest.is_some()
                })
                .collect()
        })
        .unwrap_or_default();
    anteriores.sort_by(|a, b| a.service_id.cmp(&b.service_id));
    anteriores
}

/// Todas las anotaciones por servicio, incluidas las que
/// solo guardan digest avisado o bloqueo de revertida.
pub fn anotaciones(estado: &EstadoActualizaciones) -> BTreeMap<String, ImagenAnteriorGuardada> {
    let tabla = estado.tabla();
    tabla
        .get("updates")
        .and_then(|valor| valor.as_table())
        .map(|actualizaciones| {
            actualizaciones
                .iter()
                .filter_map(|(id, valor)| {
                    valor
                        .clone()
                        .try_into::<ImagenAnteriorGuardada>()
                        .ok()
                        .map(|anotacion| (id.clone(), anotacion))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Lee la vista anotada del estado persistente.
pub fn vista_anotada(estado: &EstadoActualizaciones) -> VistaComprobacion {
    let tabla = estado.tabla();
    let last_check = tabla
        .get("last_check")
        .and_then(|valor| valor.clone().try_into::<UltimaComprobacion>().ok());
    let previous_images = anteriores_guardadas(estado);
    let con_anterior: std::collections::BTreeSet<&str> = previous_images
        .iter()
        .map(|anterior| anterior.service_id.as_str())
        .collect();
    let mut services: Vec<ResultadoServicio> = tabla
        .get("services")
        .and_then(|valor| valor.as_table())
        .map(|servicios| {
            servicios
                .values()
                .filter_map(|valor| valor.clone().try_into::<ResultadoServicio>().ok())
                .collect()
        })
        .unwrap_or_default();
    for servicio in &mut services {
        servicio.previous_image_saved = con_anterior.contains(servicio.service_id.as_str());
    }
    services.sort_by(|a, b| a.service_id.cmp(&b.service_id));
    VistaComprobacion {
        last_check,
        services,
        previous_images,
        periodic: None,
    }
}

/// Anota la comprobación en el estado, conservando lo
/// demás. Devuelve la última con si se pudo anotar.
pub fn anotar(
    estado: &EstadoActualizaciones,
    origen: &str,
    resultados: &[ResultadoServicio],
    checked_at_ms: i64,
) -> UltimaComprobacion {
    anotar_con_omitidos(estado, origen, resultados, &[], checked_at_ms)
}

/// Como [`anotar`], con los omitidos por el temporizador
/// nativo dichos en la última: no se fingen comprobados
/// y su resultado anterior queda como estaba.
pub fn anotar_con_omitidos(
    estado: &EstadoActualizaciones,
    origen: &str,
    resultados: &[ResultadoServicio],
    omitidos: &[String],
    checked_at_ms: i64,
) -> UltimaComprobacion {
    let mut ultima = UltimaComprobacion {
        checked_at_ms,
        origin: origen.to_owned(),
        available: resultados
            .iter()
            .filter(|r| r.status == "available")
            .count(),
        up_to_date: resultados
            .iter()
            .filter(|r| r.status == "up_to_date")
            .count(),
        not_checkable: resultados
            .iter()
            .filter(|r| r.status == "not_checkable")
            .count(),
        annotated: true,
        annotation_error: None,
        missing_mount: None,
        skipped: omitidos.len(),
        skipped_services: omitidos.to_vec(),
    };
    let resultados: Vec<ResultadoServicio> = resultados.to_vec();
    let ultima_para_guardar = ultima.clone();
    let guardado = estado.mutar(|tabla| {
        let mut servicios = tabla
            .get("services")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        for resultado in &resultados {
            if let Ok(valor) = toml::Value::try_from(resultado) {
                servicios.insert(resultado.service_id.clone(), valor);
            }
        }
        tabla.insert("services".to_owned(), toml::Value::Table(servicios));
        if let Ok(valor) = toml::Value::try_from(&ultima_para_guardar) {
            tabla.insert("last_check".to_owned(), valor);
        }
    });
    if let Err(error) = guardado {
        ultima.annotated = false;
        match error {
            AjustesError::SoloLectura(degradado) => {
                ultima.annotation_error = Some(degradado.reason);
                ultima.missing_mount = Some(degradado.missing_mount);
            }
            AjustesError::Conflicto => {
                ultima.annotation_error =
                    Some("el estado cambió fuera mientras se comprobaba y no se pisó".to_owned());
            }
            otro => {
                ultima.annotation_error = Some(format!("no se pudo anotar el resultado: {otro}"));
            }
        }
    }
    ultima
}

/// Anota anterior y candidata antes de descargar o
/// reiniciar. Sin poder anotar, quien llama no descarga.
pub fn anotar_actualizacion(
    estado: &EstadoActualizaciones,
    anotaciones_nuevas: &[ImagenAnteriorGuardada],
) -> Result<(), AjustesError> {
    let nuevas: Vec<ImagenAnteriorGuardada> = anotaciones_nuevas.to_vec();
    estado.mutar(|tabla| {
        let mut actualizaciones = tabla
            .get("updates")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        for nueva in &nuevas {
            // El digest avisado sobrevive. La revertida solo
            // sobrevive a una descarga de ficha `.image`, que
            // no aplica nada; una actualización de tarjeta o
            // global —confirmada expresamente si había
            // bloqueo— la sustituye por la anotación nueva.
            let mut fusionada = nueva.clone();
            fusionada.protection_until_ms = None;
            if let Some(previa) = actualizaciones
                .get(&nueva.service_id)
                .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
            {
                if fusionada.notified_digest.is_none() {
                    fusionada.notified_digest = previa.notified_digest;
                }
                if nueva.origin == "entity" {
                    fusionada.observation_status = previa.observation_status.clone();
                    fusionada.observation_started_at_ms = previa.observation_started_at_ms;
                    fusionada.observation_until_ms = previa.observation_until_ms;
                    fusionada.observation_signal = previa.observation_signal.clone();
                    fusionada.observation_message = previa.observation_message.clone();
                    fusionada.observation_origin = previa.observation_origin.clone();
                    fusionada.observation_container_id = previa.observation_container_id.clone();
                    fusionada.observation_restart_count = previa.observation_restart_count;
                }
                if nueva.origin == "entity" && previa.reverted {
                    fusionada.reverted = true;
                    fusionada.reverted_at_ms = previa.reverted_at_ms;
                    fusionada.rollback_blocked_until_ms = previa.rollback_blocked_until_ms;
                }
            }
            if let Ok(valor) = toml::Value::try_from(&fusionada) {
                actualizaciones.insert(nueva.service_id.clone(), valor);
            }
        }
        tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
    })
}

/// Completa la candidata con lo resuelto tras descargar.
pub fn completar_candidatas(
    estado: &EstadoActualizaciones,
    candidatas: &[(String, Option<String>, Option<String>)],
) {
    let candidatas: Vec<(String, Option<String>, Option<String>)> = candidatas.to_vec();
    let _ = estado.mutar(|tabla| {
        let mut actualizaciones = tabla
            .get("updates")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        for (servicio, identificador, digest) in &candidatas {
            if let Some(mut anotacion) = actualizaciones
                .get(servicio)
                .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
            {
                if identificador.is_some() {
                    anotacion.candidate_image_id = identificador.clone();
                }
                if digest.is_some() {
                    anotacion.candidate_digest = digest.clone();
                }
                if let Ok(valor) = toml::Value::try_from(&anotacion) {
                    actualizaciones.insert(servicio.clone(), valor);
                }
            }
        }
        tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
    });
}

/// Marca revertidos los servicios tras reetiquetar la
/// anterior: bloqueo de la candidata durante el plazo.
pub fn marcar_revertidas(
    estado: &EstadoActualizaciones,
    servicios: &[String],
    ahora: i64,
    plazo_dias: u32,
) -> Result<(), AjustesError> {
    let servicios: Vec<String> = servicios.to_vec();
    estado.mutar(|tabla| {
        let mut actualizaciones = tabla
            .get("updates")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        for servicio in &servicios {
            if let Some(mut anotacion) = actualizaciones
                .get(servicio)
                .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
            {
                anotacion.reverted = true;
                anotacion.reverted_at_ms = Some(ahora);
                anotacion.rollback_blocked_until_ms =
                    Some(ahora.saturating_add(i64::from(plazo_dias).saturating_mul(DIA_MS)));
                anotacion.protection_until_ms = None;
                if anotacion.observation_status.as_deref() == Some("watching") {
                    anotacion.observation_status = Some("reverted".to_owned());
                    anotacion.observation_message =
                        Some("observación cerrada por la vuelta atrás".to_owned());
                }
                if let Ok(valor) = toml::Value::try_from(&anotacion) {
                    actualizaciones.insert(servicio.clone(), valor);
                }
            }
        }
        tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
    })
}

/// Descarta la vuelta atrás: limpia anterior, candidata,
/// revertida y bloqueo, conservando el digest avisado.
pub fn descartar_vuelta_atras(
    estado: &EstadoActualizaciones,
    servicios: &[String],
) -> Result<(), AjustesError> {
    let servicios: Vec<String> = servicios.to_vec();
    estado.mutar(|tabla| {
        let mut actualizaciones = tabla
            .get("updates")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        for servicio in &servicios {
            if let Some(mut anotacion) = actualizaciones
                .get(servicio)
                .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
            {
                anotacion.previous_image_id = None;
                anotacion.previous_image_digest = None;
                anotacion.previous_repo_digests.clear();
                anotacion.candidate_image_id = None;
                anotacion.candidate_digest = None;
                anotacion.reverted = false;
                anotacion.reverted_at_ms = None;
                anotacion.rollback_blocked_until_ms = None;
                anotacion.protection_until_ms = None;
                anotacion.observation_status = None;
                anotacion.observation_started_at_ms = None;
                anotacion.observation_until_ms = None;
                anotacion.observation_signal = None;
                anotacion.observation_message = None;
                anotacion.observation_origin = None;
                anotacion.observation_container_id = None;
                anotacion.observation_restart_count = None;
                if let Ok(valor) = toml::Value::try_from(&anotacion) {
                    actualizaciones.insert(servicio.clone(), valor);
                }
            }
        }
        tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
    })
}

/// Guarda el digest ya avisado por webhook de un servicio.
pub fn marcar_digest_avisado(estado: &EstadoActualizaciones, servicio: &str, digest: &str) {
    let servicio = servicio.to_owned();
    let digest = digest.to_owned();
    let _ = estado.mutar(|tabla| {
        let mut actualizaciones = tabla
            .get("updates")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        let mut anotacion = actualizaciones
            .get(&servicio)
            .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
            .unwrap_or(ImagenAnteriorGuardada {
                service_id: servicio.clone(),
                service_name: String::new(),
                card_id: String::new(),
                card_name: String::new(),
                unit: String::new(),
                declared_image: None,
                previous_image_id: None,
                previous_image_digest: None,
                previous_repo_digests: Vec::new(),
                candidate_image_id: None,
                candidate_digest: None,
                updated_at_ms: 0,
                origin: String::new(),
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
            });
        anotacion.notified_digest = Some(digest);
        if let Ok(valor) = toml::Value::try_from(&anotacion) {
            actualizaciones.insert(servicio, valor);
        }
        tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
    });
}

/// Una observación a armar sobre una anotación vigente.
#[derive(Debug, Clone)]
pub struct ObservacionNueva {
    /// Archivo del servicio.
    pub service_id: String,
    /// Inicio de la ventana.
    pub started_at_ms: i64,
    /// Fin de la ventana.
    pub until_ms: i64,
    /// Origen: `podpot` o `native_timer`.
    pub origin: String,
    /// Contenedor observado, si se conoce.
    pub container_id: Option<String>,
    /// Contador de reinicios base, si se leyó.
    pub restart_count: Option<i64>,
    /// Candidata observada, si cambió por el nativo.
    pub candidate_image_id: Option<String>,
    /// Anterior rotada al armar por el nativo: la que
    /// corría antes del cambio observado.
    pub previous_image_id: Option<String>,
    /// Digest de la anterior rotada, si se conoce.
    pub previous_image_digest: Option<String>,
}

/// Arma observaciones solo sobre anotaciones con anterior
/// conocida y sin revertir. Devuelve las armadas.
pub fn armar_observaciones(
    estado: &EstadoActualizaciones,
    nuevas: &[ObservacionNueva],
) -> Vec<String> {
    let nuevas: Vec<ObservacionNueva> = nuevas.to_vec();
    estado
        .mutar(|tabla| {
            let mut actualizaciones = tabla
                .get("updates")
                .and_then(|valor| valor.as_table().cloned())
                .unwrap_or_default();
            let mut armadas = Vec::new();
            for nueva in &nuevas {
                if let Some(mut anotacion) = actualizaciones
                    .get(&nueva.service_id)
                    .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
                    && !anotacion.reverted
                    && (anotacion.previous_image_id.is_some()
                        || anotacion.previous_image_digest.is_some())
                {
                    anotacion.observation_status = Some("watching".to_owned());
                    anotacion.observation_started_at_ms = Some(nueva.started_at_ms);
                    anotacion.observation_until_ms = Some(nueva.until_ms);
                    anotacion.observation_signal = None;
                    anotacion.observation_message = Some(
                        "en observación tras actualizar: si la imagen nueva rompe el servicio dentro de la ventana, podpot volverá atrás solo"
                            .to_owned(),
                    );
                    anotacion.observation_origin = Some(nueva.origin.clone());
                    anotacion.observation_container_id = nueva.container_id.clone();
                    anotacion.observation_restart_count = nueva.restart_count;
                    if nueva.candidate_image_id.is_some() {
                        anotacion.candidate_image_id = nueva.candidate_image_id.clone();
                    }
                    if nueva.previous_image_id.is_some() {
                        anotacion.previous_image_id = nueva.previous_image_id.clone();
                        anotacion.previous_image_digest = nueva.previous_image_digest.clone();
                        anotacion.previous_repo_digests = nueva
                            .previous_image_digest
                            .clone()
                            .into_iter()
                            .collect();
                        anotacion.updated_at_ms = nueva.started_at_ms;
                        anotacion.candidate_digest = None;
                        anotacion.notified_digest = None;
                    }
                    if let Ok(valor) = toml::Value::try_from(&anotacion) {
                        actualizaciones.insert(nueva.service_id.clone(), valor);
                        armadas.push(nueva.service_id.clone());
                    }
                }
            }
            tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
            armadas
        })
        .unwrap_or_default()
}

/// Fija contenedor y contador base si el armado no los
/// pudo leer: la primera lectura acotada los deja puestos
/// sin reescribir la ventana.
pub fn fijar_base_observacion(
    estado: &EstadoActualizaciones,
    servicio: &str,
    container_id: Option<String>,
    restart_count: Option<i64>,
) {
    let vigente = anotaciones(estado).get(servicio).is_some_and(|a| {
        a.observation_status.as_deref() == Some("watching") && a.observation_restart_count.is_none()
    });
    if !vigente {
        return;
    }
    let servicio = servicio.to_owned();
    let _ = estado.mutar(|tabla| {
        let mut actualizaciones = tabla
            .get("updates")
            .and_then(|valor| valor.as_table().cloned())
            .unwrap_or_default();
        if let Some(mut anotacion) = actualizaciones
            .get(&servicio)
            .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
        {
            anotacion.observation_container_id = container_id;
            anotacion.observation_restart_count = restart_count;
            if let Ok(valor) = toml::Value::try_from(&anotacion) {
                actualizaciones.insert(servicio, valor);
            }
        }
        tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
    });
}

/// Cancela observaciones vigentes a mano. Devuelve las
/// canceladas de verdad.
pub fn cancelar_observaciones(
    estado: &EstadoActualizaciones,
    servicios: &[String],
    ahora: i64,
) -> Vec<String> {
    cerrar_observaciones(
        estado,
        servicios,
        ahora,
        "cancelled",
        Some("manual"),
        "observación cancelada a mano: parar o reiniciar durante la ventana deja la vuelta atrás en manos de la persona",
        true,
    )
}

/// Cierra observaciones con estado, señal y mensaje.
/// Con `solo_vigentes`, solo toca las que siguen en ventana.
pub fn cerrar_observaciones(
    estado: &EstadoActualizaciones,
    servicios: &[String],
    ahora: i64,
    status: &str,
    signal: Option<&str>,
    message: &str,
    solo_vigentes: bool,
) -> Vec<String> {
    let servicios: Vec<String> = servicios.to_vec();
    let status = status.to_owned();
    let signal = signal.map(str::to_owned);
    let message = message.to_owned();
    estado
        .mutar(|tabla| {
            let mut actualizaciones = tabla
                .get("updates")
                .and_then(|valor| valor.as_table().cloned())
                .unwrap_or_default();
            let mut cerradas = Vec::new();
            for servicio in &servicios {
                if let Some(mut anotacion) = actualizaciones
                    .get(servicio)
                    .and_then(|valor| valor.clone().try_into::<ImagenAnteriorGuardada>().ok())
                    && (anotacion.observation_status.as_deref() == Some("watching")
                        || (!solo_vigentes
                            && anotacion.observation_status.as_deref() == Some("reverted")))
                    && (!solo_vigentes
                        || anotacion
                            .observation_until_ms
                            .is_some_and(|hasta| hasta > ahora))
                {
                    anotacion.observation_status = Some(status.clone());
                    anotacion.observation_signal = signal.clone();
                    anotacion.observation_message = Some(message.clone());
                    if let Ok(valor) = toml::Value::try_from(&anotacion) {
                        actualizaciones.insert(servicio.clone(), valor);
                        cerradas.push(servicio.clone());
                    }
                }
            }
            tabla.insert("updates".to_owned(), toml::Value::Table(actualizaciones));
            cerradas
        })
        .unwrap_or_default()
}

/// Si una anotación está en observación vigente.
pub fn observacion_vigente(anotacion: &ImagenAnteriorGuardada, ahora: i64) -> bool {
    anotacion.observation_status.as_deref() == Some("watching")
        && anotacion
            .observation_until_ms
            .is_some_and(|hasta| hasta > ahora)
}

/// Observaciones vigentes anotadas, ordenadas.
pub fn observaciones_vigentes(
    estado: &EstadoActualizaciones,
    ahora: i64,
) -> Vec<ImagenAnteriorGuardada> {
    anotaciones(estado)
        .into_values()
        .filter(|anotacion| observacion_vigente(anotacion, ahora))
        .collect()
}

/// Próximo fin de ventana entre las vigentes, si lo hay.
pub fn proximo_fin_observacion(estado: &EstadoActualizaciones, ahora: i64) -> Option<i64> {
    observaciones_vigentes(estado, ahora)
        .iter()
        .filter_map(|anotacion| anotacion.observation_until_ms)
        .min()
}

/// Aplica las marcas vigentes a la instantánea: disponible,
/// revertida y estado de vuelta atrás por servicio.
///
/// Disponible vigente es misma imagen declarada y digest del
/// contenedor sin cambiar desde la comprobación. Una
/// candidata revertida con bloqueo vigente nunca se marca
/// disponible. La vuelta atrás se ofrece solo con anterior
/// anotada, protección sin caducar y anterior en disco;
/// cada negativa lleva su motivo.
pub fn aplicar_marcas(
    foto: &mut InstantaneaModelo,
    estado: &EstadoActualizaciones,
    inventario: Option<&Inventario>,
    plazo_dias: u32,
    ahora: i64,
) {
    let vista = vista_anotada(estado);
    let por_servicio: BTreeMap<&str, &ResultadoServicio> = vista
        .services
        .iter()
        .map(|r| (r.service_id.as_str(), r))
        .collect();
    let anotadas = anotaciones(estado);
    let ilegible = estado.ilegible();
    for servicio in &mut foto.services {
        let anotacion = anotadas.get(&servicio.id);
        let bloqueada = anotacion.is_some_and(|a| bloqueo_vigente(a, ahora));
        servicio.update_reverted = bloqueada;
        servicio.update_available = !bloqueada
            && por_servicio
                .get(servicio.id.as_str())
                .is_some_and(|resultado| marca_vigente(resultado, servicio));
        servicio.rollback = if ilegible {
            EstadoVueltaAtras {
                status: "state_unreadable".to_owned(),
                message: Some(
                    "el estado de actualizaciones no se pudo leer: no se ofrece vuelta atrás a ciegas"
                        .to_owned(),
                ),
                ..EstadoVueltaAtras::default()
            }
        } else if let Some(anotacion) = anotacion {
            estado_vuelta_atras(anotacion, servicio, inventario, plazo_dias, ahora)
        } else if matches!(
            servicio.auto_update_policy.effective.as_deref(),
            Some("registry") | Some("local")
        ) {
            EstadoVueltaAtras {
                status: "none".to_owned(),
                message: Some(
                    "no hay imagen anterior guardada: si el temporizador nativo actualiza este servicio, podpot no podrá volver atrás solo"
                        .to_owned(),
                ),
                ..EstadoVueltaAtras::default()
            }
        } else {
            EstadoVueltaAtras::default()
        };
        servicio.observation = anotacion
            .map(|anotacion| estado_observacion(anotacion, ahora))
            .unwrap_or_default();
    }
    for tarjeta in &mut foto.cards {
        tarjeta.update_available_services = foto
            .services
            .iter()
            .filter(|s| s.card_id == tarjeta.id && s.update_available)
            .map(|s| s.id.clone())
            .collect();
        tarjeta.reverted_services = foto
            .services
            .iter()
            .filter(|s| s.card_id == tarjeta.id && s.update_reverted)
            .map(|s| s.id.clone())
            .collect();
        tarjeta.observed_services = foto
            .services
            .iter()
            .filter(|s| s.card_id == tarjeta.id && s.observation.status == "watching")
            .map(|s| s.id.clone())
            .collect();
    }
}

/// El estado de observación de una anotación.
fn estado_observacion(anotacion: &ImagenAnteriorGuardada, ahora: i64) -> EstadoObservacion {
    let Some(status) = anotacion.observation_status.clone() else {
        return EstadoObservacion::default();
    };
    let (status, message) = if status == "watching"
        && !anotacion
            .observation_until_ms
            .is_some_and(|hasta| hasta > ahora)
    {
        (
            "expired".to_owned(),
            Some(
                "la ventana de observación cerró sin señal de fallo: la vuelta atrás manual sigue disponible durante el plazo"
                    .to_owned(),
            ),
        )
    } else {
        (status, anotacion.observation_message.clone())
    };
    EstadoObservacion {
        status,
        message,
        started_at_ms: anotacion.observation_started_at_ms,
        until_ms: anotacion.observation_until_ms,
        signal: anotacion.observation_signal.clone(),
        origin: anotacion.observation_origin.clone(),
    }
}

/// El estado de vuelta atrás de una anotación concreta.
fn estado_vuelta_atras(
    anotacion: &ImagenAnteriorGuardada,
    servicio: &Servicio,
    inventario: Option<&Inventario>,
    plazo_dias: u32,
    ahora: i64,
) -> EstadoVueltaAtras {
    let proteccion = proteccion_hasta_ms(anotacion, plazo_dias);
    let base = EstadoVueltaAtras {
        previous_image_id: anotacion.previous_image_id.clone(),
        candidate_image_id: anotacion.candidate_image_id.clone(),
        candidate_digest: anotacion.candidate_digest.clone(),
        blocked_until_ms: anotacion.rollback_blocked_until_ms,
        protection_until_ms: proteccion,
        ..EstadoVueltaAtras::default()
    };
    if anotacion.previous_image_id.is_none() && anotacion.previous_image_digest.is_none() {
        return EstadoVueltaAtras {
            status: "none".to_owned(),
            message: Some(
                "no hay imagen anterior anotada de una actualización por podpot".to_owned(),
            ),
            ..base
        };
    }
    if anotacion.declared_image.is_some() && anotacion.declared_image != servicio.image {
        return EstadoVueltaAtras {
            status: "none".to_owned(),
            message: Some(
                "la imagen declarada cambió desde la actualización anotada: la vuelta atrás ya no casa"
                    .to_owned(),
            ),
            ..base
        };
    }
    if bloqueo_vigente(anotacion, ahora) {
        return EstadoVueltaAtras {
            status: "reverted".to_owned(),
            message: Some(
                "actualización revertida: la candidata queda bloqueada hasta que caduque el plazo o se descarte la vuelta atrás"
                    .to_owned(),
            ),
            ..base
        };
    }
    if !proteccion_vigente(anotacion, plazo_dias, ahora) {
        return EstadoVueltaAtras {
            status: "expired".to_owned(),
            message: Some(
                "el plazo de vuelta atrás caducó: la anterior ya no se protege en limpieza"
                    .to_owned(),
            ),
            protection_until_ms: None,
            ..base
        };
    }
    let Some(inventario) = inventario else {
        return EstadoVueltaAtras {
            status: "podman_unavailable".to_owned(),
            message: Some(
                "Podman no respondió: no se puede confirmar que la imagen anterior siga en disco"
                    .to_owned(),
            ),
            ..base
        };
    };
    if imagen_en_disco(
        inventario,
        anotacion.previous_image_id.as_deref(),
        anotacion.previous_image_digest.as_deref(),
        &anotacion.previous_repo_digests,
    )
    .is_none()
    {
        return EstadoVueltaAtras {
            status: "previous_missing".to_owned(),
            message: Some(
                "la imagen anterior anotada ya no está en disco: no hay vuelta atrás posible"
                    .to_owned(),
            ),
            ..base
        };
    }
    EstadoVueltaAtras {
        status: "available".to_owned(),
        message: Some("la imagen anterior sigue en disco y protegida en limpieza".to_owned()),
        ..base
    }
}

fn marca_vigente(resultado: &ResultadoServicio, servicio: &Servicio) -> bool {
    if resultado.status != "available" {
        return false;
    }
    if resultado.declared_image != servicio.image {
        return false;
    }
    match (
        resultado.current_image_digest.as_deref(),
        servicio.podman.image_digest.as_deref(),
    ) {
        (Some(antes), Some(ahora)) => antes == ahora,
        _ => true,
    }
}

/// Una fuente deduplicada por comprobar.
struct Fuente {
    id: String,
    kind: String,
    image: Option<String>,
    resource_id: Option<String>,
    servicios: Vec<usize>,
}

/// Lo que la fuente dio, antes de atribuirlo por servicio.
struct SalidaFuente {
    remote_digest: Option<String>,
    error: Option<ErrorComprobacion>,
    referencia: Option<ReferenciaRegistro>,
}

/// A qué servicios alcanza una comprobación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlcanceComprobacion {
    /// Todos: manual y periódica sin coordinación.
    Todos,
    /// Solo política efectiva: la en seco del nativo.
    SoloEfectivas,
    /// Sin política efectiva: la periódica coordinada
    /// la noche del temporizador nativo.
    SinEfectivas,
}

fn efectiva(servicio: &Servicio) -> bool {
    matches!(
        servicio.auto_update_policy.effective.as_deref(),
        Some("registry") | Some("local")
    )
}

/// Si el alcance incluye al servicio.
pub fn alcance_incluye(alcance: AlcanceComprobacion, servicio: &Servicio) -> bool {
    match alcance {
        AlcanceComprobacion::Todos => true,
        AlcanceComprobacion::SoloEfectivas => efectiva(servicio),
        AlcanceComprobacion::SinEfectivas => !efectiva(servicio),
    }
}

/// Comprueba los servicios pedidos sin descargar nada,
/// con el mismo motor para manual, en seco y periódica.
#[allow(clippy::too_many_arguments)]
pub async fn comprobar(
    foto: &InstantaneaModelo,
    inventario: Option<&Inventario>,
    comprobador: &dyn ComprobadorRegistro,
    home: Option<&Path>,
    runtime: Option<&Path>,
    alcance: AlcanceComprobacion,
    checked_at_ms: i64,
    anotadas: &BTreeMap<String, ImagenAnteriorGuardada>,
) -> Vec<ResultadoServicio> {
    let elegidos: Vec<&Servicio> = foto
        .services
        .iter()
        .filter(|servicio| alcance_incluye(alcance, servicio))
        .collect();

    // Fuentes deduplicadas como en Update.
    let mut fuentes: Vec<Fuente> = Vec::new();
    let mut fuente_de: Vec<usize> = Vec::new();
    for (indice, servicio) in elegidos.iter().enumerate() {
        let (kind, id, image, recurso) = crate::api::update::fuente_de_servicio(foto, servicio);
        // Deduplicar no es resolver: la clave de Update
        // canoniza el nombre corto a Docker Hub para
        // descargar, pero comprobar no asume registro.
        // Solo se deduplica entre referencias cualificadas
        // que parsean a la misma clave.
        let id = if kind == "registry" {
            match image.as_deref().map(parsear_referencia) {
                Some(Ok(referencia)) => format!("registry:{}", referencia.clave()),
                _ => format!("registry:{}", image.as_deref().unwrap_or_default()),
            }
        } else {
            id
        };
        let posicion = match fuentes.iter().position(|f| f.id == id) {
            Some(posicion) => posicion,
            None => {
                fuentes.push(Fuente {
                    id,
                    kind,
                    image,
                    resource_id: recurso.map(|r| r.id.clone()),
                    servicios: Vec::new(),
                });
                fuentes.len() - 1
            }
        };
        fuentes[posicion].servicios.push(indice);
        fuente_de.push(posicion);
    }

    // Registro por fuente, con concurrencia acotada y
    // serialización por registro.
    let semaforo = Arc::new(Semaphore::new(CONCURRENCIA));
    let por_registro: Arc<Mutex<HashMap<String, Arc<Mutex<()>>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let mut tareas = Vec::new();
    for (indice, fuente) in fuentes.iter().enumerate() {
        let necesita_registro = fuente.kind == "registry" || fuente.kind == "image";
        if !necesita_registro {
            continue;
        }
        let imagen = fuente.image.clone().unwrap_or_default();
        let auth_files: Vec<Referencia> = auth_files_de(foto, fuente, &elegidos);
        let home = home.map(Path::to_path_buf);
        let runtime = runtime.map(Path::to_path_buf);
        let semaforo = Arc::clone(&semaforo);
        let por_registro = Arc::clone(&por_registro);
        tareas.push(async move {
            let _hueco = semaforo.acquire().await.expect("semáforo vivo");
            let salida = salida_de_registro(
                &imagen,
                &auth_files,
                home.as_deref(),
                runtime.as_deref(),
                comprobador,
                &por_registro,
            )
            .await;
            (indice, salida)
        });
    }
    let mut salidas: BTreeMap<usize, SalidaFuente> = BTreeMap::new();
    for (indice, salida) in futures_util::future::join_all(tareas).await {
        salidas.insert(indice, salida);
    }

    elegidos
        .iter()
        .enumerate()
        .map(|(indice, servicio)| {
            let fuente = &fuentes[fuente_de[indice]];
            let mut resultado = resultado_de(
                inventario,
                servicio,
                fuente,
                salidas.get(&fuente_de[indice]),
                checked_at_ms,
            );
            // La candidata revertida no se marca disponible
            // mientras dure el bloqueo: se dice bloqueada,
            // con su salida, y sin aviso de disponible.
            if let Some(anotacion) = anotadas.get(&servicio.id)
                && bloqueo_vigente(anotacion, checked_at_ms)
            {
                resultado.reverted = true;
                resultado.rollback_blocked_until_ms = anotacion.rollback_blocked_until_ms;
                if resultado.status == "available" {
                    let candidata = anotacion
                        .candidate_digest
                        .clone()
                        .or_else(|| anotacion.candidate_image_id.clone())
                        .unwrap_or_else(|| "la candidata anotada".to_owned());
                    resultado.status = "not_checkable".to_owned();
                    resultado.code = Some("rollback_blocked".to_owned());
                    resultado.message = format!(
                        "actualización revertida: la candidata {candidata} queda bloqueada y no se marca disponible"
                    );
                    resultado.remedy = Some(
                        "descarta la vuelta atrás en la ficha o espera a que caduque el plazo"
                            .to_owned(),
                    );
                }
            }
            resultado
        })
        .collect()
}

/// Los `AuthFile=` del servicio y de su recurso `.image`.
fn auth_files_de(
    foto: &InstantaneaModelo,
    fuente: &Fuente,
    elegidos: &[&Servicio],
) -> Vec<Referencia> {
    let mut referencias: Vec<Referencia> = Vec::new();
    for &indice in &fuente.servicios {
        for referencia in &elegidos[indice].references {
            if referencia.key == "AuthFile"
                && !referencias
                    .iter()
                    .any(|r| r.value == referencia.value && r.file_path == referencia.file_path)
            {
                referencias.push(referencia.clone());
            }
        }
    }
    if let Some(resource_id) = &fuente.resource_id
        && let Some(recurso) = foto.resources.iter().find(|r| &r.id == resource_id)
    {
        for referencia in &recurso.references {
            if referencia.key == "AuthFile"
                && !referencias
                    .iter()
                    .any(|r| r.value == referencia.value && r.file_path == referencia.file_path)
            {
                referencias.push(referencia.clone());
            }
        }
    }
    referencias
}

/// Pide el digest remoto de una fuente de registro.
async fn salida_de_registro(
    imagen: &str,
    auth_files: &[Referencia],
    home: Option<&Path>,
    runtime: Option<&Path>,
    comprobador: &dyn ComprobadorRegistro,
    por_registro: &Mutex<HashMap<String, Arc<Mutex<()>>>>,
) -> SalidaFuente {
    let referencia = match parsear_referencia(imagen) {
        Ok(referencia) => referencia,
        Err(error) => {
            return SalidaFuente {
                remote_digest: None,
                error: Some(error),
                referencia: None,
            };
        }
    };
    if referencia.pinned_digest.is_some() {
        return SalidaFuente {
            remote_digest: referencia.pinned_digest.clone(),
            error: None,
            referencia: Some(referencia),
        };
    }
    let credencial = match credencial_para(&referencia.registry, auth_files, home, runtime) {
        Ok(credencial) => credencial,
        Err(error) => {
            return SalidaFuente {
                remote_digest: None,
                error: Some(error),
                referencia: Some(referencia),
            };
        }
    };
    let candado = {
        let mut mapa = por_registro.lock().await;
        Arc::clone(
            mapa.entry(referencia.registry.clone())
                .or_insert_with(|| Arc::new(Mutex::new(()))),
        )
    };
    let _turno = candado.lock().await;
    match comprobador
        .digest_remoto(&referencia, credencial.as_ref())
        .await
    {
        Ok(digest) => SalidaFuente {
            remote_digest: Some(digest),
            error: None,
            referencia: Some(referencia),
        },
        Err(error) => SalidaFuente {
            remote_digest: None,
            error: Some(error),
            referencia: Some(referencia),
        },
    }
}

/// El identificador de imagen del contenedor del servicio.
fn imagen_del_contenedor(inventario: Option<&Inventario>, servicio: &Servicio) -> Option<String> {
    let inventario = inventario?;
    inventario
        .contenedores
        .iter()
        .find(|contenedor| {
            servicio
                .podman
                .id
                .as_deref()
                .is_some_and(|id| id == contenedor.id)
                || contenedor
                    .etiquetas
                    .get("PODMAN_SYSTEMD_UNIT")
                    .is_some_and(|unidad| unidad == &servicio.systemd.expected_unit)
                || servicio
                    .podman
                    .expected_name
                    .as_deref()
                    .is_some_and(|nombre| nombre == contenedor.nombre)
        })
        .and_then(|contenedor| contenedor.imagen_id.clone())
}

/// Digests locales de un repositorio entre las imágenes dadas.
fn digests_locales(
    inventario: &Inventario,
    ids: &[Option<&str>],
    referencia: &ReferenciaRegistro,
) -> Vec<String> {
    let mut digests = Vec::new();
    for imagen in &inventario.imagenes {
        if !ids.iter().flatten().any(|id| *id == imagen.id) {
            continue;
        }
        for digest in &imagen.digests {
            if let Some((repo, valor)) = digest.rsplit_once('@')
                && repo_casa(repo, referencia)
                && !digests.contains(&valor.to_owned())
            {
                digests.push(valor.to_owned());
            }
        }
    }
    digests
}

/// Si un `repo` de digest local es el de la referencia.
fn repo_casa(repo: &str, referencia: &ReferenciaRegistro) -> bool {
    let repo = repo.trim().to_lowercase();
    let esperado = format!("{}/{}", referencia.registry, referencia.repository);
    if repo == esperado {
        return true;
    }
    // Docker Hub se anota de varias formas en disco.
    if matches!(
        referencia.registry.as_str(),
        "docker.io" | "index.docker.io" | "registry-1.docker.io"
    ) {
        let corto = referencia.repository.clone();
        return repo == corto
            || repo == format!("docker.io/{corto}")
            || repo == format!("index.docker.io/{corto}")
            || repo == format!("registry-1.docker.io/{corto}");
    }
    false
}

/// El resultado de un servicio desde su fuente.
fn resultado_de(
    inventario: Option<&Inventario>,
    servicio: &Servicio,
    fuente: &Fuente,
    salida: Option<&SalidaFuente>,
    checked_at_ms: i64,
) -> ResultadoServicio {
    let current_image_id = imagen_del_contenedor(inventario, servicio);
    let resolved_image_id = inventario
        .and_then(|inventario| identificador_resuelto(inventario, fuente.image.as_deref()?));
    let mut resultado = ResultadoServicio {
        service_id: servicio.id.clone(),
        service_name: servicio.name.clone(),
        card_id: servicio.card_id.clone(),
        card_name: servicio.card_name.clone(),
        unit: servicio.systemd.expected_unit.clone(),
        declared_image: servicio.image.clone(),
        source_kind: fuente.kind.clone(),
        status: "not_checkable".to_owned(),
        code: None,
        message: String::new(),
        remedy: None,
        remote_digest: salida.and_then(|s| s.remote_digest.clone()),
        current_image_id: current_image_id.clone(),
        current_image_digest: servicio.podman.image_digest.clone(),
        resolved_image_id: resolved_image_id.clone(),
        checked_at_ms,
        previous_image_saved: false,
        reverted: false,
        rollback_blocked_until_ms: None,
    };
    let no_comprobable =
        |resultado: &mut ResultadoServicio, code: &str, message: String, remedy: Option<String>| {
            resultado.status = "not_checkable".to_owned();
            resultado.code = Some(code.to_owned());
            resultado.message = message;
            resultado.remedy = remedy;
        };

    if servicio.image.is_none() {
        no_comprobable(
            &mut resultado,
            "no_image_declared",
            format!(
                "{} no declara Image=: no hay imagen que comprobar",
                servicio.id
            ),
            Some("declara Image= en el Quadlet".to_owned()),
        );
        return resultado;
    }
    if inventario.is_none() {
        no_comprobable(
            &mut resultado,
            "podman_unavailable",
            "Podman no respondió: sin inventario no se compara sin inventar".to_owned(),
            Some("arranca el socket de Podman del usuario y vuelve a comprobar".to_owned()),
        );
        return resultado;
    }
    let inventario = inventario.expect("comprobado arriba");

    match fuente.kind.as_str() {
        "local" | "build" => match (&current_image_id, &resolved_image_id) {
            (Some(actual), Some(resuelta)) if actual != resuelta => {
                resultado.status = "available".to_owned();
                resultado.message = if fuente.kind == "build" {
                    "hay una imagen construida en disco distinta de la que usa el contenedor: sin aplicar".to_owned()
                } else {
                    "la imagen local resuelta difiere de la que usa el contenedor: actualización local sin aplicar".to_owned()
                };
            }
            (Some(_), Some(_)) => {
                resultado.status = "up_to_date".to_owned();
                resultado.message =
                    "la imagen local resuelta es la que usa el contenedor".to_owned();
            }
            (None, Some(_)) => {
                resultado.status = "up_to_date".to_owned();
                resultado.message =
                    "parado con su imagen local en disco: nada nuevo que aplicar".to_owned();
            }
            _ if fuente.kind == "build" => {
                no_comprobable(
                        &mut resultado,
                        "build_not_built",
                        "no hay imagen construida nueva en disco que comparar: no comprobable sin construir".to_owned(),
                        Some("usa Build para construir y vuelve a comprobar".to_owned()),
                    );
            }
            _ => {
                no_comprobable(
                    &mut resultado,
                    "local_image_not_found",
                    format!(
                        "la imagen local {} no está en disco",
                        fuente.image.as_deref().unwrap_or_default()
                    ),
                    Some("constrúyela o cárgala en Podman y vuelve a comprobar".to_owned()),
                );
            }
        },
        "image" | "registry" => {
            let Some(salida) = salida else {
                no_comprobable(
                    &mut resultado,
                    "registry_unavailable",
                    "la fuente de registro no se pudo comprobar".to_owned(),
                    None,
                );
                return resultado;
            };
            if let Some(error) = &salida.error {
                // Descargada sin aplicar manda sobre el
                // error de registro en un .image: lo local
                // ya dice que hay algo que aplicar.
                if fuente.kind == "image"
                    && current_image_id.is_some()
                    && resolved_image_id.is_some()
                    && current_image_id != resolved_image_id
                {
                    resultado.status = "available".to_owned();
                    resultado.code = Some("downloaded_not_applied".to_owned());
                    resultado.message = format!(
                        "descargada y sin aplicar: la imagen en disco difiere de la del contenedor (el registro no se pudo comprobar: {})",
                        error.message
                    );
                    resultado.remedy = error.remedy.clone();
                    return resultado;
                }
                no_comprobable(
                    &mut resultado,
                    &error.code,
                    error.message.clone(),
                    error.remedy.clone(),
                );
                return resultado;
            }
            let remoto = salida.remote_digest.clone().unwrap_or_default();
            let referencia = salida.referencia.as_ref().expect("salida con referencia");
            if referencia.pinned_digest.is_some() {
                let locales = digests_locales(
                    inventario,
                    &[current_image_id.as_deref(), resolved_image_id.as_deref()],
                    referencia,
                );
                if locales.iter().any(|d| d == &remoto) {
                    resultado.status = "up_to_date".to_owned();
                    resultado.message =
                        "referencia fijada por digest y la imagen local casa con él".to_owned();
                } else {
                    no_comprobable(
                        &mut resultado,
                        "pinned_digest",
                        "referencia fijada por digest: no hay etiqueta que seguir y la imagen local no confirma ese digest".to_owned(),
                        Some("quita el digest de la referencia si quieres seguir la etiqueta".to_owned()),
                    );
                }
                return resultado;
            }
            // Descargada sin aplicar en .image.
            if fuente.kind == "image"
                && current_image_id.is_some()
                && resolved_image_id.is_some()
                && current_image_id != resolved_image_id
            {
                let locales_resuelta =
                    digests_locales(inventario, &[resolved_image_id.as_deref()], referencia);
                resultado.status = "available".to_owned();
                if locales_resuelta.iter().any(|d| d == &remoto) {
                    resultado.code = Some("downloaded_not_applied".to_owned());
                    resultado.message =
                        "descargada y sin aplicar: la imagen en disco ya es la del registro y difiere de la del contenedor".to_owned();
                } else {
                    resultado.code = Some("in_registry_not_downloaded".to_owned());
                    resultado.message =
                        "en el registro y sin descargar, y además la imagen en disco difiere de la del contenedor".to_owned();
                }
                return resultado;
            }
            let locales = digests_locales(
                inventario,
                &[current_image_id.as_deref(), resolved_image_id.as_deref()],
                referencia,
            );
            if locales.iter().any(|d| d == &remoto) {
                resultado.status = "up_to_date".to_owned();
                resultado.message = if current_image_id.is_some() {
                    "el digest del registro casa con la imagen en uso".to_owned()
                } else {
                    "parado con la imagen del registro ya en disco".to_owned()
                };
            } else if !locales.is_empty() {
                resultado.status = "available".to_owned();
                resultado.code = Some(if fuente.kind == "image" {
                    "in_registry_not_downloaded".to_owned()
                } else {
                    "new_digest".to_owned()
                });
                resultado.message = if fuente.kind == "image" {
                    "en el registro y sin descargar: hay digest nuevo sobre la imagen en disco"
                        .to_owned()
                } else {
                    "hay digest nuevo en el registro sobre la imagen local".to_owned()
                };
            } else if current_image_id.is_none() && resolved_image_id.is_none() {
                resultado.status = "available".to_owned();
                resultado.code = Some("not_downloaded".to_owned());
                resultado.message =
                    "parado y sin imagen en disco: el registro tiene la etiqueta y falta descargarla".to_owned();
            } else {
                no_comprobable(
                    &mut resultado,
                    "no_comparable_digest",
                    "no hay digest local comparable de ese repositorio: no se inventa disponible"
                        .to_owned(),
                    Some(
                        "descarga la imagen una vez con Update y la siguiente comprobación comparará"
                            .to_owned(),
                    ),
                );
            }
        }
        _ => {
            no_comprobable(
                &mut resultado,
                "unknown_source",
                "la vía de imagen de este servicio no se conoce".to_owned(),
                None,
            );
        }
    }
    resultado
}

/// El doble de comprobación para las pruebas.
#[cfg(test)]
pub mod fake {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use super::*;

    /// Registro de mentira por clave de referencia.
    #[derive(Debug, Default)]
    pub struct FakeComprobador {
        respuestas: Mutex<BTreeMap<String, Result<String, ErrorComprobacion>>>,
        listas: Mutex<BTreeMap<String, Result<Vec<String>, ErrorComprobacion>>>,
        pedidos: Mutex<Vec<String>>,
    }

    impl FakeComprobador {
        /// Doble vacío: todo no encontrado.
        pub fn new() -> Self {
            Self::default()
        }

        /// Programa el digest de una referencia cualificada.
        pub fn con_digest(self, imagen: &str, digest: &str) -> Self {
            let referencia = parsear_referencia(imagen).expect("referencia de prueba");
            self.respuestas
                .lock()
                .expect("doble")
                .insert(referencia.clave(), Ok(digest.to_owned()));
            self
        }

        /// Programa un error para una referencia.
        pub fn con_error(self, imagen: &str, error: ErrorComprobacion) -> Self {
            let referencia = parsear_referencia(imagen).expect("referencia de prueba");
            self.respuestas
                .lock()
                .expect("doble")
                .insert(referencia.clave(), Err(error));
            self
        }

        /// Programa las etiquetas de un repositorio.
        pub fn con_etiquetas(self, imagen: &str, etiquetas: &[&str]) -> Self {
            let referencia = parsear_referencia(imagen).expect("referencia de prueba");
            self.listas.lock().expect("doble").insert(
                format!("{}/{}", referencia.registry, referencia.repository),
                Ok(etiquetas.iter().map(|e| (*e).to_owned()).collect()),
            );
            self
        }

        /// Programa un error al listar etiquetas.
        pub fn con_error_etiquetas(self, imagen: &str, error: ErrorComprobacion) -> Self {
            let referencia = parsear_referencia(imagen).expect("referencia de prueba");
            self.listas.lock().expect("doble").insert(
                format!("{}/{}", referencia.registry, referencia.repository),
                Err(error),
            );
            self
        }

        /// Claves pedidas, en orden.
        pub fn pedidos(&self) -> Vec<String> {
            self.pedidos.lock().expect("doble").clone()
        }
    }

    #[async_trait]
    impl ComprobadorRegistro for FakeComprobador {
        async fn digest_remoto(
            &self,
            referencia: &ReferenciaRegistro,
            _credencial: Option<&Credencial>,
        ) -> Result<String, ErrorComprobacion> {
            self.pedidos.lock().expect("doble").push(referencia.clave());
            self.respuestas
                .lock()
                .expect("doble")
                .get(&referencia.clave())
                .cloned()
                .unwrap_or_else(|| {
                    Err(ErrorComprobacion::nuevo(
                        "image_not_found",
                        "el doble no conoce esa imagen".to_owned(),
                        None,
                    ))
                })
        }

        async fn etiquetas(
            &self,
            referencia: &ReferenciaRegistro,
            _credencial: Option<&Credencial>,
        ) -> Result<Vec<String>, ErrorComprobacion> {
            let clave = format!("{}/{}", referencia.registry, referencia.repository);
            self.pedidos
                .lock()
                .expect("doble")
                .push(format!("{clave}#tags"));
            self.listas
                .lock()
                .expect("doble")
                .get(&clave)
                .cloned()
                .unwrap_or_else(|| Ok(Vec::new()))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use super::*;

    const DIGEST: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// Registro HTTP de mentira en loopback: responde la
    /// cola dada y anota las peticiones crudas.
    fn registro_falso(
        respuestas: Vec<String>,
    ) -> (String, Arc<Mutex<Vec<String>>>, std::thread::JoinHandle<()>) {
        registro_falso_con(|_| respuestas)
    }

    /// Como `registro_falso`, conociendo el puerto antes
    /// de montar la cola: el realm del token lo necesita.
    fn registro_falso_con(
        montar: impl FnOnce(&str) -> Vec<String>,
    ) -> (String, Arc<Mutex<Vec<String>>>, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("puerto libre");
        let puerto = listener.local_addr().expect("dirección").port();
        let registro = format!("127.0.0.1:{puerto}");
        let respuestas = montar(&registro);
        let pedidos = Arc::new(Mutex::new(Vec::new()));
        let anotados = Arc::clone(&pedidos);
        let hilo = std::thread::spawn(move || {
            for respuesta in respuestas {
                let (mut flujo, _) = listener.accept().expect("conexión");
                // La petición entera antes de contestar: una
                // sola lectura puede traerla a medias bajo
                // carga, y cerrar con bytes sin leer en el
                // búfer convierte el cierre en un reset que
                // se lleva la respuesta por delante.
                let mut peticion = Vec::new();
                let mut trozo = [0u8; 8192];
                loop {
                    match flujo.read(&mut trozo) {
                        Ok(0) | Err(_) => break,
                        Ok(leidos) => {
                            peticion.extend_from_slice(&trozo[..leidos]);
                            if peticion.windows(4).any(|ventana| ventana == b"\r\n\r\n") {
                                break;
                            }
                        }
                    }
                }
                anotados
                    .lock()
                    .expect("pedidos")
                    .push(String::from_utf8_lossy(&peticion).into_owned());
                let _ = flujo.write_all(respuesta.as_bytes());
                let _ = flujo.flush();
            }
        });
        (registro, pedidos, hilo)
    }

    fn respuesta(estado: &str, cabeceras: &[(&str, &str)], cuerpo: &str) -> String {
        // `Connection: close` porque cada respuesta va en
        // su conexión y se cierra al contestar: sin decirlo,
        // el cliente guarda la conexión en su piscina y la
        // siguiente petición —el token, el GET de caída—
        // puede salir por un socket ya cerrado si el FIN
        // aún no se ha procesado bajo carga.
        let mut texto = format!(
            "HTTP/1.1 {estado}\r\nContent-Length: {}\r\nConnection: close\r\n",
            cuerpo.len()
        );
        for (clave, valor) in cabeceras {
            texto.push_str(&format!("{clave}: {valor}\r\n"));
        }
        texto.push_str("\r\n");
        texto.push_str(cuerpo);
        texto
    }

    #[tokio::test]
    async fn head_con_digest_de_indice() {
        let (registro, pedidos, hilo) = registro_falso(vec![respuesta(
            "200 OK",
            &[
                ("Docker-Content-Digest", DIGEST),
                ("Content-Type", "application/vnd.oci.image.index.v1+json"),
            ],
            "",
        )]);
        let referencia =
            parsear_referencia(&format!("{registro}/equipo/app:latest")).expect("referencia");
        let digest = ClienteRegistro::new()
            .digest_remoto(&referencia, None)
            .await
            .expect("digest");
        hilo.join().expect("hilo");
        assert_eq!(digest, DIGEST);
        let pedidos = pedidos.lock().expect("pedidos");
        assert!(pedidos[0].starts_with("HEAD /v2/equipo/app/manifests/latest"));
        assert!(pedidos[0].contains("application/vnd.oci.image.index.v1+json"));
    }

    #[tokio::test]
    async fn get_acotado_calcula_el_digest() {
        let cuerpo = "{\"schemaVersion\":2}";
        let (registro, pedidos, hilo) = registro_falso(vec![
            respuesta("405 Method Not Allowed", &[], ""),
            respuesta(
                "200 OK",
                &[("Content-Type", "application/vnd.oci.image.manifest.v1+json")],
                cuerpo,
            ),
        ]);
        let referencia =
            parsear_referencia(&format!("{registro}/equipo/app:v1")).expect("referencia");
        let digest = ClienteRegistro::new()
            .digest_remoto(&referencia, None)
            .await
            .expect("digest calculado");
        hilo.join().expect("hilo");
        let esperado = format!("sha256:{}", hex(&Sha256::digest(cuerpo.as_bytes())));
        assert_eq!(digest, esperado);
        assert_eq!(pedidos.lock().expect("pedidos").len(), 2);
    }

    #[tokio::test]
    async fn token_anonimo_y_con_credencial() {
        for credencial in [
            None,
            Some(Credencial {
                usuario: "operador".to_owned(),
                secreto: "secreto-de-prueba".to_owned(),
            }),
        ] {
            let (registro, pedidos, hilo) = registro_falso_con(|registro| {
                vec![
                    respuesta(
                        "401 Unauthorized",
                        &[(
                            "WWW-Authenticate",
                            &format!(
                                "Bearer realm=\"http://{registro}/token\",service=\"registro\",scope=\"repository:equipo/app:pull\""
                            ),
                        )],
                        "",
                    ),
                    respuesta(
                        "200 OK",
                        &[("Content-Type", "application/json")],
                        "{\"token\":\"abc\"}",
                    ),
                    respuesta("200 OK", &[("Docker-Content-Digest", DIGEST)], ""),
                ]
            });
            let referencia =
                parsear_referencia(&format!("{registro}/equipo/app:latest")).expect("referencia");
            let digest = ClienteRegistro::new()
                .digest_remoto(&referencia, credencial.as_ref())
                .await
                .expect("digest con token");
            hilo.join().expect("hilo");
            assert_eq!(digest, DIGEST);
            let pedidos = pedidos.lock().expect("pedidos");
            assert!(pedidos[1].starts_with("GET /token?"), "{}", pedidos[1]);
            assert!(
                pedidos[2]
                    .to_lowercase()
                    .contains("authorization: bearer abc"),
                "{}",
                pedidos[2]
            );
            if credencial.is_some() {
                assert!(
                    pedidos[1].to_lowercase().contains("authorization: basic "),
                    "{}",
                    pedidos[1]
                );
                assert!(!pedidos[1].contains("secreto-de-prueba"));
            }
        }
    }

    /// Etiquetas paginadas con token anónimo: dos
    /// páginas unidas por Link y ninguna capa descargada.
    #[tokio::test]
    async fn etiquetas_paginadas_con_token() {
        let (registro, pedidos, hilo) = registro_falso_con(|registro| {
            vec![
                respuesta(
                    "401 Unauthorized",
                    &[(
                        "WWW-Authenticate",
                        &format!(
                            "Bearer realm=\"http://{registro}/token\",service=\"registro\",scope=\"repository:atareao/podpot:pull\""
                        ),
                    )],
                    "",
                ),
                respuesta(
                    "200 OK",
                    &[("Content-Type", "application/json")],
                    "{\"token\":\"abc\"}",
                ),
                respuesta(
                    "200 OK",
                    &[
                        ("Content-Type", "application/json"),
                        (
                            "Link",
                            "</v2/atareao/podpot/tags/list?n=100&last=0.3.1>; rel=\"next\"",
                        ),
                    ],
                    "{\"name\":\"atareao/podpot\",\"tags\":[\"latest\",\"0.3.1\"]}",
                ),
                respuesta(
                    "200 OK",
                    &[("Content-Type", "application/json")],
                    "{\"name\":\"atareao/podpot\",\"tags\":[\"0.4.0\"]}",
                ),
            ]
        });
        let referencia =
            parsear_referencia(&format!("{registro}/atareao/podpot:latest")).expect("referencia");
        let etiquetas = ClienteRegistro::new()
            .etiquetas(&referencia, None)
            .await
            .expect("etiquetas");
        hilo.join().expect("hilo");
        assert_eq!(etiquetas, vec!["latest", "0.3.1", "0.4.0"]);
        let pedidos = pedidos.lock().expect("pedidos");
        assert!(
            pedidos[0].starts_with("GET /v2/atareao/podpot/tags/list"),
            "{}",
            pedidos[0]
        );
        assert!(pedidos[3].contains("last=0.3.1"), "{}", pedidos[3]);
    }

    #[tokio::test]
    async fn redireccion_segura_y_credencial_no_viaja_a_otro_host() {
        let (destino, pedidos_destino, hilo_destino) = registro_falso(vec![respuesta(
            "200 OK",
            &[("Docker-Content-Digest", DIGEST)],
            "",
        )]);
        let (registro, _pedidos, hilo) = registro_falso(vec![respuesta(
            "307 Temporary Redirect",
            &[(
                "Location",
                &format!("http://{destino}/v2/equipo/app/manifests/latest"),
            )],
            "",
        )]);
        let referencia =
            parsear_referencia(&format!("{registro}/equipo/app:latest")).expect("referencia");
        let credencial = Credencial {
            usuario: "operador".to_owned(),
            secreto: "secreto-de-prueba".to_owned(),
        };
        let digest = ClienteRegistro::new()
            .digest_remoto(&referencia, Some(&credencial))
            .await
            .expect("digest tras redirección");
        hilo.join().expect("hilo");
        hilo_destino.join().expect("hilo destino");
        assert_eq!(digest, DIGEST);
        {
            let pedidos = pedidos_destino.lock().expect("pedidos");
            assert!(
                !pedidos[0].to_lowercase().contains("authorization:"),
                "la credencial no viaja a otro host: {}",
                pedidos[0]
            );
        }

        let (registro, _pedidos, hilo) = registro_falso(vec![respuesta(
            "307 Temporary Redirect",
            &[(
                "Location",
                "http://example.test/v2/equipo/app/manifests/latest",
            )],
            "",
        )]);
        let referencia =
            parsear_referencia(&format!("{registro}/equipo/app:latest")).expect("referencia");
        let error = ClienteRegistro::new()
            .digest_remoto(&referencia, None)
            .await
            .expect_err("HTTP fuera de loopback no se sigue");
        hilo.join().expect("hilo");
        assert_eq!(error.code, "registry_redirect");
    }

    #[tokio::test]
    async fn limite_de_ritmo_y_credencial_caducada() {
        let (registro, _pedidos, hilo) = registro_falso(vec![respuesta(
            "429 Too Many Requests",
            &[("Retry-After", "120")],
            "",
        )]);
        let referencia =
            parsear_referencia(&format!("{registro}/equipo/app:latest")).expect("referencia");
        let error = ClienteRegistro::new()
            .digest_remoto(&referencia, None)
            .await
            .expect_err("límite");
        hilo.join().expect("hilo");
        assert_eq!(error.code, "rate_limited");
        assert_eq!(error.retry_after_secs, Some(120));

        let (registro, _pedidos, hilo) = registro_falso(vec![respuesta(
            "401 Unauthorized",
            &[(
                "WWW-Authenticate",
                "Bearer realm=\"http://127.0.0.1:1/token\",service=\"registro\"",
            )],
            "",
        )]);
        let referencia =
            parsear_referencia(&format!("{registro}/equipo/app:latest")).expect("referencia");
        let error = ClienteRegistro::new()
            .digest_remoto(&referencia, None)
            .await
            .expect_err("token caído");
        hilo.join().expect("hilo");
        assert_eq!(error.code, "registry_unavailable");
    }

    #[test]
    fn referencia_corta_y_fijada() {
        let error = parsear_referencia("nginx:latest").expect_err("corta");
        assert_eq!(error.code, "short_name");
        let referencia =
            parsear_referencia(&format!("docker.io/library/nginx@{DIGEST}")).expect("fijada");
        assert_eq!(referencia.pinned_digest.as_deref(), Some(DIGEST));
        assert_eq!(referencia.host_api(), "registry-1.docker.io");
    }

    #[test]
    fn credencial_de_auth_file_y_no_alcanzable() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = dir.path().join("auth.json");
        let auth = base64::engine::general_purpose::STANDARD.encode("operador:secreto");
        std::fs::write(
            &ruta,
            format!("{{\"auths\":{{\"registro.example.test\":{{\"auth\":\"{auth}\"}}}}}}"),
        )
        .expect("fixture");
        let referencia = Referencia {
            key: "AuthFile".to_owned(),
            value: ruta.display().to_string(),
            kind: "filesystem".to_owned(),
            resolution: "accessible".to_owned(),
            target_id: None,
            target_name: None,
            by_name: false,
            file_path: Some(ruta.display().to_string()),
            real_path: Some(ruta.display().to_string()),
            editable: true,
            unavailable_reason: None,
            missing_mount: None,
            size: None,
            modified_at: None,
        };
        let credencial = credencial_para("registro.example.test", &[referencia], None, None)
            .expect("credencial")
            .expect("hay credencial");
        assert_eq!(credencial.usuario, "operador");
        assert!(!format!("{credencial:?}").contains("secreto"));

        let no_alcanzable = Referencia {
            key: "AuthFile".to_owned(),
            value: "/fuera/auth.json".to_owned(),
            kind: "filesystem".to_owned(),
            resolution: "inaccessible".to_owned(),
            target_id: None,
            target_name: None,
            by_name: false,
            file_path: Some("/fuera/auth.json".to_owned()),
            real_path: None,
            editable: false,
            unavailable_reason: Some("no alcanzable".to_owned()),
            missing_mount: Some("Volume=/fuera/auth.json:/fuera/auth.json".to_owned()),
            size: None,
            modified_at: None,
        };
        let error = credencial_para("registro.example.test", &[no_alcanzable], None, None)
            .expect_err("no alcanzable");
        assert_eq!(error.code, "auth_file_unreachable");
        assert!(
            error
                .remedy
                .expect("salida")
                .contains("Volume=/fuera/auth.json")
        );
    }
    #[test]
    fn proteccion_caduca_con_el_plazo_y_el_bloqueo_manda_revertido() {
        let mut anotacion = ImagenAnteriorGuardada {
            service_id: "web.container".to_owned(),
            service_name: "web".to_owned(),
            card_id: "label:web".to_owned(),
            card_name: "web".to_owned(),
            unit: "web.service".to_owned(),
            declared_image: Some("nginx".to_owned()),
            previous_image_id: Some("sha256:vieja".to_owned()),
            previous_image_digest: None,
            previous_repo_digests: Vec::new(),
            candidate_image_id: Some("sha256:nueva".to_owned()),
            candidate_digest: Some("sha256:digest-nueva".to_owned()),
            updated_at_ms: 1_000_000,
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
        };
        // Sin revertir manda el plazo vigente desde la anotación.
        assert_eq!(
            proteccion_hasta_ms(&anotacion, 7),
            Some(1_000_000 + 7 * DIA_MS)
        );
        assert!(proteccion_vigente(&anotacion, 7, 1_000_000 + 6 * DIA_MS));
        assert!(!proteccion_vigente(&anotacion, 7, 1_000_000 + 7 * DIA_MS));
        // Cambiar el plazo mueve lo no revertido.
        assert!(proteccion_vigente(&anotacion, 30, 1_000_000 + 8 * DIA_MS));
        // Revertida manda el bloqueo ya puesto, no el plazo nuevo.
        anotacion.reverted = true;
        anotacion.reverted_at_ms = Some(2_000_000);
        anotacion.rollback_blocked_until_ms = Some(2_000_000 + 7 * DIA_MS);
        assert_eq!(
            proteccion_hasta_ms(&anotacion, 30),
            Some(2_000_000 + 7 * DIA_MS)
        );
        assert!(bloqueo_vigente(&anotacion, 2_000_000 + DIA_MS));
        assert!(!bloqueo_vigente(&anotacion, 2_000_000 + 7 * DIA_MS));
        // Descartada: sin anterior ni candidata no protege nada.
        anotacion.previous_image_id = None;
        anotacion.candidate_image_id = None;
        anotacion.candidate_digest = None;
        assert_eq!(proteccion_hasta_ms(&anotacion, 7), None);
    }
}

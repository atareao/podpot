//! El modelo de tres verdades: archivo, systemd y Podman unidos.
//!
//! La intención sale del descubrimiento de la raíz; la unidad, del
//! cliente de systemd; la realidad, del inventario de Podman. Ninguna
//! capa manda sobre las otras: cuando discrepan, la instantánea lo
//! enseña con una marca explicada en lenguaje llano, y cuando una capa
//! no responde se declara degradada en vez de inventar su contenido.
//!
//! La instantánea se reconstruye al pedirla. No hay vigilante de
//! archivos ni caché: el canal en vivo reconstruye tras avisos de
//! systemd y acciones conocidas de podpot, y al reconectar se pide
//! una nueva. Si el coste se mide alto, la caché por huella llegará
//! con la medición que la pida, no antes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::config::{Config, IdentidadPropia};
use crate::despliegue::{self, IdentidadResuelta};
use crate::podman::{FuenteInventario, Inventario};
use crate::quadlet::discovery::{ArchivoDescubierto, Descubrimiento, descubrir};
use crate::quadlet::parse::{DatosParseados, TipoDescubierto};
use crate::quadlet::podman_args::MotivoRiesgoLimpieza;
use crate::systemd::{ActiveState, SystemdClient, UnidadCargada, UnitName};

/// Aviso cuando el estado del temporizador no se conoce.
pub const AVISO_TEMPORIZADOR_DESCONOCIDO: &str =
    "no se conoce el estado del temporizador de autoactualización: míralo en Actualizaciones";

/// La salud de una capa en la instantánea.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SaludCapa {
    /// `ok` o `degraded`.
    pub status: String,
    /// Explicación llana cuando está degradada, sin detalles internos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl SaludCapa {
    /// La capa respondió.
    fn ok() -> Self {
        Self {
            status: "ok".to_owned(),
            message: None,
        }
    }

    /// La capa no respondió y su contenido no se inventa.
    fn degradada(mensaje: &str) -> Self {
        Self {
            status: "degraded".to_owned(),
            message: Some(mensaje.to_owned()),
        }
    }

    /// ¿Respondió la capa?
    fn esta_ok(&self) -> bool {
        self.status == "ok"
    }
}

/// La salud de las tres capas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Capas {
    /// Archivos descubiertos en la raíz.
    pub files: SaludCapa,
    /// Unidades de systemd.
    pub systemd: SaludCapa,
    /// Inventario de Podman.
    pub podman: SaludCapa,
}

/// Una discrepancia entre capas, explicada.
///
/// Una marca sin explicación es decoración: cada una dice qué capa
/// discrepa y qué acción puede resolverla, si existe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Discrepancia {
    /// Código estable en `snake_case`.
    pub code: String,
    /// Explicación en lenguaje llano.
    pub message: String,
    /// Acción que puede resolverla, si existe en esta fase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Archivo, tarjeta u objeto al que se refiere.
    pub subject: String,
}

impl Discrepancia {
    /// Una discrepancia nueva sobre un sujeto.
    fn nueva(code: &str, message: String, action: Option<&str>, subject: &str) -> Self {
        Self {
            code: code.to_owned(),
            message,
            action: action.map(str::to_owned),
            subject: subject.to_owned(),
        }
    }
}

/// La marca de cambio pendiente de aplicar.
///
/// Derivada, sin base de datos: la fecha del archivo frente al
/// arranque de lo que corre. `pending` si el archivo es más nuevo que
/// el arranque, `unknown` si corre y la fecha no se conoce, `none` en
/// el resto. Las afectadas solo se listan con pendiente confirmado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CambioPendiente {
    /// `pending`, `unknown` o `none`.
    pub status: String,
    /// Tarjetas afectadas por el cambio pendiente.
    pub affected_cards: Vec<String>,
    /// Servicios afectados por el cambio pendiente.
    pub affected_services: Vec<String>,
}

impl CambioPendiente {
    /// Sin cambio pendiente.
    fn ninguno() -> Self {
        Self {
            status: "none".to_owned(),
            affected_cards: Vec::new(),
            affected_services: Vec::new(),
        }
    }

    /// Corre y la fecha de arranque no se conoce: no se inventa.
    fn desconocido() -> Self {
        Self {
            status: "unknown".to_owned(),
            affected_cards: Vec::new(),
            affected_services: Vec::new(),
        }
    }

    /// Pendiente confirmado con sus afectadas.
    fn pendiente(tarjetas: Vec<String>, servicios: Vec<String>) -> Self {
        Self {
            status: "pending".to_owned(),
            affected_cards: tarjetas,
            affected_services: servicios,
        }
    }

    /// ¿Hay pendiente confirmado?
    fn es_pendiente(&self) -> bool {
        self.status == "pending"
    }
}

/// Una referencia ya resuelta contra el modelo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Referencia {
    /// La clave que la declara (`Network`, `Volume`, `Image`, …).
    pub key: String,
    /// El valor tal como está escrito en el archivo.
    pub value: String,
    /// Clase: `resource`, `filesystem`, `registry_image`,
    /// `external_object`, `unsupported` o `unit_dependency`.
    pub kind: String,
    /// Resolución: `file`, `by_name`, `external`, `broken`,
    /// `unsupported`, `ambiguous`, `system`, `registry`,
    /// `accessible`, `inaccessible` o `not_regular_file`.
    pub resolution: String,
    /// Identidad del destino cuando es un recurso del modelo o un
    /// Quadlet descubierto al que apunta una ruta referenciada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
    /// Nombre del destino cuando se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_name: Option<String>,
    /// Si enlaza por nombre crudo, sin dependencia systemd.
    pub by_name: bool,
    /// Ruta de sistema de archivos ya expandida, si la referencia es
    /// de archivo y se pudo expandir.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    /// Ruta real del destino si existe, siguiendo enlaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_path: Option<String>,
    /// Si se puede abrir en el editor de referenciados.
    pub editable: bool,
    /// Por qué no es editable, en lenguaje llano, si no lo es.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    /// Montaje exacto que falta, en forma `Volume=…`, cuando ni el
    /// directorio padre existe en el disco visible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_mount: Option<String>,
    /// Tamaño del destino regular, si existe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Fecha de modificación del destino regular, en segundos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<u64>,
}

/// La capa de archivo de un servicio o recurso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CapaArchivo {
    /// Nombre de archivo: la identidad estable.
    pub file_name: String,
    /// Ruta del archivo descubierto.
    pub path: String,
    /// Tipo gobernado.
    pub kind: String,
    /// Si se descubrió y parseó sin errores.
    pub valid: bool,
    /// Errores de descubrimiento y parseo, en lenguaje llano.
    pub errors: Vec<String>,
    /// Tamaño al descubrirlo, si se pudo medir.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Fecha de modificación en segundos desde la época, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<u64>,
}

/// La capa systemd de un servicio o recurso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CapaSystemd {
    /// Nombre de unidad esperado por sufijo o `ServiceName=`.
    pub expected_unit: String,
    /// Si está cargada; `null` cuando la capa no respondió.
    pub loaded: Option<bool>,
    /// Estado activo, si la unidad está cargada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_state: Option<String>,
    /// Subestado, si la unidad está cargada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_state: Option<String>,
    /// `UnitFileState`, si la unidad está cargada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_file_state: Option<String>,
    /// `LoadState`, si la unidad aparece en el gestor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_state: Option<String>,
    /// Si la procedencia casa con el archivo descubierto.
    pub origin_matches: Option<bool>,
    /// Cuándo entró en activo la unidad, en segundos, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<u64>,
}

/// La capa Podman de un servicio o recurso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CapaPodman {
    /// Nombre real esperado, personalizado o por defecto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_name: Option<String>,
    /// Si el objeto existe; `null` cuando la capa no respondió.
    pub present: Option<bool>,
    /// Identificador del objeto real, si existe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Nombre real del objeto, si existe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Estado real, si existe y la API lo da.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Imagen del objeto o declarada, según el tipo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Digest de la imagen en uso o resultante, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_digest: Option<String>,
}

/// La política de autoactualización de un servicio.
///
/// Declarada sale del Quadlet y efectiva de la etiqueta
/// del contenedor: son dos verdades y pueden discrepar
/// hasta recrearlo. El valor crudo histórico sigue en
/// `Servicio::auto_update`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PoliticaServicio {
    /// `none`, `registry`, `local` o `unsupported`.
    pub declared: String,
    /// La misma escala desde la etiqueta efectiva, o
    /// nulo sin contenedor que la diga.
    pub effective: Option<String>,
    /// Declarada aún no efectiva en el contenedor.
    pub pending: bool,
    /// Avisos en llano: temporizador, propia, no
    /// soportada o pendiente.
    pub warnings: Vec<String>,
}

impl Default for PoliticaServicio {
    fn default() -> Self {
        Self {
            declared: "none".to_owned(),
            effective: None,
            pending: false,
            warnings: Vec::new(),
        }
    }
}

/// El resumen honesto de política de una tarjeta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PoliticaTarjeta {
    /// `none`, `registry`, `local`, `unsupported` o
    /// `mixed` si sus servicios mezclan políticas.
    pub status: String,
    /// Servicios con política declarada activa.
    pub active_services: Vec<String>,
    /// Servicios con declarada pendiente de aplicar.
    pub pending_services: Vec<String>,
    /// Avisos agregados sin repetir.
    pub warnings: Vec<String>,
}

impl Default for PoliticaTarjeta {
    fn default() -> Self {
        Self {
            status: "none".to_owned(),
            active_services: Vec::new(),
            pending_services: Vec::new(),
            warnings: Vec::new(),
        }
    }
}

/// Normaliza la política declarada en el Quadlet.
///
/// Solo `registry` y `local` son políticas declarables;
/// el alias histórico `image` es de la etiqueta
/// efectiva, no de `AutoUpdate=`, y declarado se
/// enseña no soportado sin tocarlo.
pub fn normalizar_politica_declarada(valor: Option<&str>) -> String {
    match valor.map(str::trim) {
        None | Some("") => "none".to_owned(),
        Some("registry") => "registry".to_owned(),
        Some("local") => "local".to_owned(),
        Some(_) => "unsupported".to_owned(),
    }
}

/// Normaliza la política efectiva de la etiqueta
/// `io.containers.autoupdate` del contenedor.
///
/// El alias histórico `image` se lee como `registry`;
/// cualquier otro valor es no soportado y se enseña
/// sin tocarlo.
pub fn normalizar_politica_efectiva(valor: Option<&str>) -> String {
    match valor.map(str::trim) {
        None | Some("") => "none".to_owned(),
        Some("registry") | Some("image") => "registry".to_owned(),
        Some("local") => "local".to_owned(),
        Some(_) => "unsupported".to_owned(),
    }
}

/// Estado de vuelta atrás de un servicio, derivado del
/// estado persistente y del inventario: la ficha ofrece el
/// botón o dice por qué no, sin fingir una anterior que ya
/// no está.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoVueltaAtras {
    /// `none`, `available`, `reverted`, `previous_missing`,
    /// `expired` o `state_unreadable`.
    pub status: String,
    /// Motivo en llano cuando no se ofrece, o aviso si se ofrece.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Identificador de la imagen anterior anotada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_image_id: Option<String>,
    /// Identificador de la candidata anotada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_image_id: Option<String>,
    /// Digest de la candidata bloqueada, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_digest: Option<String>,
    /// Bloqueo de reintento vigente hasta, si está revertido.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_until_ms: Option<i64>,
    /// Protección en limpieza hasta, si hay anotación vigente.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protection_until_ms: Option<i64>,
}

impl Default for EstadoVueltaAtras {
    fn default() -> Self {
        Self {
            status: "none".to_owned(),
            message: Some(
                "no hay imagen anterior anotada de una actualización por podpot".to_owned(),
            ),
            previous_image_id: None,
            candidate_image_id: None,
            candidate_digest: None,
            blocked_until_ms: None,
            protection_until_ms: None,
        }
    }
}

/// Estado de observación automática de un servicio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoObservacion {
    /// `none`, `watching`, `cancelled`, `expired`,
    /// `reverted_auto` o `reverted`.
    pub status: String,
    /// Mensaje en llano, si lo hay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Inicio de la ventana.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at_ms: Option<i64>,
    /// Fin de la ventana.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until_ms: Option<i64>,
    /// Señal que disparó o cerró la observación.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    /// Origen: `podpot` o `native_timer`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

impl Default for EstadoObservacion {
    fn default() -> Self {
        Self {
            status: "none".to_owned(),
            message: None,
            started_at_ms: None,
            until_ms: None,
            signal: None,
            origin: None,
        }
    }
}

/// Un servicio: un `.container` con sus tres verdades.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Servicio {
    /// Identidad: el nombre de archivo.
    pub id: String,
    /// Nombre visible, salido de su unidad.
    pub name: String,
    /// Tarjeta a la que pertenece.
    pub card_id: String,
    /// Nombre de la tarjeta.
    pub card_name: String,
    /// Si es la tarjeta propia protegida de podpot.
    pub protected: bool,
    /// Estado visible sin ocultar las capas.
    pub state: String,
    /// Si una discrepancia impide actuar con seguridad.
    pub blocked: bool,
    /// Imagen declarada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Política `AutoUpdate=` declarada, en crudo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_update: Option<String>,
    /// Política declarada, efectiva y pendiente.
    pub auto_update_policy: PoliticaServicio,
    /// Marca de actualización disponible de la última
    /// comprobación anotada, si sigue vigente.
    pub update_available: bool,
    /// Actualización revertida con bloqueo vigente.
    pub update_reverted: bool,
    /// Vuelta atrás disponible o motivo de no ofrecerla.
    pub rollback: EstadoVueltaAtras,
    /// Observación automática tras actualizar.
    pub observation: EstadoObservacion,
    /// `LogDriver=` declarado, en crudo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_driver: Option<String>,
    /// Capa de archivo.
    pub file: CapaArchivo,
    /// Capa systemd.
    pub systemd: CapaSystemd,
    /// Capa Podman.
    pub podman: CapaPodman,
    /// Referencias resueltas.
    pub references: Vec<Referencia>,
    /// Dependencias declaradas en `[Unit]`, en crudo.
    pub dependencies: Vec<String>,
    /// Cambio guardado aún no aplicado a lo que corre.
    pub pending_change: CambioPendiente,
    /// Discrepancias del servicio.
    pub discrepancies: Vec<Discrepancia>,
}

/// Quién usa un recurso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsoDeRecurso {
    /// Archivo del servicio que lo usa.
    pub service_id: String,
    /// Tarjeta de ese servicio.
    pub card_id: String,
    /// Nombre de esa tarjeta.
    pub card_name: String,
}

/// Un recurso: volumen, red, imagen o build sin tarjeta dueña.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Recurso {
    /// Identidad: el nombre de archivo.
    pub id: String,
    /// Nombre visible, salido de su archivo.
    pub name: String,
    /// Tipo: `volume`, `network`, `image` o `build`.
    pub kind: String,
    /// Estado visible: `created`, `not_created` o `unknown`.
    pub state: String,
    /// Si una discrepancia impide actuar con seguridad.
    pub blocked: bool,
    /// Si lo usan varias tarjetas.
    pub shared: bool,
    /// Tarjetas que lo usan, por nombre.
    pub shared_with: Vec<String>,
    /// Servicios y tarjetas que lo usan.
    pub used_by: Vec<UsoDeRecurso>,
    /// Imagen declarada o resultante, según el tipo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Capa de archivo.
    pub file: CapaArchivo,
    /// Capa systemd.
    pub systemd: CapaSystemd,
    /// Capa Podman.
    pub podman: CapaPodman,
    /// Referencias resueltas desde su archivo.
    pub references: Vec<Referencia>,
    /// Cambio guardado aún no aplicado a los servicios que lo usan.
    pub pending_change: CambioPendiente,
    /// Discrepancias del recurso.
    pub discrepancies: Vec<Discrepancia>,
}

/// Una tarjeta: servicios agrupados por etiqueta, o uno solo sin ella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tarjeta {
    /// Identidad: etiqueta o archivo de la tarjeta propia.
    pub id: String,
    /// Nombre visible.
    pub name: String,
    /// Si es tarjeta propia de un servicio sin etiqueta.
    pub own_card: bool,
    /// Si contiene la unidad propia protegida de podpot.
    pub protected: bool,
    /// Estado agregado honesto.
    pub state: String,
    /// Servicios que la componen, por identidad.
    pub service_ids: Vec<String>,
    /// Recursos referenciados por sus servicios, por identidad.
    pub resource_ids: Vec<String>,
    /// De esos, los compartidos con otras tarjetas.
    pub shared_resource_ids: Vec<String>,
    /// Resumen de política, mezclada dicha mezclada.
    pub auto_update_policy: PoliticaTarjeta,
    /// Servicios con actualización disponible vigente.
    pub update_available_services: Vec<String>,
    /// Servicios revertidos con bloqueo vigente.
    pub reverted_services: Vec<String>,
    /// Servicios en observación vigente.
    pub observed_services: Vec<String>,
    /// Cambio guardado aún no aplicado en la tarjeta.
    pub pending_change: CambioPendiente,
    /// Discrepancias de sus servicios, agregadas.
    pub discrepancies: Vec<Discrepancia>,
}

/// Un objeto de Podman sin archivo descubierto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Externo {
    /// Identidad: tipo y nombre o identificador real.
    pub id: String,
    /// Tipo: `container`, `volume`, `network` o `image`.
    pub kind: String,
    /// Nombre real, si lo tiene.
    pub name: String,
    /// Identificador real, si la API lo da.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_id: Option<String>,
    /// Estado real, si aplica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Imagen, para contenedores e imágenes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Archivos que lo referencian por nombre, si los hay.
    pub used_by: Vec<String>,
    /// Marca de sin Quadlet y demás discrepancias.
    pub discrepancies: Vec<Discrepancia>,
}

/// Un archivo presente en la raíz que podpot no gobierna.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoGobernado {
    /// Nombre de archivo.
    pub file_name: String,
    /// Ruta del archivo.
    pub path: String,
    /// `unsupported` o `excluded`.
    pub reason: String,
    /// Motivo en lenguaje llano.
    pub message: String,
}

/// La instantánea completa del modelo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstantaneaModelo {
    /// Cuándo se construyó, en segundos desde la época.
    pub generated_at: u64,
    /// Raíz descubierta.
    pub root: String,
    /// Salud de las tres capas.
    pub layers: Capas,
    /// Tarjetas por etiqueta y propias.
    pub cards: Vec<Tarjeta>,
    /// Servicios con sus tres verdades.
    pub services: Vec<Servicio>,
    /// Recursos sin dueña.
    pub resources: Vec<Recurso>,
    /// Objetos sin Quadlet, en solo lectura.
    pub externals: Vec<Externo>,
    /// Archivos no soportados o excluidos, visibles.
    pub unsupported_files: Vec<NoGobernado>,
    /// Todas las discrepancias, agregadas.
    pub discrepancies: Vec<Discrepancia>,
    /// La identidad propia resuelta contra esta foto: quién
    /// manda, qué se protege y si hay conflicto.
    pub self_identity: IdentidadResuelta,
}

/// Un bloqueo de foto completa para la limpieza.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BloqueoFoto {
    /// Código estable del bloqueo.
    pub code: String,
    /// Motivo en lenguaje llano, respaldo del servidor.
    pub message: String,
    /// Archivo que bloquea, si es uno.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Clave que bloquea, si el panel puede traducirla.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Argumento concreto que bloquea, sin su valor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub argument: Option<String>,
    /// Clase estable del motivo, si el panel la traduce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Un aviso de la foto de limpieza que no bloquea.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AvisoFoto {
    /// Código estable del aviso.
    pub code: String,
    /// Motivo en lenguaje llano, respaldo del servidor.
    pub message: String,
    /// Archivo que avisa.
    pub file_name: String,
    /// Clave que avisa.
    pub key: String,
    /// Argumento concreto que avisa, sin su valor.
    pub argument: String,
    /// Clase estable del motivo.
    pub reason: String,
}

/// La foto que la limpieza juzga: una sola lectura.
///
/// Instantánea e inventario salen de la misma construcción
/// y los bloqueos recogen lo que solo se ve en el
/// descubrimiento —no gobernados, inválidos y claves que
/// pueden referenciar sin modelar— para bloquear entero
/// dicho en vez de ofrecer una lista a medias.
#[derive(Debug, Clone)]
pub struct FotoParaLimpieza {
    /// La instantánea del modelo.
    pub instantanea: InstantaneaModelo,
    /// El inventario que la produjo, si Podman respondió.
    pub inventario: Option<Inventario>,
    /// Bloqueos de foto incompleta del descubrimiento.
    pub bloqueos: Vec<BloqueoFoto>,
    /// Avisos del descubrimiento que no bloquean.
    pub avisos: Vec<AvisoFoto>,
}

/// Un referenciado localizado en la instantánea por su tripleta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciadoResuelto {
    /// Entidad que lo declara.
    pub entity_id: String,
    /// La referencia ya resuelta contra el disco.
    pub referencia: Referencia,
    /// Tarjetas cuyos servicios usan el mismo destino.
    pub affected_cards: Vec<String>,
    /// Servicios que usan el mismo destino.
    pub affected_services: Vec<String>,
}

/// Busca un referenciado por entidad, clave y valor declarados.
///
/// Es la puerta del editor de referenciados: solo lo que un archivo
/// descubierto declara como referencia de sistema de archivos puede
/// abrirse, y las afectadas salen de todos los que usan el mismo
/// destino real, no solo de quien lo declara en esta petición.
pub fn buscar_referenciado(
    instantanea: &InstantaneaModelo,
    entity_id: &str,
    key: &str,
    value: &str,
) -> Option<ReferenciadoResuelto> {
    let referencia = instantanea
        .services
        .iter()
        .find(|servicio| servicio.id == entity_id)
        .and_then(|servicio| {
            servicio
                .references
                .iter()
                .find(|r| r.kind == "filesystem" && r.key == key && r.value == value)
        })
        .or_else(|| {
            instantanea
                .resources
                .iter()
                .find(|recurso| recurso.id == entity_id)
                .and_then(|recurso| {
                    recurso
                        .references
                        .iter()
                        .find(|r| r.kind == "filesystem" && r.key == key && r.value == value)
                })
        })?
        .clone();

    let destino = referencia
        .real_path
        .as_deref()
        .or(referencia.file_path.as_deref());
    let mismo_destino = |otra: &Referencia| {
        otra.kind == "filesystem"
            && destino.is_some()
            && otra.real_path.as_deref().or(otra.file_path.as_deref()) == destino
    };

    let mut tarjetas: Vec<String> = Vec::new();
    let mut servicios: Vec<String> = Vec::new();
    for servicio in &instantanea.services {
        if servicio.references.iter().any(&mismo_destino) {
            if !tarjetas.contains(&servicio.card_name) {
                tarjetas.push(servicio.card_name.clone());
            }
            if !servicios.contains(&servicio.id) {
                servicios.push(servicio.id.clone());
            }
        }
    }
    for recurso in &instantanea.resources {
        if recurso.references.iter().any(&mismo_destino) {
            for uso in &recurso.used_by {
                if !tarjetas.contains(&uso.card_name) {
                    tarjetas.push(uso.card_name.clone());
                }
                if !servicios.contains(&uso.service_id) {
                    servicios.push(uso.service_id.clone());
                }
            }
        }
    }
    tarjetas.sort();
    servicios.sort();

    Some(ReferenciadoResuelto {
        entity_id: entity_id.to_owned(),
        referencia,
        affected_cards: tarjetas,
        affected_services: servicios,
    })
}

/// Construye la instantánea pidiendo las tres capas de verdad.
///
/// Descubrir es lectura de disco y se hace en el sitio; systemd y
/// Podman se piden a la vez. Un fallo de cualquiera degrada su capa:
/// esta función no devuelve error por una capa caída.
pub async fn construir(
    config: &Config,
    systemd: &dyn SystemdClient,
    inventario: &dyn FuenteInventario,
) -> InstantaneaModelo {
    construir_con_inventario(config, systemd, inventario)
        .await
        .0
}

/// Como [`construir`], devolviendo también el inventario que
/// la produjo: quien aplica marcas de vuelta atrás necesita
/// saber si la anterior sigue en disco sin pedir otra foto.
pub async fn construir_con_inventario(
    config: &Config,
    systemd: &dyn SystemdClient,
    inventario: &dyn FuenteInventario,
) -> (InstantaneaModelo, Option<Inventario>) {
    let descubrimiento = descubrir(&config.quadlet_dir);
    let esperadas = unidades_esperadas(&descubrimiento);

    let (unidades, foto, temporizador) = tokio::join!(
        systemd.unidades_para_modelo(&esperadas),
        inventario.inventario(),
        systemd.temporizador()
    );

    let unidades = match unidades {
        Ok(unidades) => Ok(unidades),
        Err(error) => {
            tracing::warn!(%error, "la capa systemd del modelo no respondió");
            Err(())
        }
    };
    let foto = match foto {
        Ok(foto) => Ok(foto),
        Err(error) => {
            tracing::warn!(%error, "la capa Podman del modelo no respondió");
            Err(())
        }
    };
    // El aviso de política sale del estado real del
    // temporizador: activo no avisa y un bus caído dice
    // que no se conoce, sin inventar.
    let aviso_temporizador = match temporizador {
        Ok(estado) => estado.aviso_para_politica(),
        Err(error) => {
            tracing::warn!(%error, "el temporizador nativo no respondió");
            Some(AVISO_TEMPORIZADOR_DESCONOCIDO.to_owned())
        }
    };

    let inventario = foto.as_ref().ok().cloned();
    let identidad = identidad_de_la_foto(config, &descubrimiento, foto.as_ref().ok());
    let instantanea = construir_desde_identidad(
        descubrimiento,
        unidades,
        foto,
        &identidad,
        config.home_dir.as_deref(),
        config.runtime_dir.as_deref(),
        aviso_temporizador.as_deref(),
    );
    (instantanea, inventario)
}

/// Construye la foto de limpieza en una sola lectura.
pub async fn construir_para_limpieza(
    config: &Config,
    systemd: &dyn SystemdClient,
    inventario: &dyn FuenteInventario,
) -> FotoParaLimpieza {
    let descubrimiento = descubrir(&config.quadlet_dir);
    let mut bloqueos: Vec<BloqueoFoto> = Vec::new();
    for archivo in &descubrimiento.no_gobernados {
        bloqueos.push(BloqueoFoto {
            code: "unsupported_file".to_owned(),
            message: format!(
                "{} no se gobierna ({}): puede referenciar objetos que el modelo no resuelve y la limpieza no ofrece a ciegas",
                archivo.file_name, archivo.motivo
            ),
            file_name: Some(archivo.file_name.clone()),
            key: None,
            argument: None,
            reason: None,
        });
    }
    let mut avisos: Vec<AvisoFoto> = Vec::new();
    for archivo in &descubrimiento.archivos {
        if !archivo.es_valido() {
            bloqueos.push(BloqueoFoto {
                code: "invalid_file".to_owned(),
                message: format!(
                    "{} no parsea sin errores: sus referencias no son fiables para limpiar",
                    archivo.file_name
                ),
                file_name: Some(archivo.file_name.clone()),
                key: None,
                argument: None,
                reason: None,
            });
        }
        let datos = datos_de(archivo);
        for riesgo in &datos.riesgos_limpieza {
            let mensaje = match riesgo.motivo {
                MotivoRiesgoLimpieza::ClaveNoModelada => format!(
                    "{} declara {}=, que puede referenciar objetos sin que el modelo lo vea: la limpieza bloquea dicho",
                    archivo.file_name, riesgo.clave
                ),
                MotivoRiesgoLimpieza::ArgumentoNoPermitido => match &riesgo.argumento {
                    Some(argumento) => format!(
                        "{} declara PodmanArgs= con {argumento}, que no está en la lista cerrada de permitidos sin referencia: la limpieza bloquea dicho",
                        archivo.file_name
                    ),
                    None => format!(
                        "{} declara PodmanArgs= con un argumento posicional, que no está en la lista cerrada de permitidos sin referencia: la limpieza bloquea dicho",
                        archivo.file_name
                    ),
                },
                MotivoRiesgoLimpieza::ValorInvalido => format!(
                    "{} declara PodmanArgs= con {} de valor no válido para la lista cerrada de permitidos: la limpieza bloquea dicho",
                    archivo.file_name,
                    riesgo.argumento.as_deref().unwrap_or("un argumento")
                ),
                MotivoRiesgoLimpieza::TokenizacionDudosa => format!(
                    "{} declara PodmanArgs= con un valor que no se puede tokenizar sin adivinar: la limpieza bloquea dicho",
                    archivo.file_name
                ),
            };
            bloqueos.push(BloqueoFoto {
                code: if riesgo.clave == "PodmanArgs"
                    && riesgo.motivo != MotivoRiesgoLimpieza::ClaveNoModelada
                {
                    "unmodelled_podman_arg".to_owned()
                } else {
                    "unmodelled_reference".to_owned()
                },
                message: mensaje,
                file_name: Some(archivo.file_name.clone()),
                key: Some(riesgo.clave.clone()),
                argument: riesgo.argumento.clone(),
                reason: Some(riesgo.motivo.codigo().to_owned()),
            });
        }
        for aviso in &datos.avisos_limpieza {
            avisos.push(AvisoFoto {
                code: "podman_args_sys_admin".to_owned(),
                message: format!(
                    "{} declara PodmanArgs= con --cap-add=SYS_ADMIN: capacidad amplia enseñada como aviso, sin bloquear la limpieza",
                    archivo.file_name
                ),
                file_name: archivo.file_name.clone(),
                key: aviso.clave.clone(),
                argument: aviso.argumento.clone(),
                reason: "sys_admin_capability".to_owned(),
            });
        }
    }
    let esperadas = unidades_esperadas(&descubrimiento);
    let (unidades, foto) = tokio::join!(
        systemd.unidades_para_modelo(&esperadas),
        inventario.inventario()
    );
    let unidades = match unidades {
        Ok(unidades) => Ok(unidades),
        Err(error) => {
            tracing::warn!(%error, "la capa systemd del modelo no respondió");
            Err(())
        }
    };
    let (foto_para_modelo, inventario_real) = match foto {
        Ok(foto) => (Ok(foto.clone()), Some(foto)),
        Err(error) => {
            tracing::warn!(%error, "la capa Podman del modelo no respondió");
            (Err(()), None)
        }
    };
    let identidad = identidad_de_la_foto(config, &descubrimiento, inventario_real.as_ref());
    let instantanea = construir_desde_identidad(
        descubrimiento,
        unidades,
        foto_para_modelo,
        &identidad,
        config.home_dir.as_deref(),
        config.runtime_dir.as_deref(),
        Some(AVISO_TEMPORIZADOR_DESCONOCIDO),
    );
    FotoParaLimpieza {
        instantanea,
        inventario: inventario_real,
        bloqueos,
        avisos,
    }
}

/// La identidad propia resuelta contra una foto: declarada
/// cruzada con la detección por contenedor propio.
fn identidad_de_la_foto(
    config: &Config,
    descubrimiento: &Descubrimiento,
    inventario: Option<&Inventario>,
) -> IdentidadResuelta {
    let archivos: Vec<(String, String)> = descubrimiento
        .archivos
        .iter()
        .map(|archivo| {
            (
                archivo.file_name.clone(),
                unidad_esperada(archivo, &datos_de(archivo)),
            )
        })
        .collect();
    let (detectadas, motivo) = despliegue::detectar(
        inventario,
        config.contenedor_propio_id.as_deref(),
        &archivos,
    );
    despliegue::resolver(config.identidad_propia.as_ref(), detectadas, motivo)
}

/// Las unidades esperadas por los archivos descubiertos, válidas.
///
/// Son las que la lectura systemd tiene que traer aunque no sean
/// Quadlets reconocidas, para ver el choque de nombre.
fn unidades_esperadas(descubrimiento: &Descubrimiento) -> Vec<UnitName> {
    descubrimiento
        .archivos
        .iter()
        .filter_map(|archivo| {
            let datos = datos_de(archivo);
            UnitName::parse(&unidad_esperada(archivo, &datos)).ok()
        })
        .collect()
}

/// Los datos parseados de un archivo, o los vacíos si no se pudo leer.
fn datos_de(archivo: &ArchivoDescubierto) -> DatosParseados {
    archivo
        .parseo
        .as_ref()
        .map(|parseo| parseo.datos.clone())
        .unwrap_or_default()
}

/// La unidad esperada de un archivo: `ServiceName=` o el sufijo.
///
/// Un `ServiceName=` sin sufijo se completa con `.service`: la clave
/// nombra el servicio y el generador trabaja con unidades completas.
fn unidad_esperada(archivo: &ArchivoDescubierto, datos: &DatosParseados) -> String {
    if let Some(nombre) = &datos.service_name {
        let nombre = nombre.trim();
        if nombre.contains('.') {
            return nombre.to_owned();
        }
        return format!("{nombre}.service");
    }

    match archivo.tipo {
        TipoDescubierto::Container => format!("{}.service", archivo.stem),
        TipoDescubierto::Volume => format!("{}-volume.service", archivo.stem),
        TipoDescubierto::Network => format!("{}-network.service", archivo.stem),
        TipoDescubierto::Image => format!("{}-image.service", archivo.stem),
        TipoDescubierto::Build => format!("{}-build.service", archivo.stem),
    }
}

/// El nombre real esperado de un archivo, si su tipo tiene uno.
///
/// Contenedor, volumen y red salen de su clave personalizada o de
/// `systemd-<stem>`; imagen y build, de su imagen resultante
/// declarada.
fn nombre_real_esperado(archivo: &ArchivoDescubierto, datos: &DatosParseados) -> Option<String> {
    match archivo.tipo {
        TipoDescubierto::Container => Some(
            datos
                .container_name
                .clone()
                .unwrap_or_else(|| format!("systemd-{}", archivo.stem)),
        ),
        TipoDescubierto::Volume => Some(
            datos
                .volume_name
                .clone()
                .unwrap_or_else(|| format!("systemd-{}", archivo.stem)),
        ),
        TipoDescubierto::Network => Some(
            datos
                .network_name
                .clone()
                .unwrap_or_else(|| format!("systemd-{}", archivo.stem)),
        ),
        TipoDescubierto::Image | TipoDescubierto::Build => datos.imagen.clone(),
    }
}

/// Un archivo preparado para unirlo con las otras dos capas.
struct Preparado {
    /// El archivo descubierto.
    archivo: ArchivoDescubierto,
    /// Sus datos parseados, vacíos si no se pudo leer.
    datos: DatosParseados,
    /// Errores enseñables de descubrimiento y parseo.
    errores: Vec<String>,
    /// Unidad esperada.
    unidad: String,
    /// Si la unidad esperada es un nombre de unidad válido.
    unidad_valida: bool,
    /// Nombre real esperado.
    nombre_real: Option<String>,
    /// Referencias resueltas; se rellenan en la segunda pasada.
    referencias: Vec<Referencia>,
    /// Discrepancias acumuladas.
    discrepancias: Vec<Discrepancia>,
    /// Si un conflicto o un archivo inválido bloquea actuar.
    bloqueado: bool,
}

impl Preparado {
    /// La identidad del archivo.
    fn id(&self) -> &str {
        &self.archivo.file_name
    }

    /// Añade una discrepancia sobre este archivo.
    fn marcar(&mut self, code: &str, message: String, action: Option<&str>) {
        // Las marcas que impiden actuar con seguridad bloquean la
        // entidad: el PR de acciones no debe adivinar sobre un
        // conflicto, una referencia rota o una no soportada.
        if matches!(
            code,
            "name_conflict"
                | "ambiguous_reference"
                | "broken_reference"
                | "unsupported_reference"
                | "invalid_file"
        ) {
            self.bloqueado = true;
        }
        let sujeto = self.archivo.file_name.clone();
        self.discrepancias
            .push(Discrepancia::nueva(code, message, action, &sujeto));
    }
}

/// Construye la instantánea desde las tres capas ya leídas.
///
/// Es la puerta de las pruebas: descubrimiento de fixtures, unidades
/// de un doble e inventario fabricado, sin bus ni socket. `Err(())`
/// en una capa significa que no respondió; el motivo interno ya lo
/// registró quien la pidió y aquí solo se declara degradada.
pub fn construir_desde(
    descubrimiento: Descubrimiento,
    unidades: Result<Vec<UnidadCargada>, ()>,
    inventario: Result<Inventario, ()>,
    identidad_propia: Option<(&str, &str)>,
) -> InstantaneaModelo {
    construir_desde_con_home(
        descubrimiento,
        unidades,
        inventario,
        identidad_propia,
        None,
        Some(AVISO_TEMPORIZADOR_DESCONOCIDO),
    )
}

/// Como [`construir_desde`], con el HOME del despliegue para expandir
/// `%h` y `~` en las rutas referenciadas.
pub fn construir_desde_con_home(
    descubrimiento: Descubrimiento,
    unidades: Result<Vec<UnidadCargada>, ()>,
    inventario: Result<Inventario, ()>,
    identidad_propia: Option<(&str, &str)>,
    home: Option<&Path>,
    aviso_temporizador: Option<&str>,
) -> InstantaneaModelo {
    construir_desde_con_home_y_runtime(
        descubrimiento,
        unidades,
        inventario,
        identidad_propia,
        home,
        None,
        aviso_temporizador,
    )
}

/// Como [`construir_desde_con_home`], con el directorio de
/// ejecución del despliegue para expandir `%t`.
pub fn construir_desde_con_home_y_runtime(
    descubrimiento: Descubrimiento,
    unidades: Result<Vec<UnidadCargada>, ()>,
    inventario: Result<Inventario, ()>,
    identidad_propia: Option<(&str, &str)>,
    home: Option<&Path>,
    runtime: Option<&Path>,
    aviso_temporizador: Option<&str>,
) -> InstantaneaModelo {
    let declarada = identidad_propia.map(|(unit, quadlet)| IdentidadPropia {
        unit: unit.to_owned(),
        quadlet: quadlet.to_owned(),
    });
    let identidad = IdentidadResuelta::solo_declarada(declarada.as_ref());
    construir_desde_identidad(
        descubrimiento,
        unidades,
        inventario,
        &identidad,
        home,
        runtime,
        aviso_temporizador,
    )
}

/// La construcción con la identidad ya resuelta contra la foto.
fn construir_desde_identidad(
    descubrimiento: Descubrimiento,
    unidades: Result<Vec<UnidadCargada>, ()>,
    inventario: Result<Inventario, ()>,
    identidad: &IdentidadResuelta,
    home: Option<&Path>,
    runtime: Option<&Path>,
    aviso_temporizador: Option<&str>,
) -> InstantaneaModelo {
    let raiz = descubrimiento.raiz.clone();

    let capa_archivos = match &descubrimiento.error_raiz {
        None => SaludCapa::ok(),
        Some(error) => SaludCapa::degradada(&error.to_string()),
    };
    let capa_systemd = if unidades.is_ok() {
        SaludCapa::ok()
    } else {
        SaludCapa::degradada(
            "systemd no respondió: el estado de las unidades no se conoce y no se inventa",
        )
    };
    let capa_podman = if inventario.is_ok() {
        SaludCapa::ok()
    } else {
        SaludCapa::degradada(
            "Podman no respondió: la realidad de contenedores y recursos no se conoce y no se inventa",
        )
    };

    let unidades = unidades.unwrap_or_default();
    let inventario = inventario.unwrap_or_default();
    let systemd_ok = capa_systemd.esta_ok();
    let podman_ok = capa_podman.esta_ok();

    let mut preparados: Vec<Preparado> = descubrimiento
        .archivos
        .into_iter()
        .map(|archivo| {
            let datos = datos_de(&archivo);
            let mut errores: Vec<String> =
                archivo.errores.iter().map(ToString::to_string).collect();
            if let Some(parseo) = &archivo.parseo {
                errores.extend(parseo.errores.iter().map(ToString::to_string));
            }
            let unidad = unidad_esperada(&archivo, &datos);
            let unidad_valida = UnitName::parse(&unidad).is_ok();
            let nombre_real = nombre_real_esperado(&archivo, &datos);
            let bloqueado = !errores.is_empty() || !unidad_valida;

            Preparado {
                archivo,
                datos,
                errores,
                unidad,
                unidad_valida,
                nombre_real,
                referencias: Vec::new(),
                discrepancias: Vec::new(),
                bloqueado,
            }
        })
        .collect();

    marcar_conflictos(&mut preparados);
    resolver_referencias(
        &mut preparados,
        &inventario,
        podman_ok,
        &raiz,
        home,
        runtime,
    );

    // Objetos reclamados por algún archivo o declaración: lo que no
    // esté aquí y esté en el inventario es externo.
    let reclamados = objetos_reclamados(&preparados, &inventario, podman_ok);

    let mut servicios: Vec<Servicio> = Vec::new();
    let mut recursos: Vec<Recurso> = Vec::new();

    // El grafo de uso se calcula antes de consumir los preparados:
    // quién usa cada recurso sale de las referencias de los servicios.
    let usos = usos_de_recursos(&preparados);

    for preparado in preparados {
        if preparado.archivo.tipo.es_servicio() {
            servicios.push(construir_servicio(
                preparado,
                &unidades,
                &inventario,
                systemd_ok,
                podman_ok,
                &raiz,
                identidad,
                aviso_temporizador,
            ));
        } else {
            recursos.push(construir_recurso(
                preparado,
                &unidades,
                &inventario,
                systemd_ok,
                podman_ok,
                &raiz,
                &usos,
            ));
        }
    }

    marcar_pendientes_de_recursos(&servicios, &mut recursos);
    let tarjetas = construir_tarjetas(&servicios, &recursos);
    let externos = construir_externos(&inventario, podman_ok, &reclamados, &servicios, &recursos);

    let mut discrepancias: Vec<Discrepancia> = Vec::new();
    if let Some(mensaje) = &capa_archivos.message {
        discrepancias.push(Discrepancia::nueva(
            "layer_unavailable",
            mensaje.clone(),
            Some("crear el directorio de Quadlets o revisar su permiso de lectura"),
            "files",
        ));
    }
    if let Some(mensaje) = &capa_systemd.message {
        discrepancias.push(Discrepancia::nueva(
            "layer_unavailable",
            mensaje.clone(),
            Some("revisar el bus de usuario de systemd"),
            "systemd",
        ));
    }
    if let Some(mensaje) = &capa_podman.message {
        discrepancias.push(Discrepancia::nueva(
            "layer_unavailable",
            mensaje.clone(),
            Some("arrancar el socket de Podman del usuario"),
            "podman",
        ));
    }
    discrepancias.extend(
        servicios
            .iter()
            .flat_map(|servicio| servicio.discrepancies.iter().cloned()),
    );
    discrepancias.extend(
        recursos
            .iter()
            .flat_map(|recurso| recurso.discrepancies.iter().cloned()),
    );
    discrepancias.extend(
        externos
            .iter()
            .flat_map(|externo| externo.discrepancies.iter().cloned()),
    );

    InstantaneaModelo {
        generated_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duracion| duracion.as_secs())
            .unwrap_or_default(),
        root: raiz.display().to_string(),
        layers: Capas {
            files: capa_archivos,
            systemd: capa_systemd,
            podman: capa_podman,
        },
        cards: tarjetas,
        services: servicios,
        resources: recursos,
        externals: externos,
        unsupported_files: descubrimiento
            .no_gobernados
            .into_iter()
            .map(|archivo| NoGobernado {
                file_name: archivo.file_name,
                path: archivo.ruta.display().to_string(),
                reason: match archivo.motivo {
                    crate::quadlet::discovery::MotivoNoGobernado::TipoNoSoportado => {
                        "unsupported".to_owned()
                    }
                    crate::quadlet::discovery::MotivoNoGobernado::PlantillaOInstancia => {
                        "excluded".to_owned()
                    }
                },
                message: archivo.motivo.to_string(),
            })
            .collect(),
        discrepancies: discrepancias,
        self_identity: identidad.clone(),
    }
}

/// Marca los conflictos de nombre: misma unidad o mismo nombre real.
///
/// Dos archivos que reclaman lo mismo quedan bloqueados los dos: el
/// modelo enseña el conflicto y no elige ganador en silencio.
fn marcar_conflictos(preparados: &mut [Preparado]) {
    let mut por_unidad: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut por_nombre: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();

    for preparado in preparados.iter() {
        por_unidad
            .entry(preparado.unidad.clone())
            .or_default()
            .push(preparado.id().to_owned());
        if let Some(nombre) = &preparado.nombre_real {
            let categoria = match preparado.archivo.tipo {
                TipoDescubierto::Image | TipoDescubierto::Build => "image".to_owned(),
                tipo => tipo.extension().to_owned(),
            };
            let clave = if categoria == "image" {
                normalizar_imagen(nombre)
            } else {
                nombre.clone()
            };
            por_nombre
                .entry((categoria, clave))
                .or_default()
                .push(preparado.id().to_owned());
        }
    }

    for preparado in preparados.iter_mut() {
        if let Some(otros) = por_unidad.get(&preparado.unidad).filter(|v| v.len() > 1) {
            preparado.bloqueado = true;
            preparado.marcar(
                "name_conflict",
                format!(
                    "la unidad {} la reclaman varios archivos ({}): systemd solo puede cargar una",
                    preparado.unidad,
                    otros.join(", ")
                ),
                Some("renombrar un archivo o cambiar su ServiceName= y hacer daemon-reload"),
            );
        }
        if let Some(nombre) = preparado.nombre_real.clone() {
            let categoria = match preparado.archivo.tipo {
                TipoDescubierto::Image | TipoDescubierto::Build => "image".to_owned(),
                tipo => tipo.extension().to_owned(),
            };
            let clave = if categoria == "image" {
                normalizar_imagen(&nombre)
            } else {
                nombre.clone()
            };
            if let Some(otros) = por_nombre.get(&(categoria, clave)).filter(|v| v.len() > 1) {
                preparado.bloqueado = true;
                preparado.marcar(
                    "name_conflict",
                    format!(
                        "el nombre real {nombre} lo reclaman varios archivos ({}): Podman solo puede tener uno",
                        otros.join(", ")
                    ),
                    Some("cambiar el nombre personalizado de uno de los archivos"),
                );
            }
        }
        if !preparado.unidad_valida {
            preparado.marcar(
                "name_conflict",
                format!(
                    "la unidad esperada {} no es un nombre de unidad válido",
                    preparado.unidad
                ),
                Some("corregir ServiceName= en el archivo"),
            );
        }
        if let Some(nombre) = &preparado.nombre_real {
            let es_imagen = matches!(
                preparado.archivo.tipo,
                TipoDescubierto::Image | TipoDescubierto::Build
            );
            if !es_imagen
                && (nombre.is_empty()
                    || nombre.contains('/')
                    || nombre.chars().any(|c| c.is_whitespace() || c.is_control()))
            {
                preparado.bloqueado = true;
                preparado.marcar(
                    "name_conflict",
                    format!("el nombre real {nombre} no es válido para Podman"),
                    Some("corregir el nombre personalizado en el archivo"),
                );
            }
        }
    }
}

/// Normaliza una referencia de imagen para compararla.
///
/// `nginx`, `nginx:latest` y `docker.io/library/nginx:latest` son la
/// misma imagen a efectos de enlace; sin normalizar, la referencia a
/// un `.image` declarado se perdería por la forma de escribirla.
pub(crate) fn normalizar_imagen(imagen: &str) -> String {
    let imagen = imagen.trim();
    let sin_registro = imagen
        .strip_prefix("docker.io/library/")
        .or_else(|| imagen.strip_prefix("docker.io/"))
        .or_else(|| imagen.strip_prefix("localhost/"))
        .unwrap_or(imagen);

    if sin_registro.contains('@') {
        return sin_registro.to_owned();
    }

    let ultimo = sin_registro.rsplit('/').next().unwrap_or(sin_registro);
    if ultimo.contains(':') {
        sin_registro.to_owned()
    } else {
        format!("{sin_registro}:latest")
    }
}

/// Los índices de resolución que comparten todas las referencias.
struct Indices {
    /// Archivo gobernado por nombre de archivo.
    por_archivo: BTreeMap<String, TipoDescubierto>,
    /// Recursos por tipo y nombre real esperado.
    recursos_por_nombre: BTreeMap<(&'static str, String), Vec<String>>,
    /// Recursos de imagen por imagen resultante normalizada.
    imagenes_declaradas: BTreeMap<String, Vec<String>>,
    /// Archivo por unidad esperada.
    por_unidad: BTreeMap<String, String>,
    /// Quadlet descubierto por ruta real, para que una referencia de
    /// archivo que apunta a uno no se salte su pipeline.
    por_ruta_real: BTreeMap<PathBuf, String>,
}

/// Resuelve las referencias declaradas de cada archivo.
///
/// Segunda pasada: primero se indexa lo declarado y después cada
/// referencia se enlaza, se marca externa, rota, no soportada o
/// ambigua. Nada se elige en silencio cuando hay varios candidatos.
fn resolver_referencias(
    preparados: &mut [Preparado],
    inventario: &Inventario,
    podman_ok: bool,
    raiz: &Path,
    home: Option<&Path>,
    runtime: Option<&Path>,
) {
    let mut indices = Indices {
        por_archivo: BTreeMap::new(),
        recursos_por_nombre: BTreeMap::new(),
        imagenes_declaradas: BTreeMap::new(),
        por_unidad: BTreeMap::new(),
        por_ruta_real: BTreeMap::new(),
    };

    for preparado in preparados.iter() {
        if let Ok(real) = preparado.archivo.ruta.canonicalize() {
            indices
                .por_ruta_real
                .insert(real, preparado.id().to_owned());
        }
        indices
            .por_archivo
            .insert(preparado.id().to_owned(), preparado.archivo.tipo);
        indices
            .por_unidad
            .entry(preparado.unidad.clone())
            .or_insert_with(|| preparado.id().to_owned());
        if !preparado.archivo.tipo.es_servicio()
            && let Some(nombre) = &preparado.nombre_real
        {
            indices
                .recursos_por_nombre
                .entry((preparado.archivo.tipo.extension(), nombre.clone()))
                .or_default()
                .push(preparado.id().to_owned());
            if matches!(
                preparado.archivo.tipo,
                TipoDescubierto::Image | TipoDescubierto::Build
            ) {
                indices
                    .imagenes_declaradas
                    .entry(normalizar_imagen(nombre))
                    .or_default()
                    .push(preparado.id().to_owned());
            }
        }
    }

    for preparado in preparados.iter_mut() {
        let declaradas = preparado.datos.referencias.clone();
        for declarada in declaradas {
            let contexto = ContextoResolucion {
                indices: &indices,
                raiz,
                home,
                runtime,
            };
            let referencia = resolver_una(
                preparado,
                &declarada.clave,
                &declarada.valor,
                &contexto,
                inventario,
                podman_ok,
            );
            preparado.referencias.push(referencia);
        }

        // La imagen declarada es también una referencia: a un recurso
        // de imagen si coincide con su resultante, o al registro.
        if preparado.archivo.tipo.es_servicio()
            && let Some(imagen) = preparado.datos.imagen.clone()
        {
            let referencia = resolver_imagen(preparado, &imagen, &indices, inventario, podman_ok);
            preparado.referencias.push(referencia);
        }

        // Dependencias de unidad que implican uso de un recurso.
        let dependencias = preparado.datos.dependencias.clone();
        for dependencia in dependencias {
            if !matches!(
                dependencia.clave.as_str(),
                "Requires" | "Wants" | "BindsTo" | "PartOf"
            ) {
                continue;
            }
            for unidad in dependencia.valor.split_whitespace() {
                if let Some(destino) = indices.por_unidad.get(unidad)
                    && destino != preparado.id()
                {
                    let mut referencia =
                        referencia_base(&dependencia.clave, unidad, "unit_dependency", "file");
                    referencia.target_id = Some(destino.clone());
                    referencia.target_name = Some(unidad.to_owned());
                    preparado.referencias.push(referencia);
                }
            }
        }
    }
}

/// Una referencia base con lo común ya puesto.
fn referencia_base(clave: &str, valor: &str, kind: &str, resolution: &str) -> Referencia {
    Referencia {
        key: clave.to_owned(),
        value: valor.to_owned(),
        kind: kind.to_owned(),
        resolution: resolution.to_owned(),
        target_id: None,
        target_name: None,
        by_name: false,
        file_path: None,
        real_path: None,
        editable: false,
        unavailable_reason: None,
        missing_mount: None,
        size: None,
        modified_at: None,
    }
}

/// Lo que la resolución de referencias necesita además de la
/// declaración: índices del descubrimiento, raíz y HOME.
struct ContextoResolucion<'a> {
    indices: &'a Indices,
    raiz: &'a Path,
    home: Option<&'a Path>,
    runtime: Option<&'a Path>,
}

/// Resuelve una referencia declarada concreta.
fn resolver_una(
    preparado: &mut Preparado,
    clave: &str,
    valor: &str,
    contexto: &ContextoResolucion<'_>,
    inventario: &Inventario,
    podman_ok: bool,
) -> Referencia {
    match clave {
        "Pod" => {
            preparado.marcar(
                "unsupported_reference",
                format!(
                    "la referencia Pod={valor} no está soportada: los pods quedan fuera del gobierno de podpot"
                ),
                Some("quitar Pod= y agrupar con Label=podpot.stack y una red compartida"),
            );
            let mut referencia = referencia_base(clave, valor, "unsupported", "unsupported");
            referencia.target_name = Some(valor.to_owned());
            referencia
        }
        "Network" => resolver_red(preparado, valor, contexto.indices, inventario, podman_ok),
        "Volume" => resolver_volumen(preparado, valor, contexto, inventario, podman_ok),
        "EnvironmentFile" | "AuthFile" | "File" | "Secret" | "Mount" => {
            resolver_archivo_sistema(preparado, clave, valor, contexto)
        }
        _ => referencia_base(clave, valor, "filesystem", "system"),
    }
}

/// Resuelve un `Network=`: archivo, nombre crudo, sistema o rota.
fn resolver_red(
    preparado: &mut Preparado,
    valor: &str,
    indices: &Indices,
    inventario: &Inventario,
    podman_ok: bool,
) -> Referencia {
    // Las opciones van tras el primer `:`; el nombre es lo de antes.
    let nombre = valor.split(':').next().unwrap_or(valor).trim();

    if nombre == "container" || nombre == "ns" {
        let mut referencia = referencia_base("Network", valor, "external_object", "system");
        referencia.target_name = Some(valor.trim().to_owned());
        return referencia;
    }

    if matches!(
        nombre,
        "host" | "none" | "private" | "slirp4netns" | "pasta" | "bridge"
    ) || nombre.starts_with("slirp4netns:")
        || nombre.starts_with("pasta:")
    {
        let mut referencia = referencia_base("Network", valor, "external_object", "system");
        referencia.target_name = Some(nombre.to_owned());
        return referencia;
    }

    if nombre.ends_with(".network") {
        return resolver_por_archivo(
            preparado,
            "Network",
            valor,
            nombre,
            TipoDescubierto::Network,
            indices,
        );
    }

    resolver_por_nombre(
        preparado,
        "Network",
        valor,
        nombre,
        TipoDescubierto::Network,
        indices,
        inventario.redes.iter().any(|red| red.nombre == nombre),
        podman_ok,
        true,
    )
}

/// Resuelve un `Volume=`: archivo, nombre crudo, montaje o anónimo.
fn resolver_volumen(
    preparado: &mut Preparado,
    valor: &str,
    contexto: &ContextoResolucion<'_>,
    inventario: &Inventario,
    podman_ok: bool,
) -> Referencia {
    let indices = contexto.indices;
    // Sin `:` es un volumen anónimo sobre la ruta destino: no hay
    // fuente que resolver ni ruta del anfitrión que juzgar.
    if !valor.contains(':') {
        let mut referencia = referencia_base("Volume", valor, "external_object", "system");
        referencia.target_name = Some(valor.trim().to_owned());
        return referencia;
    }

    let fuente = valor.split(':').next().unwrap_or(valor).trim();

    // Con fuente de ruta es un montaje del sistema de archivos.
    if es_ruta(fuente) {
        return resolver_ruta(preparado, "Volume", valor, fuente, contexto, false);
    }

    if fuente.ends_with(".volume") {
        return resolver_por_archivo(
            preparado,
            "Volume",
            valor,
            fuente,
            TipoDescubierto::Volume,
            indices,
        );
    }

    // Un volumen nombrado que aún no existe lo crea Podman al
    // arrancar: es externo pendiente, no referencia rota.
    resolver_por_nombre(
        preparado,
        "Volume",
        valor,
        fuente,
        TipoDescubierto::Volume,
        indices,
        inventario
            .volumenes
            .iter()
            .any(|volumen| volumen.nombre == fuente),
        podman_ok,
        false,
    )
}

/// ¿El valor parece una ruta y no un nombre?
fn es_ruta(valor: &str) -> bool {
    valor.starts_with('/')
        || valor.starts_with("./")
        || valor.starts_with("../")
        || valor.starts_with("~/")
        || valor.starts_with('%')
        || valor == "."
        || valor == ".."
}

/// Resuelve una referencia por archivo Quadlet.
fn resolver_por_archivo(
    preparado: &mut Preparado,
    clave: &str,
    valor: &str,
    archivo: &str,
    tipo: TipoDescubierto,
    indices: &Indices,
) -> Referencia {
    match indices.por_archivo.get(archivo) {
        Some(encontrado) if *encontrado == tipo => {
            let mut referencia = referencia_base(clave, valor, "resource", "file");
            referencia.target_id = Some(archivo.to_owned());
            referencia.target_name = Some(archivo.to_owned());
            referencia
        }
        _ => {
            preparado.marcar(
                "broken_reference",
                format!(
                    "la referencia {clave}={valor} nombra {archivo}, que no está descubierto en la raíz"
                ),
                Some("crear el archivo referenciado en la raíz o corregir la referencia"),
            );
            let mut referencia = referencia_base(clave, valor, "resource", "broken");
            referencia.target_name = Some(archivo.to_owned());
            referencia
        }
    }
}

/// Resuelve una referencia por nombre crudo contra recursos y externos.
#[allow(clippy::too_many_arguments)]
fn resolver_por_nombre(
    preparado: &mut Preparado,
    clave: &str,
    valor: &str,
    nombre: &str,
    tipo: TipoDescubierto,
    indices: &Indices,
    existe_externo: bool,
    podman_ok: bool,
    rota_si_ausente: bool,
) -> Referencia {
    let candidatos = indices
        .recursos_por_nombre
        .get(&(tipo.extension(), nombre.to_owned()))
        .cloned()
        .unwrap_or_default();

    match candidatos.as_slice() {
        [unico] => {
            preparado.marcar(
                "reference_by_name",
                format!(
                    "la referencia {clave}={valor} enlaza por nombre con {unico}, pero no crea dependencia en systemd: el orden de arranque no queda garantizado, aunque la limpieza lo protege por esta referencia"
                ),
                Some("referenciar el archivo Quadlet en vez del nombre crudo"),
            );
            let mut referencia = referencia_base(clave, valor, "resource", "by_name");
            referencia.target_id = Some(unico.clone());
            referencia.target_name = Some(nombre.to_owned());
            referencia.by_name = true;
            referencia
        }
        [] => {
            if existe_externo || !rota_si_ausente {
                let mut referencia = referencia_base(clave, valor, "external_object", "external");
                referencia.target_name = Some(nombre.to_owned());
                referencia
            } else if podman_ok {
                preparado.marcar(
                    "broken_reference",
                    format!(
                        "la referencia {clave}={valor} nombra {nombre}, que no es un recurso declarado ni existe en Podman"
                    ),
                    Some("crear el recurso o corregir el nombre"),
                );
                let mut referencia = referencia_base(clave, valor, "resource", "broken");
                referencia.target_name = Some(nombre.to_owned());
                referencia
            } else {
                // Sin capa Podman no se puede decir que esté rota.
                let mut referencia = referencia_base(clave, valor, "external_object", "external");
                referencia.target_name = Some(nombre.to_owned());
                referencia
            }
        }
        varios => {
            preparado.bloqueado = true;
            preparado.marcar(
                "ambiguous_reference",
                format!(
                    "la referencia {clave}={valor} coincide con varios recursos ({}) y no se elige ninguno en silencio",
                    varios.join(", ")
                ),
                Some("resolver el conflicto de nombre entre esos archivos"),
            );
            let mut referencia = referencia_base(clave, valor, "resource", "ambiguous");
            referencia.target_name = Some(nombre.to_owned());
            referencia.by_name = true;
            referencia
        }
    }
}

/// Resuelve la imagen declarada de un servicio.
fn resolver_imagen(
    preparado: &mut Preparado,
    imagen: &str,
    indices: &Indices,
    inventario: &Inventario,
    podman_ok: bool,
) -> Referencia {
    if imagen.ends_with(".image") || imagen.ends_with(".build") {
        let tipo = if imagen.ends_with(".image") {
            TipoDescubierto::Image
        } else {
            TipoDescubierto::Build
        };
        return resolver_por_archivo(preparado, "Image", imagen, imagen, tipo, indices);
    }

    let candidatos = indices
        .imagenes_declaradas
        .get(&normalizar_imagen(imagen))
        .cloned()
        .unwrap_or_default();

    match candidatos.as_slice() {
        [unico] => {
            let mut referencia = referencia_base("Image", imagen, "resource", "file");
            referencia.target_id = Some(unico.clone());
            referencia.target_name = Some(imagen.to_owned());
            referencia
        }
        [] => {
            let presente = podman_ok
                && inventario
                    .imagenes
                    .iter()
                    .any(|real| imagen_coincide(real, imagen));
            let mut referencia = referencia_base(
                "Image",
                imagen,
                "registry_image",
                if presente { "external" } else { "registry" },
            );
            referencia.target_name = Some(imagen.to_owned());
            referencia
        }
        varios => {
            preparado.bloqueado = true;
            preparado.marcar(
                "ambiguous_reference",
                format!(
                    "la imagen {imagen} coincide con varios recursos declarados ({}) y no se elige ninguno en silencio",
                    varios.join(", ")
                ),
                Some("resolver el conflicto de nombre entre esos archivos"),
            );
            let mut referencia = referencia_base("Image", imagen, "resource", "ambiguous");
            referencia.target_name = Some(imagen.to_owned());
            referencia
        }
    }
}

/// ¿Una imagen real responde a la referencia declarada?
pub(crate) fn imagen_coincide(real: &crate::podman::ImagenReal, declarada: &str) -> bool {
    let buscada = normalizar_imagen(declarada);
    real.etiquetas_repo
        .iter()
        .any(|etiqueta| normalizar_imagen(etiqueta) == buscada)
        || real.digests.iter().any(|digest| {
            digest == declarada
                || digest
                    .rsplit('@')
                    .next()
                    .is_some_and(|parte| parte == declarada)
        })
        || real.id == declarada
        || real
            .id
            .strip_prefix("sha256:")
            .is_some_and(|sin| declarada.strip_prefix("sha256:").unwrap_or(declarada) == sin)
}

/// El identificador de la imagen que resuelve una referencia.
///
/// Es el id de imagen del inventario, no el digest de
/// repositorio: una imagen construida en casa puede no tener
/// digest de registro y su id sí cambia al reconstruir. Si
/// varias imágenes casan, no se elige ninguna en silencio:
/// `None`, no comprobable, como manda el modelo.
pub(crate) fn identificador_resuelto(inventario: &Inventario, declarada: &str) -> Option<String> {
    let mut casan = inventario
        .imagenes
        .iter()
        .filter(|imagen| imagen_coincide(imagen, declarada));
    let primera = casan.next()?;
    if casan.next().is_some() {
        return None;
    }
    Some(primera.id.clone())
}

/// Resuelve una referencia a archivo del sistema.
fn resolver_archivo_sistema(
    preparado: &mut Preparado,
    clave: &str,
    valor: &str,
    contexto: &ContextoResolucion<'_>,
) -> Referencia {
    // `Mount=` lleva pares clave=valor; la fuente es lo referenciado.
    if clave == "Mount" {
        let fuente = valor
            .split(',')
            .find_map(|parte| parte.trim().strip_prefix("source="))
            .or_else(|| {
                valor
                    .split(',')
                    .find_map(|parte| parte.trim().strip_prefix("src="))
            });
        return match fuente {
            Some(fuente) if es_ruta(fuente) => {
                resolver_ruta(preparado, clave, valor, fuente, contexto, false)
            }
            Some(fuente) => {
                let mut referencia = referencia_base(clave, valor, "external_object", "external");
                referencia.target_name = Some(fuente.to_owned());
                referencia
            }
            None => referencia_base(clave, valor, "filesystem", "system"),
        };
    }

    // El `File=` de un build puede ser una URL: no es ruta local.
    if valor.starts_with("http://") || valor.starts_with("https://") {
        let mut referencia = referencia_base(clave, valor, "external_object", "external");
        referencia.target_name = Some(valor.to_owned());
        return referencia;
    }

    // Un secreto por nombre no es una ruta: se enseña sin juzgarlo.
    // Con opciones tras la coma, lo referenciado es lo de antes.
    if clave == "Secret" {
        let fuente = valor.split(',').next().unwrap_or(valor).trim();
        if !fuente.contains('/') && !es_ruta(fuente) {
            let mut referencia = referencia_base(clave, valor, "external_object", "system");
            referencia.target_name = Some(fuente.to_owned());
            return referencia;
        }
        return resolver_ruta(preparado, clave, valor, fuente, contexto, false);
    }

    // El `-` inicial de EnvironmentFile= hace el archivo opcional.
    let (ruta, opcional) = match valor.strip_prefix('-') {
        Some(resto) if clave == "EnvironmentFile" => (resto, true),
        _ => (valor, false),
    };

    resolver_ruta(preparado, clave, valor, ruta, contexto, opcional)
}

/// Expande una ruta declarada a absoluta, o dice por qué no puede.
///
/// `%h` y `~` salen del HOME del despliegue, `%t` de su
/// directorio de ejecución, `%%` es un porcentaje literal y un
/// relativo se resuelve contra la raíz. Cualquier otro
/// especificador no se adivina, ni `%h` o `%t` sin el dato que
/// los expande: el motivo viaja a la ficha.
fn expandir_ruta(
    ruta: &str,
    raiz: &Path,
    home: Option<&Path>,
    runtime: Option<&Path>,
) -> Result<PathBuf, String> {
    let ruta = ruta.trim();
    let mut expandida = String::new();
    let mut resto = ruta;

    if let Some(tras) = resto.strip_prefix('~') {
        if tras.is_empty() || tras.starts_with('/') {
            let Some(home) = home else {
                return Err("usa ~ pero el despliegue no declara HOME para expandirlo".to_owned());
            };
            expandida.push_str(&home.display().to_string());
            resto = tras;
        } else {
            return Err("usa ~ de otro usuario y podpot no lo adivina".to_owned());
        }
    }

    let mut caracteres = resto.chars().peekable();
    while let Some(caracter) = caracteres.next() {
        if caracter != '%' {
            expandida.push(caracter);
            continue;
        }
        match caracteres.next() {
            Some('%') => expandida.push('%'),
            Some('h') => {
                let Some(home) = home else {
                    return Err(
                        "usa %h pero el despliegue no declara HOME para expandirlo".to_owned()
                    );
                };
                expandida.push_str(&home.display().to_string());
            }
            Some('t') => {
                let Some(runtime) = runtime else {
                    return Err(
                        "usa %t pero el despliegue no declara directorio de ejecución para expandirlo"
                            .to_owned(),
                    );
                };
                expandida.push_str(&runtime.display().to_string());
            }
            Some(otro) => {
                return Err(format!(
                    "usa el especificador %{otro}, que podpot no sabe expandir"
                ));
            }
            None => return Err("termina en un % suelto que no se puede expandir".to_owned()),
        }
    }

    let camino = PathBuf::from(expandida);
    let absoluta = if camino.is_absolute() {
        camino
    } else {
        raiz.join(camino)
    };
    Ok(normalizar_lexico(&absoluta))
}

/// Normaliza `.` y `..` sin tocar el disco ni seguir enlaces.
fn normalizar_lexico(ruta: &Path) -> PathBuf {
    let mut salida = PathBuf::new();
    for componente in ruta.components() {
        match componente {
            Component::RootDir => salida.push("/"),
            Component::CurDir => {}
            Component::ParentDir => {
                salida.pop();
            }
            Component::Normal(parte) => salida.push(parte),
            Component::Prefix(prefijo) => salida.push(prefijo.as_os_str()),
        }
    }
    if salida.as_os_str().is_empty() {
        salida.push("/");
    }
    salida
}

/// La clase de lo que no es archivo regular, en lenguaje llano.
fn clase_no_regular(tipo: std::fs::FileType) -> &'static str {
    if tipo.is_dir() {
        "un directorio"
    } else if tipo.is_symlink() {
        "un enlace simbólico sin destino regular"
    } else {
        "algo que no es un archivo regular"
    }
}

/// Juzga una ruta referenciada contra el disco visible.
///
/// Accesible y editable si el destino real es un archivo regular,
/// esté donde esté: no hay valla de raíz ni de HOME. No regular si
/// existe y no lo es. Rota si falta con el padre presente. No
/// accesible si ni el padre existe —con el montaje exacto del padre—
/// o si los permisos lo impiden. Un destino que es un Quadlet
/// descubierto se enseña accesible pero no editable por esta vía.
#[allow(clippy::too_many_arguments)]
fn resolver_ruta(
    preparado: &mut Preparado,
    clave: &str,
    valor: &str,
    ruta: &str,
    contexto: &ContextoResolucion<'_>,
    opcional: bool,
) -> Referencia {
    let indices = contexto.indices;
    let mut referencia = referencia_base(clave, valor, "filesystem", "accessible");
    referencia.target_name = Some(ruta.to_owned());

    let absoluta = match expandir_ruta(ruta, contexto.raiz, contexto.home, contexto.runtime) {
        Ok(absoluta) => absoluta,
        Err(motivo) => {
            referencia.resolution = "inaccessible".to_owned();
            referencia.unavailable_reason = Some(motivo.clone());
            preparado.marcar(
                "inaccessible_reference",
                format!("la referencia {clave}={valor} {motivo}"),
                Some("corregir la ruta o declarar el HOME y el directorio de ejecución del despliegue"),
            );
            return referencia;
        }
    };
    referencia.file_path = Some(absoluta.display().to_string());

    let metadatos_enlace = match std::fs::symlink_metadata(&absoluta) {
        Ok(metadatos) => metadatos,
        Err(causa) if causa.kind() == std::io::ErrorKind::NotFound => {
            let padre = absoluta.parent().map(Path::to_path_buf);
            let padre_es_directorio = padre
                .as_deref()
                .is_some_and(|padre| std::fs::metadata(padre).is_ok_and(|m| m.is_dir()));
            if padre_es_directorio {
                referencia.resolution = "broken".to_owned();
                referencia.unavailable_reason = Some(if opcional {
                    "el archivo opcional no existe".to_owned()
                } else {
                    "el archivo referenciado no existe".to_owned()
                });
                if !opcional {
                    preparado.marcar(
                        "broken_reference",
                        format!(
                            "la referencia {clave}={valor} nombra {}, que no existe",
                            absoluta.display()
                        ),
                        Some("crear el archivo referenciado o corregir la ruta"),
                    );
                }
            } else {
                referencia.resolution = "inaccessible".to_owned();
                let padre = padre.unwrap_or_else(|| PathBuf::from("/"));
                referencia.missing_mount = Some(format!("Volume={0}:{0}:rw", padre.display()));
                referencia.unavailable_reason = Some(format!(
                    "ni {} ni su directorio padre existen en el disco visible desde podpot",
                    absoluta.display()
                ));
                preparado.marcar(
                    "inaccessible_reference",
                    format!(
                        "la referencia {clave}={valor} queda fuera de los montajes visibles: falta montar {} en la misma ruta",
                        padre.display()
                    ),
                    Some("añadir el montaje que falta al Quadlet de podpot"),
                );
            }
            return referencia;
        }
        Err(causa) => {
            referencia.resolution = "inaccessible".to_owned();
            let motivo = if causa.kind() == std::io::ErrorKind::PermissionDenied {
                format!("podpot no tiene permiso para mirar {}", absoluta.display())
            } else {
                format!("podpot no puede mirar {}: {causa}", absoluta.display())
            };
            referencia.unavailable_reason = Some(motivo.clone());
            preparado.marcar(
                "inaccessible_reference",
                format!("la referencia {clave}={valor} no es accesible: {motivo}"),
                Some("revisar los permisos de la ruta y de su directorio"),
            );
            return referencia;
        }
    };

    let real = match absoluta.canonicalize() {
        Ok(real) => real,
        Err(causa) => {
            let roto = metadatos_enlace.file_type().is_symlink()
                && causa.kind() == std::io::ErrorKind::NotFound;
            if roto {
                referencia.resolution = "broken".to_owned();
                referencia.unavailable_reason =
                    Some("es un enlace simbólico cuyo destino no existe".to_owned());
                if !opcional {
                    preparado.marcar(
                        "broken_reference",
                        format!(
                            "la referencia {clave}={valor} es un enlace cuyo destino no existe"
                        ),
                        Some("crear el destino del enlace o corregir la ruta"),
                    );
                }
            } else {
                referencia.resolution = "inaccessible".to_owned();
                let motivo = if causa.kind() == std::io::ErrorKind::PermissionDenied {
                    format!(
                        "podpot no tiene permiso para resolver {}",
                        absoluta.display()
                    )
                } else {
                    format!("podpot no puede resolver {}: {causa}", absoluta.display())
                };
                referencia.unavailable_reason = Some(motivo.clone());
                preparado.marcar(
                    "inaccessible_reference",
                    format!("la referencia {clave}={valor} no es accesible: {motivo}"),
                    Some("revisar los permisos de la ruta y de su directorio"),
                );
            }
            return referencia;
        }
    };
    referencia.real_path = Some(real.display().to_string());

    let destino = match std::fs::metadata(&real) {
        Ok(destino) => destino,
        Err(causa) => {
            referencia.resolution = "inaccessible".to_owned();
            let motivo = format!("podpot no puede mirar {}: {causa}", real.display());
            referencia.unavailable_reason = Some(motivo.clone());
            preparado.marcar(
                "inaccessible_reference",
                format!("la referencia {clave}={valor} no es accesible: {motivo}"),
                Some("revisar los permisos de la ruta y de su directorio"),
            );
            return referencia;
        }
    };

    if !destino.is_file() {
        referencia.resolution = "not_regular_file".to_owned();
        referencia.unavailable_reason = Some(format!(
            "existe pero es {}: no se abre en el editor",
            clase_no_regular(destino.file_type())
        ));
        return referencia;
    }

    referencia.size = Some(destino.len());
    referencia.modified_at = destino
        .modified()
        .ok()
        .and_then(|fecha| fecha.duration_since(UNIX_EPOCH).ok())
        .map(|duracion| duracion.as_secs());

    if let Some(quadlet) = indices.por_ruta_real.get(&real) {
        referencia.target_id = Some(quadlet.clone());
        referencia.target_name = Some(quadlet.clone());
        referencia.unavailable_reason = Some(format!(
            "es el Quadlet {quadlet}: se edita desde su editor, validado y con recarga"
        ));
        return referencia;
    }

    referencia.editable = true;
    referencia
}

/// Los objetos del inventario reclamados por archivos o declaraciones.
///
/// Lo no reclamado es externo. Una imagen declarada por un servicio
/// está reclamada por esa declaración aunque no tenga `.image`
/// propio: enseñarla como externa sería ruido en cada tarjeta.
struct Reclamados {
    /// Identificadores de contenedores reclamados.
    contenedores: BTreeSet<String>,
    /// Nombres de volúmenes reclamados.
    volumenes: BTreeSet<String>,
    /// Nombres de redes reclamadas.
    redes: BTreeSet<String>,
    /// Identificadores de imágenes reclamadas.
    imagenes: BTreeSet<String>,
}

/// Calcula qué objetos reclama el modelo.
fn objetos_reclamados(
    preparados: &[Preparado],
    inventario: &Inventario,
    podman_ok: bool,
) -> Reclamados {
    let mut reclamados = Reclamados {
        contenedores: BTreeSet::new(),
        volumenes: BTreeSet::new(),
        redes: BTreeSet::new(),
        imagenes: BTreeSet::new(),
    };

    if !podman_ok {
        return reclamados;
    }

    for preparado in preparados {
        match preparado.archivo.tipo {
            TipoDescubierto::Container => {
                for contenedor in &inventario.contenedores {
                    let por_nombre = preparado
                        .nombre_real
                        .as_deref()
                        .is_some_and(|nombre| nombre == contenedor.nombre);
                    let por_etiqueta = contenedor
                        .etiquetas
                        .get("PODMAN_SYSTEMD_UNIT")
                        .is_some_and(|unidad| unidad == &preparado.unidad);
                    if por_nombre || por_etiqueta {
                        reclamados.contenedores.insert(contenedor.id.clone());
                        if let Some(imagen_id) = &contenedor.imagen_id {
                            reclamados.imagenes.insert(imagen_id.clone());
                        }
                    }
                }
                if let Some(imagen) = &preparado.datos.imagen {
                    for real in &inventario.imagenes {
                        if imagen_coincide(real, imagen) {
                            reclamados.imagenes.insert(real.id.clone());
                        }
                    }
                }
            }
            TipoDescubierto::Volume => {
                if let Some(nombre) = &preparado.nombre_real {
                    reclamados.volumenes.insert(nombre.clone());
                }
                if let Some(imagen) = &preparado.datos.imagen {
                    for real in &inventario.imagenes {
                        if imagen_coincide(real, imagen) {
                            reclamados.imagenes.insert(real.id.clone());
                        }
                    }
                }
            }
            TipoDescubierto::Network => {
                if let Some(nombre) = &preparado.nombre_real {
                    reclamados.redes.insert(nombre.clone());
                }
            }
            TipoDescubierto::Image | TipoDescubierto::Build => {
                if let Some(imagen) = &preparado.datos.imagen {
                    for real in &inventario.imagenes {
                        if imagen_coincide(real, imagen) {
                            reclamados.imagenes.insert(real.id.clone());
                        }
                    }
                }
            }
        }
    }

    reclamados
}

/// La tarjeta de un servicio: identidad y nombre.
fn tarjeta_de(preparado: &Preparado) -> (String, String, bool) {
    match &preparado.datos.stack {
        Some(nombre) => (format!("label:{nombre}"), nombre.clone(), false),
        None => (
            format!("own:{}", preparado.id()),
            preparado.archivo.stem.clone(),
            true,
        ),
    }
}

/// Quién usa cada recurso, por identidad de recurso.
fn usos_de_recursos(preparados: &[Preparado]) -> BTreeMap<String, Vec<UsoDeRecurso>> {
    let mut usos: BTreeMap<String, Vec<UsoDeRecurso>> = BTreeMap::new();

    for preparado in preparados {
        if !preparado.archivo.tipo.es_servicio() {
            continue;
        }
        let (card_id, card_name, _) = tarjeta_de(preparado);
        let mut vistos: BTreeSet<String> = BTreeSet::new();
        for referencia in &preparado.referencias {
            if let Some(destino) = &referencia.target_id
                && vistos.insert(destino.clone())
            {
                usos.entry(destino.clone()).or_default().push(UsoDeRecurso {
                    service_id: preparado.id().to_owned(),
                    card_id: card_id.clone(),
                    card_name: card_name.clone(),
                });
            }
        }
    }

    usos
}

/// La capa de archivo común a servicio y recurso.
fn capa_archivo(preparado: &Preparado) -> CapaArchivo {
    CapaArchivo {
        file_name: preparado.id().to_owned(),
        path: preparado.archivo.ruta.display().to_string(),
        kind: preparado.archivo.tipo.extension().to_owned(),
        valid: preparado.errores.is_empty(),
        errors: preparado.errores.clone(),
        size: preparado
            .archivo
            .huella
            .as_ref()
            .map(|huella| huella.tamano),
        modified_at: preparado
            .archivo
            .huella
            .as_ref()
            .and_then(|huella| huella.modificado)
            .and_then(|instante| instante.duration_since(UNIX_EPOCH).ok())
            .map(|duracion| duracion.as_secs()),
    }
}

/// La unidad cargada que casa con un archivo, y si hay una vieja.
///
/// Devuelve la capa systemd y añade las discrepancias de unidad:
/// pendiente de daemon-reload cuando no está, su procedencia es otra
/// o una unidad con su procedencia lleva otro nombre.
fn capa_systemd(
    preparado: &mut Preparado,
    unidades: &[UnidadCargada],
    systemd_ok: bool,
    raiz: &Path,
) -> (CapaSystemd, Option<UnidadCargada>) {
    if !preparado.errores.is_empty() {
        preparado.marcar(
            "invalid_file",
            format!(
                "el archivo {} tiene errores y no se actúa sobre datos no fiables: {}",
                preparado.id(),
                preparado.errores.join("; ")
            ),
            Some("corregir el archivo"),
        );
    }

    if !systemd_ok {
        return (
            CapaSystemd {
                expected_unit: preparado.unidad.clone(),
                loaded: None,
                active_state: None,
                sub_state: None,
                unit_file_state: None,
                load_state: None,
                origin_matches: None,
                started_at: None,
            },
            None,
        );
    }

    let encontrada = unidades
        .iter()
        .find(|unidad| unidad.estado.name.as_str() == preparado.unidad)
        .cloned();
    let vieja = unidades.iter().find(|unidad| {
        unidad.estado.name.as_str() != preparado.unidad
            && origen_casa(unidad.estado.origin.as_str(), preparado, raiz)
    });

    let (loaded, origin_matches) = match &encontrada {
        Some(unidad) => (
            unidad.esta_cargada(),
            origen_casa(unidad.estado.origin.as_str(), preparado, raiz),
        ),
        None => (false, false),
    };

    if !loaded || !origin_matches || vieja.is_some() {
        let motivo = if vieja.is_some() {
            format!(
                "systemd aún tiene cargada la unidad anterior de {} y no la esperada {}",
                preparado.id(),
                preparado.unidad
            )
        } else if encontrada.is_some() && !origin_matches {
            format!(
                "la unidad {} está cargada pero su procedencia no es {}",
                preparado.unidad,
                preparado.id()
            )
        } else {
            format!(
                "el archivo {} existe pero su unidad {} no está cargada en systemd",
                preparado.id(),
                preparado.unidad
            )
        };
        preparado.marcar(
            "pending_daemon_reload",
            motivo,
            Some("hacer daemon-reload para que el generador cargue el archivo"),
        );
    }

    let capa = CapaSystemd {
        expected_unit: preparado.unidad.clone(),
        loaded: Some(loaded),
        active_state: encontrada
            .as_ref()
            .map(|unidad| unidad.estado.active_state.as_str().to_owned()),
        sub_state: encontrada
            .as_ref()
            .map(|unidad| unidad.estado.sub_state.clone()),
        unit_file_state: encontrada
            .as_ref()
            .map(|unidad| unidad.estado.unit_file_state.as_str().to_owned()),
        load_state: encontrada.as_ref().map(|unidad| unidad.load_state.clone()),
        origin_matches: Some(origin_matches),
        started_at: encontrada.as_ref().and_then(|unidad| unidad.started_at),
    };

    (capa, encontrada)
}

/// ¿La procedencia de una unidad es el archivo descubierto?
///
/// Casa si la ruta es la del archivo, o si el nombre coincide y el
/// directorio es la raíz descubierta. Una procedencia con el mismo
/// nombre en otro directorio es otro archivo: no casa.
fn origen_casa(origen: &str, preparado: &Preparado, raiz: &Path) -> bool {
    if origen.is_empty() {
        return false;
    }
    let ruta = Path::new(origen);
    if ruta == preparado.archivo.ruta {
        return true;
    }
    // Una procedencia relativa sin directorio solo la produce el doble
    // de pruebas: el gestor real informa rutas absolutas. Casa por
    // nombre; una absoluta de otro directorio no casa nunca.
    ruta.file_name().and_then(|nombre| nombre.to_str()) == Some(preparado.id())
        && (ruta.parent() == Some(raiz)
            || ruta
                .parent()
                .is_none_or(|padre| padre.as_os_str().is_empty()))
}

/// La fecha más nueva entre el archivo y sus referenciados editables,
/// con qué la puso, para la marca pendiente.
fn fecha_mas_nueva(
    referencias: &[Referencia],
    modificado_archivo: Option<u64>,
    id_archivo: &str,
) -> Option<(u64, String)> {
    let mut mejor: Option<(u64, String)> =
        modificado_archivo.map(|fecha| (fecha, format!("el archivo {id_archivo}")));
    for referencia in referencias {
        if !referencia.editable {
            continue;
        }
        if let Some(fecha) = referencia.modified_at
            && mejor.as_ref().is_none_or(|(actual, _)| fecha > *actual)
        {
            mejor = Some((
                fecha,
                format!(
                    "el archivo referenciado {}",
                    referencia
                        .real_path
                        .as_deref()
                        .or(referencia.file_path.as_deref())
                        .unwrap_or(&referencia.value)
                ),
            ));
        }
    }
    mejor
}

/// Construye un servicio con sus tres verdades y discrepancias.
#[allow(clippy::too_many_arguments)]
fn construir_servicio(
    mut preparado: Preparado,
    unidades: &[UnidadCargada],
    inventario: &Inventario,
    systemd_ok: bool,
    podman_ok: bool,
    raiz: &Path,
    identidad: &IdentidadResuelta,
    aviso_temporizador: Option<&str>,
) -> Servicio {
    let (card_id, card_name, _) = tarjeta_de(&preparado);
    let protegido = identidad.es_protegido(&preparado.unidad, preparado.id());

    let (systemd, unidad) = capa_systemd(&mut preparado, unidades, systemd_ok, raiz);

    // El contenedor real: por nombre esperado y por la etiqueta de
    // systemd. Si las dos vías dan contenedores distintos, hay choque
    // y se enseña; se muestra el de la etiqueta, que es el que la
    // unidad gestiona de verdad.
    let por_nombre = if podman_ok {
        inventario.contenedores.iter().find(|contenedor| {
            preparado
                .nombre_real
                .as_deref()
                .is_some_and(|nombre| nombre == contenedor.nombre)
        })
    } else {
        None
    };
    let por_etiqueta = if podman_ok {
        inventario.contenedores.iter().find(|contenedor| {
            contenedor
                .etiquetas
                .get("PODMAN_SYSTEMD_UNIT")
                .is_some_and(|unidad| unidad == &preparado.unidad)
        })
    } else {
        None
    };

    if let (Some(a), Some(b)) = (por_nombre, por_etiqueta)
        && a.id != b.id
    {
        preparado.bloqueado = true;
        preparado.marcar(
                "name_conflict",
                format!(
                    "el nombre esperado {} y la etiqueta de la unidad {} apuntan a contenedores distintos",
                    preparado.nombre_real.as_deref().unwrap_or_default(),
                    preparado.unidad
                ),
                Some("resolver qué contenedor es el del servicio antes de actuar"),
            );
    }

    let contenedor = por_etiqueta.or(por_nombre);

    if let Some(contenedor) = contenedor
        && preparado
            .nombre_real
            .as_deref()
            .is_some_and(|nombre| nombre != contenedor.nombre)
    {
        preparado.marcar(
                "name_mismatch",
                format!(
                    "el contenedor de la unidad se llama {} y el archivo espera {}: el cambio de nombre aún no se ha aplicado",
                    contenedor.nombre,
                    preparado.nombre_real.as_deref().unwrap_or_default()
                ),
                Some("reiniciar el servicio para recrear el contenedor con el nombre nuevo"),
            );
    }

    let estado_unidad = unidad
        .as_ref()
        .map(|unidad| unidad.estado.active_state.clone());
    let corriendo = contenedor.is_some_and(|contenedor| contenedor.estado == "running");

    if systemd_ok && podman_ok {
        match (&estado_unidad, contenedor) {
            (Some(ActiveState::Failed), Some(_)) if corriendo => {
                preparado.marcar(
                    "unit_failed_container_alive",
                    format!(
                        "systemd dice que {} falló pero Podman dice que el contenedor sigue vivo",
                        preparado.unidad
                    ),
                    Some("revisar el journal de la unidad antes de reiniciar"),
                );
            }
            (Some(ActiveState::Active), None) => {
                preparado.marcar(
                    "unit_active_container_absent",
                    format!(
                        "systemd dice que {} está activa pero Podman no tiene su contenedor",
                        preparado.unidad
                    ),
                    Some("revisar el journal de la unidad y reiniciar el servicio"),
                );
            }
            _ => {}
        }
    }

    if let Some(driver) = &preparado.datos.log_driver
        && !driver.starts_with("journald")
    {
        preparado.marcar(
                "log_driver_not_journald",
                format!(
                    "LogDriver={driver} no es journald: el journal no contendrá la salida de la aplicación"
                ),
                Some("usar LogDriver=journald si se quieren los logs en el journal"),
            );
    }

    let digest = contenedor
        .and_then(|contenedor| contenedor.imagen_id.as_ref())
        .and_then(|imagen_id| {
            inventario
                .imagenes
                .iter()
                .find(|imagen| &imagen.id == imagen_id)
        })
        .and_then(|imagen| imagen.digests.first().cloned())
        .or_else(|| contenedor.and_then(|contenedor| contenedor.imagen_id.clone()));

    let estado = estado_servicio(
        &preparado,
        systemd_ok,
        podman_ok,
        &systemd,
        estado_unidad.as_ref(),
        contenedor.is_some(),
        corriendo,
    );

    // La marca pendiente: archivo más nuevo que el arranque de lo que
    // corre. Parado no marca —el próximo arranque aplicará el
    // archivo— y sin fecha de arranque se declara desconocido.
    let en_marcha = corriendo
        || matches!(
            estado_unidad,
            Some(ActiveState::Active | ActiveState::Activating | ActiveState::Reloading)
        );
    let mas_nuevo = fecha_mas_nueva(
        &preparado.referencias,
        capa_archivo(&preparado).modified_at,
        preparado.id(),
    );
    let pendiente = if !en_marcha {
        CambioPendiente::ninguno()
    } else {
        match (mas_nuevo, systemd.started_at) {
            (Some((modificado, que)), Some(arranque)) if modificado > arranque => {
                preparado.marcar(
                    "pending_apply",
                    format!(
                        "{que} se guardó después de arrancar {}: el cambio aún no se ha aplicado",
                        preparado.unidad
                    ),
                    Some("reiniciar el servicio para aplicar el cambio guardado"),
                );
                CambioPendiente::pendiente(vec![card_name.clone()], vec![preparado.id().to_owned()])
            }
            (Some(_), Some(_)) => CambioPendiente::ninguno(),
            _ => CambioPendiente::desconocido(),
        }
    };

    let declarada = normalizar_politica_declarada(preparado.datos.auto_update.as_deref());
    let efectiva = contenedor.map(|contenedor| {
        normalizar_politica_efectiva(
            contenedor
                .etiquetas
                .get("io.containers.autoupdate")
                .map(String::as_str),
        )
    });
    let activa = matches!(declarada.as_str(), "registry" | "local");
    let pendiente_politica = (activa && efectiva.as_deref() != Some(declarada.as_str()))
        || (declarada == "none" && matches!(efectiva.as_deref(), Some("registry") | Some("local")));
    let mut avisos_politica: Vec<String> = Vec::new();
    if declarada == "unsupported" {
        preparado.marcar(
            "auto_update_unsupported",
            format!(
                "AutoUpdate={} no es una política soportada: se enseña sin tocarla y Podman no la aplicará como registry ni local",
                preparado.datos.auto_update.as_deref().unwrap_or_default()
            ),
            Some("elegir sin autoactualización, registry o local desde la política del servicio"),
        );
        avisos_politica.push(
            "política declarada no soportada: elige sin autoactualización, registry o local"
                .to_owned(),
        );
    }
    if pendiente_politica {
        preparado.marcar(
            "auto_update_pending",
            "la política declarada aún no es la efectiva del contenedor: la etiqueta solo nace al recrearlo"
                .to_owned(),
            Some("reiniciar el servicio para recrear el contenedor con la política declarada"),
        );
        avisos_politica
            .push("política declarada pendiente de aplicar hasta recrear el contenedor".to_owned());
    }
    if activa && let Some(aviso) = aviso_temporizador {
        avisos_politica.push(aviso.to_owned());
    }
    if protegido && activa {
        preparado.marcar(
            "auto_update_own",
            "podpot lleva política de autoactualización declarada a mano: cuando el temporizador la aplique, el panel se cortará unos segundos"
                .to_owned(),
            Some("quitarla desde la política de la tarjeta si no se quiere el corte"),
        );
        avisos_politica.push(
            "política puesta a mano en podpot: al aplicarse, el panel se cortará unos segundos"
                .to_owned(),
        );
    }
    let politica = PoliticaServicio {
        declared: declarada,
        effective: efectiva,
        pending: pendiente_politica,
        warnings: avisos_politica,
    };

    Servicio {
        id: preparado.id().to_owned(),
        name: preparado.archivo.stem.clone(),
        card_id,
        card_name,
        protected: protegido,
        state: estado,
        blocked: preparado.bloqueado,
        image: preparado.datos.imagen.clone(),
        auto_update: preparado.datos.auto_update.clone(),
        auto_update_policy: politica,
        update_available: false,
        update_reverted: false,
        rollback: EstadoVueltaAtras::default(),
        observation: EstadoObservacion::default(),
        log_driver: preparado.datos.log_driver.clone(),
        file: capa_archivo(&preparado),
        systemd,
        podman: CapaPodman {
            expected_name: preparado.nombre_real.clone(),
            present: if podman_ok {
                Some(contenedor.is_some())
            } else {
                None
            },
            id: contenedor.map(|contenedor| contenedor.id.clone()),
            name: contenedor.map(|contenedor| contenedor.nombre.clone()),
            state: contenedor.map(|contenedor| contenedor.estado.clone()),
            image: contenedor
                .and_then(|contenedor| contenedor.imagen.clone())
                .or_else(|| preparado.datos.imagen.clone()),
            image_digest: digest,
        },
        references: preparado.referencias.clone(),
        dependencies: preparado
            .datos
            .dependencias
            .iter()
            .map(|dependencia| format!("{}={}", dependencia.clave, dependencia.valor))
            .collect(),
        pending_change: pendiente,
        discrepancies: preparado.discrepancias.clone(),
    }
}

/// El estado visible de un servicio sin ocultar las capas.
fn estado_servicio(
    preparado: &Preparado,
    systemd_ok: bool,
    podman_ok: bool,
    systemd: &CapaSystemd,
    estado_unidad: Option<&ActiveState>,
    hay_contenedor: bool,
    corriendo: bool,
) -> String {
    if !preparado.errores.is_empty() {
        return "unknown".to_owned();
    }
    if systemd_ok && systemd.loaded == Some(false) {
        return "unit_not_loaded".to_owned();
    }
    match estado_unidad {
        Some(ActiveState::Failed) => "failed".to_owned(),
        Some(ActiveState::Activating) => "starting".to_owned(),
        Some(ActiveState::Deactivating) => "stopping".to_owned(),
        Some(ActiveState::Reloading) => "restarting".to_owned(),
        Some(ActiveState::Active) => {
            if podman_ok && !hay_contenedor {
                "container_absent".to_owned()
            } else {
                "running".to_owned()
            }
        }
        Some(ActiveState::Inactive) => {
            if corriendo {
                "running".to_owned()
            } else {
                "stopped".to_owned()
            }
        }
        Some(_) => "unknown".to_owned(),
        None => {
            if corriendo {
                "running".to_owned()
            } else if podman_ok && hay_contenedor {
                "stopped".to_owned()
            } else {
                "unknown".to_owned()
            }
        }
    }
}

/// Construye un recurso con sus tres verdades, uso y discrepancias.
fn construir_recurso(
    mut preparado: Preparado,
    unidades: &[UnidadCargada],
    inventario: &Inventario,
    systemd_ok: bool,
    podman_ok: bool,
    raiz: &Path,
    usos: &BTreeMap<String, Vec<UsoDeRecurso>>,
) -> Recurso {
    let (systemd, _unidad) = capa_systemd(&mut preparado, unidades, systemd_ok, raiz);

    let (presente, id, nombre, estado_real, digest) = if !podman_ok {
        (None, None, None, None, None)
    } else {
        match preparado.archivo.tipo {
            TipoDescubierto::Volume => {
                let real = inventario.volumenes.iter().find(|volumen| {
                    preparado
                        .nombre_real
                        .as_deref()
                        .is_some_and(|nombre| nombre == volumen.nombre)
                });
                (
                    Some(real.is_some()),
                    None,
                    real.map(|volumen| volumen.nombre.clone()),
                    real.map(|_| "created".to_owned()),
                    None,
                )
            }
            TipoDescubierto::Network => {
                let real = inventario.redes.iter().find(|red| {
                    preparado
                        .nombre_real
                        .as_deref()
                        .is_some_and(|nombre| nombre == red.nombre)
                });
                (
                    Some(real.is_some()),
                    real.and_then(|red| red.id.clone()),
                    real.map(|red| red.nombre.clone()),
                    real.map(|_| "created".to_owned()),
                    None,
                )
            }
            TipoDescubierto::Image | TipoDescubierto::Build => {
                let candidatas: Vec<_> = inventario
                    .imagenes
                    .iter()
                    .filter(|imagen| {
                        preparado
                            .datos
                            .imagen
                            .as_deref()
                            .is_some_and(|declarada| imagen_coincide(imagen, declarada))
                    })
                    .collect();
                if candidatas.len() > 1 {
                    preparado.bloqueado = true;
                    preparado.marcar(
                        "ambiguous_reference",
                        format!(
                            "la imagen resultante {} coincide con varias imágenes del inventario y no se elige ninguna en silencio",
                            preparado.datos.imagen.as_deref().unwrap_or_default()
                        ),
                        Some("resolver qué imagen es la del recurso antes de actuar"),
                    );
                }
                let real = candidatas.first().copied();
                (
                    Some(real.is_some()),
                    real.map(|imagen| imagen.id.clone()),
                    real.and_then(|imagen| imagen.etiquetas_repo.first().cloned()),
                    real.map(|_| "created".to_owned()),
                    real.and_then(|imagen| imagen.digests.first().cloned()),
                )
            }
            TipoDescubierto::Container => (None, None, None, None, None),
        }
    };

    if presente == Some(false) {
        preparado.marcar(
            "resource_not_created",
            format!(
                "el recurso {} está declarado pero Podman aún no lo ha creado",
                preparado.id()
            ),
            Some("arrancar su unidad o un servicio que lo referencie"),
        );
    }

    let usados = usos.get(preparado.id()).cloned().unwrap_or_default();
    let mut tarjetas: Vec<String> = Vec::new();
    for uso in &usados {
        if !tarjetas.contains(&uso.card_name) {
            tarjetas.push(uso.card_name.clone());
        }
    }
    let compartido = tarjetas.len() > 1;

    Recurso {
        id: preparado.id().to_owned(),
        name: preparado.archivo.stem.clone(),
        kind: preparado.archivo.tipo.extension().to_owned(),
        state: match presente {
            Some(true) => "created".to_owned(),
            Some(false) => "not_created".to_owned(),
            None => "unknown".to_owned(),
        },
        blocked: preparado.bloqueado,
        shared: compartido,
        shared_with: if compartido { tarjetas } else { Vec::new() },
        used_by: usados,
        image: preparado.datos.imagen.clone(),
        file: capa_archivo(&preparado),
        systemd,
        podman: CapaPodman {
            expected_name: preparado.nombre_real.clone(),
            present: presente,
            id,
            name: nombre,
            state: estado_real,
            image: preparado.datos.imagen.clone(),
            image_digest: digest,
        },
        references: preparado.referencias.clone(),
        // Se rellena en la segunda pasada, cuando los servicios que
        // lo usan ya tienen su arranque y su estado.
        pending_change: CambioPendiente::ninguno(),
        discrepancies: preparado.discrepancias.clone(),
    }
}

/// La marca pendiente de cada recurso, según quien lo usa en marcha.
///
/// Un recurso no corre por sí mismo a efectos de aplicar: manda el
/// arranque de los servicios que lo usan. Pendiente si alguno arrancó
/// antes de la modificación del recurso, listando todas las tarjetas
/// afectadas; desconocido si alguno corre sin fecha y ninguno
/// confirma pendiente; sin uso en marcha, ninguno.
fn marcar_pendientes_de_recursos(servicios: &[Servicio], recursos: &mut [Recurso]) {
    for recurso in recursos.iter_mut() {
        let Some((modificado, que)) =
            fecha_mas_nueva(&recurso.references, recurso.file.modified_at, &recurso.id)
        else {
            continue;
        };

        let mut tarjetas: Vec<String> = Vec::new();
        let mut afectados: Vec<String> = Vec::new();
        let mut desconocido = false;

        for uso in &recurso.used_by {
            let Some(servicio) = servicios.iter().find(|s| s.id == uso.service_id) else {
                continue;
            };
            let en_marcha = matches!(
                servicio.state.as_str(),
                "running" | "starting" | "restarting"
            );
            if !en_marcha {
                continue;
            }
            match servicio.systemd.started_at {
                Some(arranque) if modificado > arranque => {
                    if !tarjetas.contains(&uso.card_name) {
                        tarjetas.push(uso.card_name.clone());
                    }
                    if !afectados.contains(&uso.service_id) {
                        afectados.push(uso.service_id.clone());
                    }
                }
                Some(_) => {}
                None => desconocido = true,
            }
        }

        if !afectados.is_empty() {
            tarjetas.sort();
            afectados.sort();
            recurso.discrepancies.push(Discrepancia::nueva(
                "pending_apply",
                format!(
                    "{que} se guardó después de arrancar los servicios que lo usan ({}): el cambio aún no se ha aplicado",
                    afectados.join(", ")
                ),
                Some("reiniciar los servicios afectados para aplicar el cambio guardado"),
                &recurso.id.clone(),
            ));
            recurso.pending_change = CambioPendiente::pendiente(tarjetas, afectados);
        } else if desconocido {
            recurso.pending_change = CambioPendiente::desconocido();
        }
    }
}

/// Agrupa los servicios en tarjetas con estado agregado honesto.
fn construir_tarjetas(servicios: &[Servicio], recursos: &[Recurso]) -> Vec<Tarjeta> {
    let mut por_id: BTreeMap<String, Vec<&Servicio>> = BTreeMap::new();
    for servicio in servicios {
        por_id
            .entry(servicio.card_id.clone())
            .or_default()
            .push(servicio);
    }

    let compartidos: BTreeSet<&str> = recursos
        .iter()
        .filter(|recurso| recurso.shared)
        .map(|recurso| recurso.id.as_str())
        .collect();

    let mut tarjetas: Vec<Tarjeta> = por_id
        .into_values()
        .map(|grupo| {
            let primero = grupo[0];
            let mut resource_ids: Vec<String> = Vec::new();
            for servicio in &grupo {
                for referencia in &servicio.references {
                    if let Some(destino) = &referencia.target_id
                        && recursos.iter().any(|recurso| &recurso.id == destino)
                        && !resource_ids.contains(destino)
                    {
                        resource_ids.push(destino.clone());
                    }
                }
            }
            resource_ids.sort();
            let shared_resource_ids: Vec<String> = resource_ids
                .iter()
                .filter(|id| compartidos.contains(id.as_str()))
                .cloned()
                .collect();

            // La marca de la tarjeta agrega la de sus servicios y la
            // de los recursos que referencia: pendiente gana a
            // desconocido y las afectadas se unen sin repetir.
            let mut tarjetas_afectadas: Vec<String> = Vec::new();
            let mut servicios_afectados: Vec<String> = Vec::new();
            let mut desconocido = false;
            let mut discrepancias: Vec<Discrepancia> = grupo
                .iter()
                .flat_map(|servicio| servicio.discrepancies.iter().cloned())
                .collect();
            for marca in grupo.iter().map(|servicio| &servicio.pending_change).chain(
                recursos
                    .iter()
                    .filter(|recurso| resource_ids.contains(&recurso.id))
                    .map(|recurso| &recurso.pending_change),
            ) {
                if marca.es_pendiente() {
                    for tarjeta in &marca.affected_cards {
                        if !tarjetas_afectadas.contains(tarjeta) {
                            tarjetas_afectadas.push(tarjeta.clone());
                        }
                    }
                    for servicio in &marca.affected_services {
                        if !servicios_afectados.contains(servicio) {
                            servicios_afectados.push(servicio.clone());
                        }
                    }
                } else if marca.status == "unknown" {
                    desconocido = true;
                }
            }
            for recurso in recursos
                .iter()
                .filter(|recurso| resource_ids.contains(&recurso.id))
            {
                for discrepancia in &recurso.discrepancies {
                    if discrepancia.code == "pending_apply"
                        && !discrepancias.iter().any(|d| {
                            d.code == discrepancia.code && d.subject == discrepancia.subject
                        })
                    {
                        discrepancias.push(discrepancia.clone());
                    }
                }
            }
            tarjetas_afectadas.sort();
            servicios_afectados.sort();
            let pendiente = if !servicios_afectados.is_empty() {
                CambioPendiente::pendiente(tarjetas_afectadas, servicios_afectados)
            } else if desconocido {
                CambioPendiente::desconocido()
            } else {
                CambioPendiente::ninguno()
            };

            let mut declaradas: Vec<String> = Vec::new();
            for servicio in &grupo {
                if !declaradas.contains(&servicio.auto_update_policy.declared) {
                    declaradas.push(servicio.auto_update_policy.declared.clone());
                }
            }
            let mut avisos_politica: Vec<String> = Vec::new();
            for servicio in &grupo {
                for aviso in &servicio.auto_update_policy.warnings {
                    if !avisos_politica.contains(aviso) {
                        avisos_politica.push(aviso.clone());
                    }
                }
            }
            let politica_tarjeta = PoliticaTarjeta {
                status: if declaradas.len() > 1 {
                    "mixed".to_owned()
                } else {
                    declaradas
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "none".to_owned())
                },
                active_services: grupo
                    .iter()
                    .filter(|servicio| {
                        matches!(
                            servicio.auto_update_policy.declared.as_str(),
                            "registry" | "local"
                        )
                    })
                    .map(|servicio| servicio.id.clone())
                    .collect(),
                pending_services: grupo
                    .iter()
                    .filter(|servicio| servicio.auto_update_policy.pending)
                    .map(|servicio| servicio.id.clone())
                    .collect(),
                warnings: avisos_politica,
            };

            Tarjeta {
                id: primero.card_id.clone(),
                name: primero.card_name.clone(),
                own_card: primero.card_id.starts_with("own:"),
                protected: grupo.iter().any(|servicio| servicio.protected),
                state: estado_tarjeta(&grupo),
                service_ids: grupo.iter().map(|servicio| servicio.id.clone()).collect(),
                resource_ids,
                shared_resource_ids,
                auto_update_policy: politica_tarjeta,
                update_available_services: Vec::new(),
                reverted_services: Vec::new(),
                observed_services: Vec::new(),
                pending_change: pendiente,
                discrepancies: discrepancias,
            }
        })
        .collect();

    tarjetas.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    tarjetas
}

/// El agregado de una tarjeta: nunca verde con un fallido dentro.
fn estado_tarjeta(grupo: &[&Servicio]) -> String {
    if grupo.iter().any(|servicio| servicio.blocked) {
        return "blocked".to_owned();
    }
    if grupo.iter().any(|servicio| servicio.state == "failed") {
        return "failed".to_owned();
    }
    if grupo.iter().any(|servicio| {
        matches!(
            servicio.state.as_str(),
            "unknown" | "unit_not_loaded" | "container_absent"
        )
    }) {
        return "unknown".to_owned();
    }
    let en_marcha = grupo
        .iter()
        .filter(|servicio| {
            matches!(
                servicio.state.as_str(),
                "running" | "starting" | "restarting"
            )
        })
        .count();
    if en_marcha == grupo.len() {
        "all_running".to_owned()
    } else if en_marcha == 0 {
        "all_stopped".to_owned()
    } else {
        "mixed".to_owned()
    }
}

/// Los externos: lo del inventario que ningún archivo reclama.
fn construir_externos(
    inventario: &Inventario,
    podman_ok: bool,
    reclamados: &Reclamados,
    servicios: &[Servicio],
    recursos: &[Recurso],
) -> Vec<Externo> {
    if !podman_ok {
        return Vec::new();
    }

    // Quién referencia cada externo por nombre, para enseñarlo.
    let mut usados: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut anotar = |referencias: &[Referencia], sujeto: &str| {
        for referencia in referencias {
            if referencia.resolution == "external"
                && let Some(nombre) = &referencia.target_name
            {
                let tipo = match referencia.key.as_str() {
                    "Network" => "network",
                    "Volume" => "volume",
                    "Image" => "image",
                    "Mount" if referencia.value.contains("type=volume") => "volume",
                    "Mount" if referencia.value.contains("type=image") => "image",
                    _ => continue,
                };
                usados
                    .entry((tipo.to_owned(), nombre.clone()))
                    .or_default()
                    .push(sujeto.to_owned());
            }
        }
    };
    for servicio in servicios {
        anotar(&servicio.references, &servicio.id);
    }
    for recurso in recursos {
        anotar(&recurso.references, &recurso.id);
    }

    let mut externos: Vec<Externo> = Vec::new();
    let mut empujar = |externo: Externo| externos.push(externo);

    for contenedor in &inventario.contenedores {
        if reclamados.contenedores.contains(&contenedor.id) {
            continue;
        }
        let id = format!("container:{}", contenedor.nombre);
        empujar(Externo {
            discrepancies: vec![Discrepancia::nueva(
                "external_without_quadlet",
                format!(
                    "el contenedor {} no tiene Quadlet descubierto: podpot lo enseña en solo lectura",
                    contenedor.nombre
                ),
                Some("su salida es la página de limpieza"),
                &id,
            )],
            id,
            kind: "container".to_owned(),
            name: contenedor.nombre.clone(),
            object_id: Some(contenedor.id.clone()),
            state: Some(contenedor.estado.clone()),
            image: contenedor.imagen.clone(),
            used_by: Vec::new(),
        });
    }
    for volumen in &inventario.volumenes {
        if reclamados.volumenes.contains(&volumen.nombre) {
            continue;
        }
        let id = format!("volume:{}", volumen.nombre);
        empujar(Externo {
            used_by: usados
                .get(&("volume".to_owned(), volumen.nombre.clone()))
                .cloned()
                .unwrap_or_default(),
            discrepancies: vec![Discrepancia::nueva(
                "external_without_quadlet",
                format!(
                    "el volumen {} no tiene Quadlet descubierto: podpot lo enseña en solo lectura",
                    volumen.nombre
                ),
                Some("su salida es la página de limpieza"),
                &id,
            )],
            id,
            kind: "volume".to_owned(),
            name: volumen.nombre.clone(),
            object_id: None,
            state: Some("created".to_owned()),
            image: None,
        });
    }
    for red in &inventario.redes {
        if reclamados.redes.contains(&red.nombre) {
            continue;
        }
        let id = format!("network:{}", red.nombre);
        empujar(Externo {
            used_by: usados
                .get(&("network".to_owned(), red.nombre.clone()))
                .cloned()
                .unwrap_or_default(),
            discrepancies: vec![Discrepancia::nueva(
                "external_without_quadlet",
                format!(
                    "la red {} no tiene Quadlet descubierto: podpot la enseña en solo lectura",
                    red.nombre
                ),
                Some("su salida es la página de limpieza"),
                &id,
            )],
            id,
            kind: "network".to_owned(),
            name: red.nombre.clone(),
            object_id: red.id.clone(),
            state: Some("created".to_owned()),
            image: None,
        });
    }
    for imagen in &inventario.imagenes {
        if reclamados.imagenes.contains(&imagen.id) {
            continue;
        }
        let nombre = imagen
            .etiquetas_repo
            .first()
            .cloned()
            .unwrap_or_else(|| imagen.id.clone());
        let id = format!("image:{}", imagen.id);
        empujar(Externo {
            used_by: usados
                .get(&("image".to_owned(), nombre.clone()))
                .cloned()
                .unwrap_or_default(),
            discrepancies: vec![Discrepancia::nueva(
                "external_without_quadlet",
                format!(
                    "la imagen {nombre} no tiene Quadlet descubierto: podpot la enseña en solo lectura"
                ),
                Some("su salida es la página de limpieza"),
                &id,
            )],
            id,
            kind: "image".to_owned(),
            name: nombre.clone(),
            object_id: Some(imagen.id.clone()),
            state: Some("created".to_owned()),
            image: Some(nombre),
        });
    }

    externos.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    externos
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::podman::{ContenedorReal, ImagenReal, RedReal, VolumenReal};
    use crate::quadlet::discovery::descubrir;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};

    /// Escribe fixtures en un temporal y construye la instantánea.
    fn foto(
        archivos: &[(&str, &str)],
        unidades: Result<Vec<UnidadCargada>, ()>,
        inventario: Result<Inventario, ()>,
    ) -> (tempfile::TempDir, InstantaneaModelo) {
        let dir = tempfile::tempdir().expect("temporal");
        for (nombre, contenido) in archivos {
            std::fs::write(dir.path().join(nombre), contenido).expect("fixture");
        }
        let instantanea = construir_desde(descubrir(dir.path()), unidades, inventario, None);
        (dir, instantanea)
    }

    /// Una unidad generada desde el archivo dado de la raíz.
    fn unidad(raiz: &Path, nombre: &str, archivo: &str, estado: ActiveState) -> UnidadCargada {
        UnidadCargada {
            estado: UnitStatus {
                name: UnitName::parse(nombre).expect("nombre válido"),
                active_state: estado,
                sub_state: "running".to_owned(),
                unit_file_state: UnitFileState::Generated,
                origin: UnitOrigin::desde(&raiz.join(archivo).display().to_string()),
            },
            load_state: "loaded".to_owned(),
            started_at: None,
        }
    }

    /// Una unidad con fecha de arranque fijada.
    fn unidad_con_arranque(
        raiz: &Path,
        nombre: &str,
        archivo: &str,
        estado: ActiveState,
        started_at: Option<u64>,
    ) -> UnidadCargada {
        let mut unidad = unidad(raiz, nombre, archivo, estado);
        unidad.started_at = started_at;
        unidad
    }

    /// Unidades para cada archivo con el nombre por defecto.
    fn unidades_para(raiz: &Path, archivos: &[(&str, &str)]) -> Vec<UnidadCargada> {
        archivos
            .iter()
            .map(|(archivo, unidad_nombre)| {
                unidad(raiz, unidad_nombre, archivo, ActiveState::Active)
            })
            .collect()
    }

    fn contenedor(id: &str, nombre: &str, estado: &str) -> ContenedorReal {
        ContenedorReal {
            id: id.to_owned(),
            nombre: nombre.to_owned(),
            estado: estado.to_owned(),
            ..ContenedorReal::default()
        }
    }

    fn codigos(discrepancias: &[Discrepancia]) -> Vec<&str> {
        discrepancias.iter().map(|d| d.code.as_str()).collect()
    }

    #[test]
    fn tarjetas_por_etiqueta_y_propia_sin_etiqueta() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        for (nombre, contenido) in [
            (
                "web.container",
                "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
            ),
            (
                "db.container",
                "[Container]\nImage=postgres\nLabel=podpot.stack=atareao\n",
            ),
            ("solo.container", "[Container]\nImage=redis\n"),
        ] {
            std::fs::write(raiz.join(nombre), contenido).expect("fixture");
        }
        let unidades = unidades_para(
            &raiz,
            &[
                ("web.container", "web.service"),
                ("db.container", "db.service"),
                ("solo.container", "solo.service"),
            ],
        );
        let inventario = Inventario {
            contenedores: vec![
                contenedor("c1", "systemd-web", "running"),
                contenedor("c2", "systemd-db", "running"),
                contenedor("c3", "systemd-solo", "running"),
            ],
            ..Inventario::default()
        };

        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        assert_eq!(foto.cards.len(), 2, "{:?}", foto.cards);
        let atareao = foto
            .cards
            .iter()
            .find(|tarjeta| tarjeta.name == "atareao")
            .expect("tarjeta etiquetada");
        assert!(!atareao.own_card);
        assert_eq!(atareao.service_ids.len(), 2);
        assert_eq!(atareao.state, "all_running");
        let propia = foto
            .cards
            .iter()
            .find(|tarjeta| tarjeta.own_card)
            .expect("tarjeta propia");
        assert_eq!(propia.name, "solo");
        assert_eq!(propia.service_ids, vec!["solo.container".to_owned()]);
        assert!(
            foto.discrepancies.is_empty(),
            "sin discrepancias cuando casan: {:?}",
            foto.discrepancies
        );
    }

    #[test]
    fn recurso_compartido_y_sin_uso() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        for (nombre, contenido) in [
            (
                "web.container",
                "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nNetwork=app.network\nVolume=datos.volume:/data\n",
            ),
            (
                "api.container",
                "[Container]\nImage=api\nLabel=podpot.stack=otra\nNetwork=app.network\n",
            ),
            ("app.network", "[Network]\n"),
            ("datos.volume", "[Volume]\n"),
            ("huerfano.volume", "[Volume]\n"),
        ] {
            std::fs::write(raiz.join(nombre), contenido).expect("fixture");
        }
        let unidades = unidades_para(
            &raiz,
            &[
                ("web.container", "web.service"),
                ("api.container", "api.service"),
                ("app.network", "app-network.service"),
                ("datos.volume", "datos-volume.service"),
                ("huerfano.volume", "huerfano-volume.service"),
            ],
        );
        let inventario = Inventario {
            contenedores: vec![
                contenedor("c1", "systemd-web", "running"),
                contenedor("c2", "systemd-api", "running"),
            ],
            volumenes: vec![
                VolumenReal {
                    nombre: "systemd-datos".to_owned(),
                    ..VolumenReal::default()
                },
                VolumenReal {
                    nombre: "systemd-huerfano".to_owned(),
                    ..VolumenReal::default()
                },
            ],
            redes: vec![RedReal {
                nombre: "systemd-app".to_owned(),
                ..RedReal::default()
            }],
            ..Inventario::default()
        };

        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        let red = foto
            .resources
            .iter()
            .find(|recurso| recurso.id == "app.network")
            .expect("ficha de la red");
        assert!(red.shared, "{red:?}");
        assert_eq!(red.used_by.len(), 2);
        assert!(red.shared_with.contains(&"atareao".to_owned()));
        assert!(red.shared_with.contains(&"otra".to_owned()));
        let atareao = foto
            .cards
            .iter()
            .find(|tarjeta| tarjeta.name == "atareao")
            .expect("tarjeta");
        assert!(atareao.resource_ids.contains(&"app.network".to_owned()));
        assert!(atareao.resource_ids.contains(&"datos.volume".to_owned()));
        assert_eq!(atareao.shared_resource_ids, vec!["app.network".to_owned()]);
        let huerfano = foto
            .resources
            .iter()
            .find(|recurso| recurso.id == "huerfano.volume")
            .expect("recurso sin uso visible");
        assert!(huerfano.used_by.is_empty());
        assert!(!huerfano.shared);
    }

    #[test]
    fn externos_sin_quadlet_de_cada_tipo() {
        let (_dir, foto) = foto(
            &[("web.container", "[Container]\nImage=nginx\n")],
            Ok(Vec::new()),
            Ok(Inventario {
                contenedores: vec![
                    contenedor("c1", "systemd-web", "running"),
                    contenedor("c2", "a-mano", "running"),
                ],
                volumenes: vec![VolumenReal {
                    nombre: "suelto".to_owned(),
                    ..VolumenReal::default()
                }],
                redes: vec![RedReal {
                    nombre: "suelta".to_owned(),
                    ..RedReal::default()
                }],
                imagenes: vec![
                    ImagenReal {
                        id: "sha256:aaa".to_owned(),
                        etiquetas_repo: vec!["docker.io/library/nginx:latest".to_owned()],
                        ..ImagenReal::default()
                    },
                    ImagenReal {
                        id: "sha256:bbb".to_owned(),
                        etiquetas_repo: vec!["docker.io/library/redis:latest".to_owned()],
                        ..ImagenReal::default()
                    },
                ],
            }),
        );

        let tipos: Vec<&str> = foto.externals.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(tipos, vec!["container", "image", "network", "volume"]);
        assert!(
            foto.externals.iter().all(
                |externo| codigos(&externo.discrepancies).contains(&"external_without_quadlet")
            )
        );
        // La imagen declarada por el servicio no es externa.
        assert!(
            !foto
                .externals
                .iter()
                .any(|externo| externo.name.contains("nginx"))
        );
    }

    #[test]
    fn discrepancias_pendiente_fallida_viva_y_no_creado() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        for (nombre, contenido) in [
            ("nuevo.container", "[Container]\nImage=nginx\n"),
            (
                "roto.container",
                "[Container]\nImage=api\nLogDriver=k8s-file\n",
            ),
            ("datos.volume", "[Volume]\n"),
        ] {
            std::fs::write(raiz.join(nombre), contenido).expect("fixture");
        }
        // nuevo: sin unidad cargada. roto: unidad fallida. datos: cargada.
        let unidades = vec![
            unidad(&raiz, "roto.service", "roto.container", ActiveState::Failed),
            unidad(
                &raiz,
                "datos-volume.service",
                "datos.volume",
                ActiveState::Active,
            ),
        ];
        let inventario = Inventario {
            contenedores: vec![contenedor("c1", "systemd-roto", "running")],
            ..Inventario::default()
        };

        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        let nuevo = foto
            .services
            .iter()
            .find(|s| s.id == "nuevo.container")
            .expect("servicio nuevo");
        assert_eq!(nuevo.state, "unit_not_loaded");
        assert!(codigos(&nuevo.discrepancies).contains(&"pending_daemon_reload"));
        let roto = foto
            .services
            .iter()
            .find(|s| s.id == "roto.container")
            .expect("servicio roto");
        assert_eq!(roto.state, "failed");
        assert!(codigos(&roto.discrepancies).contains(&"unit_failed_container_alive"));
        assert!(codigos(&roto.discrepancies).contains(&"log_driver_not_journald"));
        let datos = foto
            .resources
            .iter()
            .find(|r| r.id == "datos.volume")
            .expect("recurso");
        assert_eq!(datos.state, "not_created");
        assert!(codigos(&datos.discrepancies).contains(&"resource_not_created"));
    }

    #[test]
    fn nombres_personalizados_y_referencia_cruda_por_nombre() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        for (nombre, contenido) in [
            (
                "web.container",
                "[Container]\nImage=nginx\nContainerName=mi-web\nNetwork=mi-red\nVolume=mi-datos:/data\n\n[Install]\nServiceName=web-publica.service\n",
            ),
            ("app.network", "[Network]\nNetworkName=mi-red\n"),
            ("datos.volume", "[Volume]\nVolumeName=mi-datos\n"),
        ] {
            std::fs::write(raiz.join(nombre), contenido).expect("fixture");
        }
        let unidades = unidades_para(
            &raiz,
            &[
                ("web.container", "web-publica.service"),
                ("app.network", "app-network.service"),
                ("datos.volume", "datos-volume.service"),
            ],
        );
        let inventario = Inventario {
            contenedores: vec![contenedor("c1", "mi-web", "running")],
            volumenes: vec![VolumenReal {
                nombre: "mi-datos".to_owned(),
                ..VolumenReal::default()
            }],
            redes: vec![RedReal {
                nombre: "mi-red".to_owned(),
                ..RedReal::default()
            }],
            ..Inventario::default()
        };

        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        let web = &foto.services[0];
        assert_eq!(web.systemd.expected_unit, "web-publica.service");
        assert_eq!(web.systemd.loaded, Some(true));
        assert_eq!(web.podman.name.as_deref(), Some("mi-web"));
        assert_eq!(web.state, "running");
        let crudas: Vec<&Referencia> = web
            .references
            .iter()
            .filter(|referencia| referencia.by_name)
            .collect();
        assert_eq!(crudas.len(), 2, "{:?}", web.references);
        assert!(
            codigos(&web.discrepancies)
                .iter()
                .filter(|codigo| **codigo == "reference_by_name")
                .count()
                == 2
        );
        assert!(foto.externals.is_empty(), "{:?}", foto.externals);
    }

    #[test]
    fn conflicto_de_nombre_real_bloquea() {
        let (_dir, foto) = foto(
            &[
                (
                    "uno.container",
                    "[Container]\nImage=nginx\nContainerName=mismo\n",
                ),
                (
                    "dos.container",
                    "[Container]\nImage=api\nContainerName=mismo\n",
                ),
            ],
            Ok(Vec::new()),
            Ok(Inventario::default()),
        );

        assert_eq!(foto.services.len(), 2);
        assert!(foto.services.iter().all(|servicio| servicio.blocked));
        assert!(
            foto.services
                .iter()
                .all(|servicio| codigos(&servicio.discrepancies).contains(&"name_conflict"))
        );
        assert!(foto.cards.iter().all(|tarjeta| tarjeta.state == "blocked"));
    }

    #[test]
    fn referencia_pod_no_soportada_y_rota() {
        let (_dir, foto) = foto(
            &[(
                "web.container",
                "[Container]\nImage=nginx\nPod=grupo.pod\nNetwork=falta.network\n",
            )],
            Ok(Vec::new()),
            Ok(Inventario::default()),
        );

        let web = &foto.services[0];
        assert!(codigos(&web.discrepancies).contains(&"unsupported_reference"));
        assert!(codigos(&web.discrepancies).contains(&"broken_reference"));
        assert!(web.blocked);
    }

    /// Resolución enseñable: `%h` y absoluto fuera de la raíz son
    /// editables, directorio no regular, roto con padre, no accesible
    /// sin padre con montaje exacto, especificador sin expandir y
    /// Quadlet destino dirigido a su editor.
    #[test]
    fn referencias_de_archivo_se_resuelven_contra_el_disco() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().join("quadlets");
        let home = dir.path().join("home");
        std::fs::create_dir_all(&raiz).expect("raíz");
        std::fs::create_dir_all(home.join(".config")).expect("home");
        std::fs::write(home.join(".config/web.env"), "CLAVE=valor\n").expect("env");
        let secreto = dir.path().join("secreto.json");
        std::fs::write(&secreto, "{}\n").expect("secreto");
        let datos = dir.path().join("datos");
        std::fs::create_dir(&datos).expect("datos");
        std::fs::write(raiz.join("vecino.container"), "[Container]\nImage=nginx\n")
            .expect("vecino");
        let web = format!(
            "[Container]\nImage=nginx\nEnvironmentFile=%h/.config/web.env\nAuthFile={}\nVolume={}:/data\nEnvironmentFile={}/falta.env\nEnvironmentFile=/no-existe-podpot/secreto.env\nEnvironmentFile=%t/web.env\nEnvironmentFile=vecino.container\n",
            secreto.display(),
            datos.display(),
            home.display()
        );
        std::fs::write(raiz.join("web.container"), web).expect("web");

        let foto = construir_desde_con_home(
            descubrir(&raiz),
            Ok(Vec::new()),
            Ok(Inventario::default()),
            None,
            Some(&home),
            None,
        );
        let web = foto
            .services
            .iter()
            .find(|servicio| servicio.id == "web.container")
            .expect("web");
        let por_valor = |valor: &str| {
            web.references
                .iter()
                .find(|referencia| referencia.value == valor)
                .unwrap_or_else(|| panic!("referencia {valor}"))
        };

        let env = por_valor("%h/.config/web.env");
        assert_eq!(env.resolution, "accessible");
        assert!(env.editable);
        assert_eq!(
            env.file_path.as_deref(),
            Some(home.join(".config/web.env").display().to_string().as_str())
        );
        assert!(env.real_path.is_some());
        assert!(env.modified_at.is_some());

        let auth = por_valor(&secreto.display().to_string());
        assert!(auth.editable, "fuera de la raíz también es editable");

        let volumen = web
            .references
            .iter()
            .find(|referencia| referencia.key == "Volume")
            .expect("volumen");
        assert_eq!(volumen.resolution, "not_regular_file");
        assert!(!volumen.editable);
        assert!(
            volumen
                .unavailable_reason
                .as_deref()
                .is_some_and(|motivo| motivo.contains("directorio"))
        );

        let roto = por_valor(&format!("{}/falta.env", home.display()));
        assert_eq!(roto.resolution, "broken");
        assert!(!roto.editable);
        assert!(roto.missing_mount.is_none());

        let fuera = por_valor("/no-existe-podpot/secreto.env");
        assert_eq!(fuera.resolution, "inaccessible");
        assert_eq!(
            fuera.missing_mount.as_deref(),
            Some("Volume=/no-existe-podpot:/no-existe-podpot:rw")
        );

        let especificador = por_valor("%t/web.env");
        assert_eq!(especificador.resolution, "inaccessible");
        assert!(especificador.missing_mount.is_none());
        assert!(
            especificador
                .unavailable_reason
                .as_deref()
                .is_some_and(|motivo| motivo.contains("%t"))
        );

        let quadlet = por_valor("vecino.container");
        assert_eq!(quadlet.resolution, "accessible");
        assert!(!quadlet.editable);
        assert_eq!(quadlet.target_id.as_deref(), Some("vecino.container"));
    }

    /// El montaje canónico `Volume=%t:%t` se resuelve con el
    /// directorio de ejecución del despliegue y no acusa al
    /// despliegue recomendado, como en la pasada del
    /// 2027-01-02. Sin directorio conocido, el test anterior
    /// ya cubre el no accesible con motivo.
    #[test]
    fn volumen_runtime_se_expande_con_el_directorio_de_ejecucion() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().join("quadlets");
        let runtime = dir.path().join("run-user");
        std::fs::create_dir_all(&raiz).expect("raíz");
        std::fs::create_dir_all(&runtime).expect("runtime");
        std::fs::write(runtime.join("web.env"), "CLAVE=valor\n").expect("env");
        std::fs::write(
            raiz.join("podpot.container"),
            "[Container]\nImage=localhost/podpot:prueba\nVolume=%t:%t\nEnvironmentFile=%t/web.env\n",
        )
        .expect("propia");

        let foto = construir_desde_con_home_y_runtime(
            descubrir(&raiz),
            Ok(Vec::new()),
            Ok(Inventario::default()),
            None,
            None,
            Some(&runtime),
            None,
        );
        let propia = &foto.services[0];
        assert!(
            !codigos(&propia.discrepancies).contains(&"inaccessible_reference"),
            "{:?}",
            propia.discrepancies
        );
        let volumen = propia
            .references
            .iter()
            .find(|referencia| referencia.key == "Volume")
            .expect("volumen");
        assert_eq!(volumen.resolution, "not_regular_file");
        assert_eq!(
            volumen.file_path.as_deref(),
            Some(runtime.display().to_string().as_str())
        );
        let env = propia
            .references
            .iter()
            .find(|referencia| referencia.key == "EnvironmentFile")
            .expect("env");
        assert_eq!(env.resolution, "accessible");
        assert!(env.editable);
    }

    /// Un referenciado más nuevo que el arranque marca pendiente el
    /// servicio y la tarjeta; el de un recurso marca el recurso y las
    /// tarjetas que lo usan.
    #[test]
    fn referenciado_mas_nuevo_marca_pendiente() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().join("quadlets");
        std::fs::create_dir_all(&raiz).expect("raíz");
        let env = dir.path().join("web.env");
        std::fs::write(
            raiz.join("web.container"),
            format!(
                "[Container]\nImage=app.build\nLabel=podpot.stack=atareao\nEnvironmentFile={}\n",
                env.display()
            ),
        )
        .expect("web");
        std::fs::write(
            raiz.join("app.build"),
            "[Build]\nFile=Containerfile\nImageTag=localhost/app:latest\n",
        )
        .expect("build");
        std::fs::write(&env, "CLAVE=valor\n").expect("env");
        std::fs::write(raiz.join("Containerfile"), "FROM nginx\n").expect("containerfile");

        // Fechas fijas y separadas, estampadas a mano: los Quadlets
        // quedan antes del arranque y los referenciados después, así
        // la marca solo puede venir del referenciado. Nada de fiar la
        // separación al reloj de pared contra la fecha que el sistema
        // de archivos estampe al escribir: la comparación del modelo
        // es en segundos y un referenciado estampado en el mismo
        // segundo que el arranque no marca, que es lo correcto.
        let arranque = 1_700_001_800;
        let estampar = |ruta: &Path, segundos: u64| {
            std::fs::File::options()
                .write(true)
                .open(ruta)
                .expect("abrir para estampar")
                .set_modified(UNIX_EPOCH + std::time::Duration::from_secs(segundos))
                .expect("estampar fecha");
        };
        estampar(&raiz.join("web.container"), arranque - 1800);
        estampar(&raiz.join("app.build"), arranque - 1800);
        estampar(&env, arranque + 1800);
        estampar(&raiz.join("Containerfile"), arranque + 1800);

        let unidades = vec![
            unidad_con_arranque(
                &raiz,
                "web.service",
                "web.container",
                ActiveState::Active,
                Some(arranque),
            ),
            unidad_con_arranque(
                &raiz,
                "app-build.service",
                "app.build",
                ActiveState::Active,
                Some(arranque),
            ),
        ];
        let inventario = Inventario {
            contenedores: vec![contenedor("c1", "systemd-web", "running")],
            ..Inventario::default()
        };
        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        let web = &foto.services[0];
        assert_eq!(web.pending_change.status, "pending");
        assert_eq!(
            web.pending_change.affected_cards,
            vec!["atareao".to_owned()]
        );
        let build = foto
            .resources
            .iter()
            .find(|recurso| recurso.id == "app.build")
            .expect("build");
        assert_eq!(build.pending_change.status, "pending");
        assert_eq!(
            build.pending_change.affected_services,
            vec!["web.container".to_owned()]
        );
        assert_eq!(foto.cards[0].pending_change.status, "pending");
    }

    #[test]
    fn capas_degradadas_sin_inventar_estados() {
        let (_dir, foto) = foto(
            &[(
                "web.container",
                "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
            )],
            Err(()),
            Err(()),
        );

        assert_eq!(foto.layers.systemd.status, "degraded");
        assert_eq!(foto.layers.podman.status, "degraded");
        assert_eq!(foto.layers.files.status, "ok");
        let web = &foto.services[0];
        assert_eq!(web.systemd.loaded, None);
        assert_eq!(web.podman.present, None);
        assert_eq!(web.state, "unknown");
        assert!(
            !codigos(&web.discrepancies).contains(&"pending_daemon_reload"),
            "sin bus no se finge pendiente: {:?}",
            web.discrepancies
        );
        assert!(foto.externals.is_empty());
    }

    #[test]
    fn raiz_ausente_degrada_archivos() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().join("no-existe");

        let foto = construir_desde(
            descubrir(&raiz),
            Ok(Vec::new()),
            Ok(Inventario::default()),
            None,
        );

        assert_eq!(foto.layers.files.status, "degraded");
        assert!(foto.cards.is_empty());
        assert!(codigos(&foto.discrepancies).contains(&"layer_unavailable"));
    }

    #[test]
    fn imagen_resultante_de_build_es_referencia_al_recurso() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        for (nombre, contenido) in [
            ("web.container", "[Container]\nImage=mi-app:latest\n"),
            (
                "app.build",
                "[Build]\nImageTag=mi-app:latest\nFile=Containerfile\n",
            ),
        ] {
            std::fs::write(raiz.join(nombre), contenido).expect("fixture");
        }
        std::fs::write(raiz.join("Containerfile"), "FROM scratch\n").expect("fixture");
        let unidades = unidades_para(
            &raiz,
            &[
                ("web.container", "web.service"),
                ("app.build", "app-build.service"),
            ],
        );
        let inventario = Inventario {
            contenedores: vec![contenedor("c1", "systemd-web", "running")],
            imagenes: vec![ImagenReal {
                id: "sha256:ccc".to_owned(),
                etiquetas_repo: vec!["localhost/mi-app:latest".to_owned()],
                ..ImagenReal::default()
            }],
            ..Inventario::default()
        };

        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        let build = foto
            .resources
            .iter()
            .find(|recurso| recurso.id == "app.build")
            .expect("ficha del build");
        assert_eq!(build.state, "created");
        assert_eq!(build.used_by.len(), 1);
        assert!(foto.externals.is_empty(), "{:?}", foto.externals);
    }

    /// La marca pendiente: archivo más nuevo que el arranque marca
    /// servicio y tarjeta con la discrepancia; sin fecha, desconocido;
    /// arrancado después del archivo, ninguno.
    #[test]
    fn marca_pendiente_por_fecha_de_arranque() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        std::fs::write(
            raiz.join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        )
        .expect("fixture");
        let inventario = || Inventario {
            contenedores: vec![contenedor("c1", "systemd-web", "running")],
            ..Inventario::default()
        };

        // Arrancó en la época: el archivo es más nuevo.
        let foto = construir_desde(
            descubrir(&raiz),
            Ok(vec![unidad_con_arranque(
                &raiz,
                "web.service",
                "web.container",
                ActiveState::Active,
                Some(1),
            )]),
            Ok(inventario()),
            None,
        );
        let web = &foto.services[0];
        assert_eq!(web.pending_change.status, "pending");
        assert_eq!(
            web.pending_change.affected_cards,
            vec!["atareao".to_owned()]
        );
        assert!(codigos(&web.discrepancies).contains(&"pending_apply"));
        assert_eq!(foto.cards[0].pending_change.status, "pending");
        assert_eq!(web.systemd.started_at, Some(1));

        // Sin fecha de arranque: desconocido honesto, sin discrepancia.
        let foto = construir_desde(
            descubrir(&raiz),
            Ok(vec![unidad(
                &raiz,
                "web.service",
                "web.container",
                ActiveState::Active,
            )]),
            Ok(inventario()),
            None,
        );
        assert_eq!(foto.services[0].pending_change.status, "unknown");
        assert!(!codigos(&foto.services[0].discrepancies).contains(&"pending_apply"));

        // Arrancó después de guardar el archivo: nada pendiente.
        let futuro = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("reloj")
            .as_secs()
            + 3600;
        let foto = construir_desde(
            descubrir(&raiz),
            Ok(vec![unidad_con_arranque(
                &raiz,
                "web.service",
                "web.container",
                ActiveState::Active,
                Some(futuro),
            )]),
            Ok(inventario()),
            None,
        );
        assert_eq!(foto.services[0].pending_change.status, "none");
    }

    /// Un recurso compartido cambiado lista todas las tarjetas
    /// afectadas, y cada tarjeta hereda la marca.
    #[test]
    fn recurso_compartido_lista_tarjetas_afectadas() {
        let dir = tempfile::tempdir().expect("temporal");
        let raiz = dir.path().to_path_buf();
        for (nombre, contenido) in [
            (
                "web.container",
                "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nVolume=datos.volume:/data\n",
            ),
            (
                "api.container",
                "[Container]\nImage=api\nLabel=podpot.stack=otra\nVolume=datos.volume:/data\n",
            ),
            ("datos.volume", "[Volume]\n"),
        ] {
            std::fs::write(raiz.join(nombre), contenido).expect("fixture");
        }
        let unidades = vec![
            unidad_con_arranque(
                &raiz,
                "web.service",
                "web.container",
                ActiveState::Active,
                Some(1),
            ),
            unidad_con_arranque(
                &raiz,
                "api.service",
                "api.container",
                ActiveState::Active,
                Some(1),
            ),
            unidad_con_arranque(
                &raiz,
                "datos-volume.service",
                "datos.volume",
                ActiveState::Active,
                Some(1),
            ),
        ];
        let inventario = Inventario {
            contenedores: vec![
                contenedor("c1", "systemd-web", "running"),
                contenedor("c2", "systemd-api", "running"),
            ],
            volumenes: vec![VolumenReal {
                nombre: "systemd-datos".to_owned(),
                ..VolumenReal::default()
            }],
            ..Inventario::default()
        };

        let foto = construir_desde(descubrir(&raiz), Ok(unidades), Ok(inventario), None);

        let datos = foto
            .resources
            .iter()
            .find(|r| r.id == "datos.volume")
            .expect("recurso");
        assert!(datos.shared);
        assert_eq!(datos.pending_change.status, "pending");
        assert_eq!(
            datos.pending_change.affected_cards,
            vec!["atareao".to_owned(), "otra".to_owned()]
        );
        assert_eq!(
            datos.pending_change.affected_services,
            vec!["api.container".to_owned(), "web.container".to_owned()]
        );
        assert!(codigos(&datos.discrepancies).contains(&"pending_apply"));
        for tarjeta in &foto.cards {
            assert_eq!(tarjeta.pending_change.status, "pending", "{}", tarjeta.name);
        }
    }
}

//! La capa de systemd: el vocabulario de las unidades y el contrato del cliente.
//!
//! Una quadlet **es** una unidad de systemd, así que el estado autoritativo vive
//! en systemd y no en Podman. Este módulo fija cómo se llama una unidad, cuál es
//! su estado y cómo se escapa su nombre para D-Bus; el cliente real y su doble de
//! pruebas viven en los submódulos.

use std::fmt;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use serde::{Serialize, Serializer};
use thiserror::Error;
use tokio::sync::broadcast;

pub mod dbus;
/// El doble de systemd: solo en tests y desarrollo debug.
///
/// En release no compila, y la configuración rechaza pedirlo: un panel
/// enseñando unidades inventadas creyendo que enseña la máquina es peor
/// que un panel que no arranca.
#[cfg(any(test, debug_assertions))]
pub mod fake;

/// Las extensiones de unidad que podpot acepta como nombre de unidad.
///
/// No es una lista de todo lo que systemd conoce, sino de lo que una quadlet
/// puede generar: `.container` da `<stem>.service`, y los tipos con sufijo
/// (`.volume`, `.network`, `.pod`, `.kube`, `.image`, `.build`) dan
/// `<stem>-<tipo>.service`. Las unidades «crudas» (`.socket`, `.mount`, `.timer`)
/// conservan su propio nombre.
const SUFIJOS_DE_UNIDAD: &[&str] = &[
    ".service",
    ".socket",
    ".timer",
    ".mount",
    ".target",
    ".path",
    ".slice",
    ".scope",
    ".device",
    ".automount",
    ".swap",
];

/// El error de la capa de systemd.
///
/// Cada variante distingue un desenlace distinto porque la traducción a HTTP no
/// es la misma: una unidad que no existe es un `404`, un job que falla es un
/// `502` y un bus que no contesta es un `503`. El `Display` —que **sí** puede
/// nombrar la causa entera, porque acaba en el registro— no se publica nunca al
/// cliente: `src/error.rs` construye su propio mensaje para cada variante.
#[derive(Debug, Error)]
pub enum SystemdError {
    /// El nombre no es un nombre de unidad de systemd.
    #[error("`{name}` no es un nombre de unidad de systemd")]
    InvalidUnitName {
        /// El nombre tal y como llegó.
        name: String,
    },

    /// La unidad no existe en el manager.
    #[error("la unidad `{unit}` no existe")]
    UnitNotFound {
        /// Nombre de la unidad.
        unit: String,
    },

    /// El job de la operación terminó sin llegar al estado pedido.
    #[error("la operación `{action}` sobre `{unit}` terminó como `{result}`")]
    OperationFailed {
        /// Nombre de la unidad.
        unit: String,
        /// La acción pedida.
        action: &'static str,
        /// El resultado que informó systemd (`failed`, `timeout`, `canceled`, …).
        result: String,
    },

    /// El gestor rechazó la operación sobre la unidad.
    ///
    /// No es un fallo de transporte: el bus contestó y fue el gestor el que dijo
    /// que no —la unidad está enmascarada, no se puede cargar, la transacción que
    /// pide es destructiva o cíclica…—. Tampoco es culpa de quien llama: el
    /// sistema es el que se niega, y de ahí que sea un `502` y no un `4xx`.
    ///
    /// La causa va detrás de un `Box<dyn Error>` por la misma razón que en
    /// [`SystemdError::Transport`]; el texto no sale al cliente.
    #[error("el gestor rechazó la operación sobre `{unit}`: {causa}")]
    UnitRejected {
        /// Nombre de la unidad.
        unit: String,
        /// La negativa, tal y como la informó el gestor.
        #[source]
        causa: Box<dyn std::error::Error + Send + Sync>,
    },

    /// La operación no terminó dentro del plazo.
    #[error("la operación sobre `{unit}` no terminó en el plazo esperado")]
    TimedOut {
        /// Nombre de la unidad.
        unit: String,
    },

    /// El gestor no pudo recargar su configuración.
    ///
    /// No es un fallo de transporte ni de la petición: el bus contestó y fue el
    /// gestor el que dijo que no podía recargar —o la recarga falló—, así que se
    /// traduce como un `502`, igual que una unidad rechazada.
    #[error("el gestor de systemd no pudo recargar su configuración: {causa}")]
    ReloadFailed {
        /// La negativa, tal y como la informó el gestor.
        #[source]
        causa: Box<dyn std::error::Error + Send + Sync>,
    },

    /// No se pudo hablar con el gestor de systemd.
    ///
    /// La causa va detrás de un `Box<dyn Error>` —y no de un tipo de `zbus`— para
    /// que el doble de pruebas pueda construirla sin una conexión de verdad; el
    /// texto de esa causa puede llevar object paths, así que **no** sale al
    /// cliente: `src/error.rs` responde con un mensaje genérico.
    #[error("no se pudo hablar con el gestor de systemd del usuario: {causa}")]
    Transport {
        /// La causa, tal y como la informó la biblioteca.
        #[source]
        causa: Box<dyn std::error::Error + Send + Sync>,
    },
}

/// El nombre de una unidad de systemd.
///
/// Es un tipo propio y no un `String` porque hay dos cosas que **no** se pueden
/// hacer con él y con un `String` sí: pasarlo crudo a una ruta de D-Bus —para eso
/// está [`UnitName::escaped`]— y aceptar cualquier cosa como unidad. Un
/// `UnitName` sólo existe si se construyó por [`UnitName::parse`], así que quien
/// lo tiene en la mano sabe que el nombre es válido.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitName(String);

impl UnitName {
    /// Valida y envuelve un nombre de unidad.
    ///
    /// Se exige un sufijo conocido y se rechazan las barras —un nombre de unidad
    /// no lleva rutas, y dejar pasar una convertiría el nombre en una ruta de
    /// D-Bus arbitraria—, los espacios **interiores** y los caracteres de
    /// control: systemd no admite ninguno de los dos en un nombre, y colarlos en
    /// una ruta de D-Bus sería colar basura. No es una lista blanca de lo
    /// permitido: `\`, `@` y `:` son válidos y siguen pasando.
    pub fn parse(name: &str) -> Result<Self, SystemdError> {
        let invalido = || SystemdError::InvalidUnitName {
            name: name.to_owned(),
        };

        if name.is_empty()
            || name.contains('/')
            || name.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(invalido());
        }

        if !SUFIJOS_DE_UNIDAD
            .iter()
            .any(|sufijo| name.ends_with(sufijo))
        {
            return Err(invalido());
        }

        Ok(Self(name.to_owned()))
    }

    /// El nombre tal cual, sin escapar.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// El nombre escapado, tal y como systemd lo usa en las rutas de D-Bus.
    ///
    /// `foo-bar.service` es `/org/freedesktop/systemd1/unit/foo_2dbar_2eservice`.
    /// La regla, comprobada contra el systemd 262 de esta máquina, es que **todo**
    /// byte que no sea `[A-Za-z0-9]` se sustituye por `_` y su código en
    /// hexadecimal minúscula de dos dígitos —de ahí `_2d` para `-`, `_2e` para
    /// `.`, `_40` para `@`, `_5c` para `\`, `_3a` para `:` y `_5f` para el propio
    /// `_`—, que es lo que hace el escape inequívoco.
    pub fn escaped(&self) -> String {
        let mut escapado = String::with_capacity(self.0.len());

        for byte in self.0.bytes() {
            if byte.is_ascii_alphanumeric() {
                escapado.push(char::from(byte));
            } else {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                escapado.push('_');
                escapado.push(char::from(HEX[usize::from(byte >> 4)]));
                escapado.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
        }

        escapado
    }

    /// La ruta de la unidad en el árbol de objetos del gestor.
    ///
    /// Es la forma escapada ([`UnitName::escaped`]) colgando de
    /// `/org/freedesktop/systemd1/unit/`: `centinela-db.service` es
    /// `/org/freedesktop/systemd1/unit/centinela_2ddb_2eservice`. Es la ruta a
    /// la que systemd expone las propiedades de la unidad, y sólo la construye
    /// este método: el nombre crudo no viaja nunca como ruta.
    pub fn object_path(&self) -> String {
        format!("/org/freedesktop/systemd1/unit/{}", self.escaped())
    }

    /// Envuelve un nombre **sin validarlo**.
    ///
    /// Es la puerta del propio crate para los nombres que controla de antemano
    /// —los datos de demostración del doble de systemd—: pasarlos por
    /// [`UnitName::parse`] obligaría a elegir entre un `expect` (prohibido fuera
    /// de las pruebas) o silenciar un fallo que no puede ocurrir. Es
    /// `pub(crate)`: desde fuera del crate, todo nombre entra por `parse`.
    pub(crate) fn sin_validar(nombre: &str) -> Self {
        Self(nombre.to_owned())
    }
}

impl fmt::Display for UnitName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for UnitName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

/// El `ActiveState` de una unidad: si está viva, parada o rota.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveState {
    /// En ejecución.
    Active,
    /// Parada.
    Inactive,
    /// Falló.
    Failed,
    /// Arrancando.
    Activating,
    /// Parándose.
    Deactivating,
    /// Recargando su configuración.
    Reloading,
    /// En mantenimiento.
    Maintenance,
    /// Cualquier estado que esta versión no conozca, sin perderlo por el camino.
    Unknown(String),
}

impl ActiveState {
    /// Lee el `ActiveState` tal y como lo publica systemd.
    pub fn from_dbus(estado: &str) -> Self {
        match estado {
            "active" => Self::Active,
            "inactive" => Self::Inactive,
            "failed" => Self::Failed,
            "activating" => Self::Activating,
            "deactivating" => Self::Deactivating,
            "reloading" => Self::Reloading,
            "maintenance" => Self::Maintenance,
            otro => Self::Unknown(otro.to_owned()),
        }
    }

    /// El estado tal y como lo publica systemd.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
            Self::Failed => "failed",
            Self::Activating => "activating",
            Self::Deactivating => "deactivating",
            Self::Reloading => "reloading",
            Self::Maintenance => "maintenance",
            Self::Unknown(otro) => otro,
        }
    }
}

impl fmt::Display for ActiveState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ActiveState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// El `UnitFileState` de una unidad: de dónde viene.
///
/// A podpot sólo le importa una cosa de aquí: que `generated` es lo que delata a
/// una unidad creada por el generador de quadlets, que no es ni `enabled` ni
/// `disabled`. `transient` **no** cuenta como `generated`: una unidad transitoria
/// se crea en tiempo de ejecución y no sale de ningún fichero, así que no puede
/// ser una quadlet —que siempre es un fichero del que el generador **deriva** una
/// unidad—.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitFileState {
    /// Habilitada.
    Enabled,
    /// Deshabilitada.
    Disabled,
    /// Estática: no se habilita, pero se puede arrancar.
    Static,
    /// **Generada** por el generador de quadlets.
    Generated,
    /// Creada en tiempo de ejecución, sin fichero de unidad detrás.
    ///
    /// Es lo que systemd informa de los `scope` de sesión
    /// (`app-…-transient-13530.scope`) y de los `dbus-:1.2-…@0.service`. No sale
    /// de un fichero, así que **no** es una quadlet.
    Transient,
    /// Un alias de otra unidad.
    Alias,
    /// Enmascarada.
    Masked,
    /// Enlazada a un fichero externo.
    Linked,
    /// Indirecta.
    Indirect,
    /// Cualquier estado que esta versión no conozca.
    Unknown(String),
}

impl UnitFileState {
    /// Lee el `UnitFileState` tal y como lo publica systemd.
    pub fn from_dbus(estado: &str) -> Self {
        match estado {
            "enabled" | "enabled-runtime" => Self::Enabled,
            "disabled" => Self::Disabled,
            "static" => Self::Static,
            "generated" => Self::Generated,
            "transient" => Self::Transient,
            "alias" => Self::Alias,
            "masked" | "masked-runtime" => Self::Masked,
            "linked" | "linked-runtime" => Self::Linked,
            "indirect" => Self::Indirect,
            otro => Self::Unknown(otro.to_owned()),
        }
    }

    /// El estado tal y como lo publica systemd.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Static => "static",
            Self::Generated => "generated",
            Self::Transient => "transient",
            Self::Alias => "alias",
            Self::Masked => "masked",
            Self::Linked => "linked",
            Self::Indirect => "indirect",
            Self::Unknown(otro) => otro,
        }
    }

    /// ¿El gestor marca la unidad como generada?
    ///
    /// Es el primer filtro del descubrimiento: las quadlets aparecen como
    /// `generated`, **no** como `enabled` ni `disabled`, así que tratarlas como
    /// unidades normales las dejaría fuera del listado. Una unidad `transient`
    /// —sin fichero— **no** cuenta.
    pub fn is_generated(&self) -> bool {
        matches!(self, Self::Generated)
    }
}

impl fmt::Display for UnitFileState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for UnitFileState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// El fichero del que systemd generó una unidad.
///
/// Existe porque `UnitFileState=generated` **no** basta para reconocer una
/// quadlet: systemd llama `generated` a todo lo que sale de un generador, y de
/// ahí salen también las unidades de inicio automático de escritorio
/// (`app-…@autostart.service`, generadas a partir de un `.desktop`) y las
/// unidades **transitorias** (`app-…-transient-13530.scope`, sin fichero alguno).
/// Las primeras se distinguen por la extensión; las segundas, porque no tienen
/// procedencia: una quadlet **siempre** viene de un fichero.
///
/// **No viaja al cliente**: la API publica nombre y estados, no rutas del
/// sistema de ficheros del usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnitOrigin(String);

impl UnitOrigin {
    /// La procedencia, a partir de la ruta que informa el gestor.
    pub fn desde(origen: &str) -> Self {
        Self(origen.to_owned())
    }

    /// Una procedencia que no se pudo leer.
    ///
    /// Es «sin fichero»: una unidad transitoria no tiene fichero de origen, y por
    /// eso mismo **no** es una quadlet (ver [`UnitOrigin::es_fuente_de_quadlet`]).
    pub fn desconocido() -> Self {
        Self(String::new())
    }

    /// La ruta del fichero de origen, tal cual.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// El nombre de fichero de la quadlet: el **basename** de la procedencia.
    ///
    /// Es la identidad con la que operan `PATCH`/`DELETE /api/v1/quadlets/{name}`
    /// —el fichero `<stem>.<kind>`, p. ej. `web.container`—. Se publica **sólo**
    /// este último componente y nunca la ruta entera, que es una ruta del sistema
    /// de ficheros del usuario. Devuelve `None` cuando la procedencia es
    /// desconocida: una unidad transitoria no tiene fichero.
    pub fn file_name(&self) -> Option<&str> {
        if self.es_desconocido() {
            return None;
        }

        std::path::Path::new(&self.0)
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
    }

    /// El directorio que contiene el fichero de origen.
    ///
    /// Es la fuente real de la quadlet: systemd genera la unidad desde ahí, y es
    /// donde debe estar un eventual `groups.toml`. Una procedencia relativa sin
    /// directorio (`web.container`) no produce un directorio ficticio.
    pub fn directorio(&self) -> Option<PathBuf> {
        if self.es_desconocido() {
            return None;
        }

        Path::new(&self.0)
            .parent()
            .filter(|directorio| !directorio.as_os_str().is_empty())
            .map(Path::to_path_buf)
    }

    /// ¿No se pudo leer la procedencia?
    pub fn es_desconocido(&self) -> bool {
        self.0.is_empty()
    }

    /// ¿Esta procedencia es la de un fichero del que puede salir una quadlet?
    ///
    /// Es la mitad de [`UnitStatus::is_quadlet`] que mira la procedencia; ver
    /// allí por qué `UnitFileState=generated` no basta. Tres casos:
    ///
    /// * **Sin fichero**: no. Es lo que delata a una unidad transitoria, que
    ///   systemd marca como `generated` pero que no salió de ningún fichero.
    /// * **Extensión de quadlet** ([`QUADLET_EXTENSIONS`]): sí.
    /// * **Cualquier otra extensión con fichero**: sí, por prudencia —una
    ///   extensión desconocida puede ser un tipo de quadlet que esta versión aún
    ///   no nombre—, salvo las de escritorio ([`EXTENSIONES_DE_ESCRITORIO`]), que
    ///   salen del mismo generador y **con** fichero pero no son quadlets.
    pub fn es_fuente_de_quadlet(&self) -> bool {
        // Sin fichero no hay quadlet: es una unidad transitoria.
        if self.es_desconocido() {
            return false;
        }

        // Con fichero, una extensión de quadlet lo confirma…
        if es_origen_de_quadlet(self.as_str()) {
            return true;
        }

        // …y una que no conozcamos no lo descarta, salvo las de escritorio.
        !termina_en(self.as_str(), EXTENSIONES_DE_ESCRITORIO)
    }
}

/// El estado de una unidad, tal y como lo informa podpot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnitStatus {
    /// El nombre de la unidad.
    pub name: UnitName,
    /// Si está viva, parada o rota.
    pub active_state: ActiveState,
    /// El subestado (`running`, `dead`, `exited`, …).
    pub sub_state: String,
    /// De dónde viene la unidad: para una quadlet, `generated`.
    pub unit_file_state: UnitFileState,
    /// El fichero del que systemd la generó. No se publica.
    #[serde(skip)]
    pub origin: UnitOrigin,
}

impl UnitStatus {
    /// ¿La unidad la generó un generador de systemd?
    pub fn is_generated(&self) -> bool {
        self.unit_file_state.is_generated()
    }

    /// ¿Es una quadlet de Podman?
    ///
    /// La regla vive aquí, y no en cada cliente, porque los dos tienen que
    /// contestar lo mismo. Dos condiciones, y las dos hacen falta:
    ///
    /// * `generated` **para el gestor**: una quadlet aparece así, no como
    ///   `enabled` ni como `transient`.
    /// * un **fichero de origen** ([`UnitOrigin::es_fuente_de_quadlet`]): una
    ///   quadlet siempre sale de un `.container`/`.volume`/… Una unidad
    ///   transitoria —un `scope` de sesión, un `dbus-…@0.service`— también sale
    ///   como `generated` pero no tiene fichero, así que no es una quadlet.
    ///
    /// Antes bastaba con que el origen fuera desconocido para dejar pasar la
    /// unidad; aquello enseñaba las transitorias como si fueran contenedores.
    pub fn is_quadlet(&self) -> bool {
        self.is_generated() && self.origin.es_fuente_de_quadlet()
    }

    /// El nombre de fichero de la quadlet, derivado de su procedencia.
    ///
    /// Delega en [`UnitOrigin::file_name`]: el basename del `SourcePath` es la
    /// identidad real de la quadlet (`web.container`), y el dato vive aquí —en el
    /// dominio— para poder probarlo con el doble y no recalcularlo en la capa API.
    /// Devuelve `None` cuando la procedencia es desconocida.
    pub fn file_name(&self) -> Option<&str> {
        self.origin.file_name()
    }
}

/// Exige que una unidad sea una Quadlet reconocida para accionar o leer
/// sus logs.
///
/// Podpot gobierna Quadlets, no todo el gestor de usuario: una unidad que
/// systemd conoce pero que no salió de un fichero Quadlet —de escritorio,
/// transitoria, normal— se contesta como no encontrada, sin pedir la
/// operación al gestor. La regla es la misma del listado
/// ([`UnitStatus::is_quadlet`]) y vive en la capa systemd para que ningún
/// llamador pueda saltársela.
pub fn exigir_quadlet(estado: &UnitStatus) -> Result<(), SystemdError> {
    if estado.is_quadlet() {
        return Ok(());
    }

    Err(SystemdError::UnitNotFound {
        unit: estado.name.as_str().to_owned(),
    })
}

/// Las tres acciones de control que la API expone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitAction {
    /// Arrancar.
    Start,
    /// Parar.
    Stop,
    /// Reiniciar.
    Restart,
}

impl UnitAction {
    /// La acción a partir del segmento de ruta, o `None` si no es ninguna.
    pub fn parse(accion: &str) -> Option<Self> {
        match accion {
            "start" => Some(Self::Start),
            "stop" => Some(Self::Stop),
            "restart" => Some(Self::Restart),
            _ => None,
        }
    }

    /// La acción como texto, que es lo que viaja en la URL y en el registro.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
        }
    }

    /// El nombre del método de D-Bus que le corresponde.
    pub const fn dbus_method(&self) -> &'static str {
        match self {
            Self::Start => "StartUnit",
            Self::Stop => "StopUnit",
            Self::Restart => "RestartUnit",
        }
    }
}

/// Las extensiones de fichero con las que Podman reconoce una quadlet.
///
/// Una quadlet no es un tipo de unidad de systemd: es un fichero de Podman del
/// que el generador **deriva** una unidad. De ahí que el nombre de la unidad no
/// coincida con el del fichero (`.container` da `<stem>.service` y `.volume` da
/// `<stem>-volume.service`) y que la procedencia haya que mirarla en el fichero
/// de origen y no en el nombre.
pub const QUADLET_EXTENSIONS: &[&str] = &[
    ".container",
    ".volume",
    ".network",
    ".pod",
    ".kube",
    ".image",
    ".build",
];

/// Las extensiones de fichero de las que sale una unidad **que no** es quadlet.
///
/// Las unidades de inicio automático de escritorio salen del mismo generador
/// (`UnitFileState=generated`) y **con** fichero —el `.desktop`—, así que ni el
/// estado ni la presencia del fichero las distingue: sólo la extensión. Sin esto,
/// el panel listaría cada programa de escritorio como si fuera un contenedor.
const EXTENSIONES_DE_ESCRITORIO: &[&str] = &[".desktop"];

/// ¿El fichero de origen termina en alguna de estas extensiones?
fn termina_en(origen: &str, extensiones: &[&str]) -> bool {
    extensiones
        .iter()
        .any(|extension| origen.ends_with(extension))
}

/// ¿El fichero de origen de una unidad tiene extensión de quadlet?
///
/// Es la parte de [`UnitOrigin::es_fuente_de_quadlet`] que reconoce una quadlet
/// por su extensión; ver allí el caso de las extensiones desconocidas.
fn es_origen_de_quadlet(origen: &str) -> bool {
    termina_en(origen, QUADLET_EXTENSIONS)
}

/// Una unidad cargada tal como la lee el modelo de tres verdades.
///
/// Envuelve [`UnitStatus`] con el `LoadState` que el listado viejo no
/// necesitaba: para el modelo, una unidad presente en `ListUnits` con
/// carga `loaded` y procedencia que casa con el archivo es la unidad
/// suya; una ausente, o con otra procedencia, es pendiente de
/// daemon-reload. Sin este dato, «no cargada» y «parada» se
/// confundirían.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnidadCargada {
    /// Nombre, estados y procedencia de la unidad.
    pub estado: UnitStatus,
    /// El `LoadState` que informa el gestor (`loaded`, `not-found`, …).
    pub load_state: String,
}

impl UnidadCargada {
    /// ¿El gestor la tiene cargada de verdad?
    pub fn esta_cargada(&self) -> bool {
        self.load_state == "loaded"
    }
}

/// El contrato del cliente de systemd.
///
/// Es un trait y no un tipo concreto porque hay dos formas de hablar con
/// systemd —el bus de usuario de verdad y el doble de desarrollo— y porque las
/// pruebas no pueden depender de que la máquina que compila tenga un systemd de
/// usuario en pie. El estado entra y sale en tipos del dominio
/// ([`UnitStatus`]), nunca en los de `zbus`: así el doble no tiene que fingir un
/// bus y la traducción de errores vive en un solo sitio.
#[async_trait]
pub trait SystemdClient: Send + Sync + fmt::Debug {
    /// Las quadlets del usuario, con su estado.
    ///
    /// Sólo las quadlets: ni las unidades del sistema, ni las de escritorio, ni
    /// las que no genera nadie. Si no hay ninguna, la lista viene vacía y **no**
    /// es un error: un usuario sin quadlets es un usuario con el panel vacío.
    async fn quadlets(&self) -> Result<Vec<UnitStatus>, SystemdError>;

    /// Las unidades cargadas que el modelo necesita contrastar.
    ///
    /// Devuelve las esperadas por los archivos descubiertos —aunque no
    /// sean Quadlets reconocidas, para ver el choque cuando una unidad
    /// ajena lleva el nombre esperado— y las Quadlets generadas —para
    /// ver la unidad vieja cuando un `ServiceName=` cambió sin
    /// daemon-reload—. La implementación por defecto contesta con el
    /// listado de Quadlets dado por cargado; el cliente real y el
    /// doble la afinan con lo que cada uno sabe.
    async fn unidades_para_modelo(
        &self,
        _esperadas: &[UnitName],
    ) -> Result<Vec<UnidadCargada>, SystemdError> {
        Ok(self
            .quadlets()
            .await?
            .into_iter()
            .map(|estado| UnidadCargada {
                estado,
                load_state: "loaded".to_owned(),
            })
            .collect())
    }

    /// El estado de una unidad concreta.
    async fn status(&self, unit: &UnitName) -> Result<UnitStatus, SystemdError>;

    /// Ejecuta la acción sobre la unidad y **espera** su resultado.
    ///
    /// Solo sobre Quadlets reconocidas: una unidad que no lo sea se
    /// contesta como no encontrada sin pedir la operación al gestor.
    ///
    /// Devuelve el estado en el que queda la unidad. Las operaciones de systemd
    /// son asíncronas —devuelven un *job*—, así que volver de aquí significa que
    /// el job terminó, no que se haya pedido.
    async fn action(&self, unit: &UnitName, action: UnitAction)
    -> Result<UnitStatus, SystemdError>;

    /// Pide al gestor una recarga de su configuración (`daemon-reload`).
    ///
    /// Es lo que hace visible una quadlet recién escrita: el generador lee los
    /// ficheros cuando el gestor recarga, y hasta entonces la unidad de esa
    /// quadlet no existe. Se pide por D-Bus y no con `systemctl` por la misma
    /// razón que todo lo demás: el binario no está en la imagen y el estado es
    /// mejor hablarlo que parsearlo.
    ///
    /// Cubre también el ciclo de vida de la configuración del propio gestor
    /// —volver a leer todas las unidades—, no sólo las quadlets.
    async fn reload(&self) -> Result<(), SystemdError>;
}

/// La fase del ciclo de vida de un job de systemd.
///
/// Son dos y sólo dos: el gestor avisa cuando **crea** el job y cuando lo
/// **quita**, y no hay un tercer aviso. Lo que cambia por el camino es el estado
/// de la unidad, que viaja por el canal de unidades
/// ([`UnitStatus::active_state`]): un job que se está ejecutando ya se ve ahí.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaseDeJob {
    /// El job acaba de crearse.
    New,
    /// El job ha terminado.
    Done,
}

impl FaseDeJob {
    /// La fase como texto, que es lo que viaja en el evento.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Done => "done",
        }
    }
}

impl fmt::Display for FaseDeJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for FaseDeJob {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// El resultado con el que terminó un job de systemd.
///
/// Es un enumerado y no un `String` por la misma razón que [`ActiveState`]: el
/// panel decide con él —«¿terminó bien o mal?»— y comparar cadenas libres hace que
/// una errata de systemd se traduzca en un desenlace que nadie mira. La lista es la
/// que documenta systemd (`JobResult`), y lo que no esté en ella **no se pierde**:
/// cae en [`ResultadoDeJob::Unknown`] y se publica tal cual, que es lo honesto —un
/// panel mejor informado de lo que de verdad pasó que inventándose un desenlace—.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoDeJob {
    /// El job terminó como se pidió.
    Done,
    /// El job falló.
    Failed,
    /// Alguien lo canceló.
    Canceled,
    /// No terminó a tiempo.
    Timeout,
    /// No se pudo ejecutar por una dependencia.
    Dependency,
    /// Se saltó: no hacía falta.
    Skipped,
    /// El gestor lo abandonó.
    Abandoned,
    /// Cualquier desenlace que esta versión no conozca, sin perderlo por el camino.
    Unknown(String),
}

impl ResultadoDeJob {
    /// Lee el resultado de un job tal y como lo publica systemd.
    pub fn from_dbus(resultado: &str) -> Self {
        match resultado {
            "done" => Self::Done,
            "failed" => Self::Failed,
            "canceled" => Self::Canceled,
            "timeout" => Self::Timeout,
            "dependency" => Self::Dependency,
            "skipped" => Self::Skipped,
            "abandoned" => Self::Abandoned,
            otro => Self::Unknown(otro.to_owned()),
        }
    }

    /// El resultado tal y como lo publica systemd.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
            Self::Timeout => "timeout",
            Self::Dependency => "dependency",
            Self::Skipped => "skipped",
            Self::Abandoned => "abandoned",
            Self::Unknown(otro) => otro,
        }
    }
}

impl fmt::Display for ResultadoDeJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ResultadoDeJob {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// El progreso de un job de systemd: una transición de su ciclo de vida.
///
/// A diferencia de [`UnitStatus`], que es una **instantánea** idempotente, esto es
/// una **transición**: dice que un job acaba de nacer o de morir. Por eso no lleva
/// el estado de la unidad —eso lo trae el canal de unidades— ni un instante: el
/// único orden que el panel necesita es el que le da el flujo.
///
/// `job` es el identificador del gestor —único mientras el gestor viva—, `unit` la
/// unidad sobre la que actúa, `kind` el tipo de job de systemd (`start`, `stop`,
/// `restart`, …) y `result` el desenlace, presente **sólo** al terminar: un job que
/// acaba de crearse no tiene resultado, y publicar `null` obligaría al panel a
/// distinguir «sin resultado» de «resultado nulo», que no es lo mismo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProgresoDeJob {
    /// El identificador del job en el gestor.
    pub job: u32,
    /// La unidad sobre la que actúa.
    pub unit: UnitName,
    /// El tipo de job de systemd (`start`, `stop`, `restart`, …).
    pub kind: String,
    /// Si el job acaba de crearse o acaba de terminar.
    pub phase: FaseDeJob,
    /// El desenlace, presente sólo en la fase `done`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ResultadoDeJob>,
}

impl ProgresoDeJob {
    /// El progreso de un job que systemd acaba de crear.
    pub fn nuevo(job: u32, unit: UnitName, kind: impl Into<String>) -> Self {
        Self {
            job,
            unit,
            kind: kind.into(),
            phase: FaseDeJob::New,
            result: None,
        }
    }

    /// El progreso de un job que systemd acaba de quitar, con su desenlace.
    pub fn terminado(
        job: u32,
        unit: UnitName,
        kind: impl Into<String>,
        result: ResultadoDeJob,
    ) -> Self {
        Self {
            job,
            unit,
            kind: kind.into(),
            phase: FaseDeJob::Done,
            result: Some(result),
        }
    }
}

/// El contrato del **progreso de los trabajos** de systemd.
///
/// Es un puerto aparte de [`UnitWatcher`] y no un método suyo porque llevan datos
/// distintos: el vigilante avisa de «algo cambió» y quien lo recibe vuelve a
/// preguntar, mientras que aquí el evento **ya es el dato** —qué job, sobre qué
/// unidad, en qué fase y con qué desenlace— y no hay nada que volver a preguntar.
///
/// Cubre **todos** los jobs del gestor, no sólo los que pide el panel: systemd
/// arranca jobs por su cuenta —reinicios automáticos, dependencias, otro
/// cliente—, y ésos también se publican. De ahí que la implementación real se
/// alimente de las señales del gestor y **no** de la ruta de acción: una sola ruta
/// —señal a evento— sirve para todo.
///
/// No es `async` porque suscribirse no habla con nadie: el canal ya existe cuando
/// el cliente se construye.
pub trait ProgresoDeTrabajos: Send + Sync + fmt::Debug {
    /// Se suscribe a los eventos del ciclo de vida de los jobs.
    ///
    /// Cada suscriptor recibe los eventos **a partir de su suscripción**: el canal
    /// no guarda historia, así que no hay instantánea inicial —un job «en curso» es
    /// efímero y el estado que deja lo entrega el canal de unidades—. Si un
    /// suscriptor se queda atrás y el canal se llena, pierde eventos viejos: es el
    /// precio de que un panel lento no frene a los demás.
    fn observar(&self) -> broadcast::Receiver<ProgresoDeJob>;
}

/// El contrato del **vigilante** de cambios de unidades.
///
/// Es un puerto aparte de [`SystemdClient`] y no un método suyo porque son dos
/// cosas distintas: el cliente contesta preguntas —«¿qué quadlets hay y cómo
/// están?»— y el vigilante avisa de cuándo la respuesta habría cambiado. Separarlos
/// deja que el fan-out dependa sólo de «algo cambió», sin saber de D-Bus, y que el
/// doble de pruebas emita avisos sin bus.
///
/// El aviso **no lleva datos** a propósito: lo único que dice es «el conjunto o el
/// estado de las unidades puede haber cambiado». Quien lo recibe vuelve a
/// preguntar ([`SystemdClient::quadlets`]) y así hay una sola forma de construir la
/// instantánea —la que ya está probada—, en vez de dos que puedan divergir.
///
/// No es `async` porque suscribirse no habla con nadie: el canal ya existe cuando
/// el vigilante se construye.
pub trait UnitWatcher: Send + Sync + fmt::Debug {
    /// Se suscribe a los avisos de cambio.
    ///
    /// Cada suscriptor recibe los avisos **a partir de su suscripción**; si se
    /// queda atrás y el canal se llena, pierde avisos —y no importa: el aviso sólo
    /// dispara un recálculo, y el recálculo es siempre de la instantánea entera, no
    /// de la parte que cambió—.
    fn subscribe(&self) -> broadcast::Receiver<()>;
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{
        ActiveState, FaseDeJob, ProgresoDeJob, ProgresoDeTrabajos, ResultadoDeJob, SystemdClient,
        SystemdError, UnitAction, UnitFileState, UnitName, UnitOrigin, UnitStatus, UnitWatcher,
        es_origen_de_quadlet, fake::FakeSystemd,
    };

    /// Escenario «Nombre con caracteres especiales»: `.` y `-` van escapados a la
    /// ruta de D-Bus.
    #[test]
    fn un_nombre_con_punto_y_guion_se_escapa() {
        let unidad = UnitName::parse("centinela-db.service").expect("es un nombre válido");

        assert_eq!(unidad.escaped(), "centinela_2ddb_2eservice");
        assert_eq!(unidad.as_str(), "centinela-db.service");
    }

    /// El escape cubre todo lo que no sea alfanumérico, con los valores medidos
    /// contra el systemd 262 de esta máquina.
    #[test]
    fn el_escape_cubre_todo_lo_que_no_es_alfanumerico() {
        // El `_` se escapa a `_5f`: sin eso, `_2e` sería ambiguo.
        let unidad = UnitName::parse("ata-CT2000_2152E5F69E4D.device").expect("nombre válido");
        assert_eq!(unidad.escaped(), "ata_2dCT2000_5f2152E5F69E4D_2edevice");

        // `@` y `\` también.
        let unidad =
            UnitName::parse("app-ca\\x2dautostart@autostart.service").expect("nombre válido");
        assert_eq!(
            unidad.escaped(),
            "app_2dca_5cx2dautostart_40autostart_2eservice"
        );
    }

    /// Un nombre sin nada que escapar se queda igual.
    #[test]
    fn un_nombre_llano_no_cambia() {
        let unidad = UnitName::parse("centineladb.service").expect("nombre válido");
        assert_eq!(unidad.escaped(), "centineladb_2eservice");
    }

    /// Requisito «Solo la instancia de usuario»: un nombre de unidad no lleva
    /// barras, así que no puede convertirse en una ruta arbitraria.
    #[test]
    fn un_nombre_con_barra_o_sin_sufijo_se_rechaza() {
        for malo in [
            "",
            "   ",
            "foo",
            "foo.container",
            "/etc/systemd/system/foo.service",
            " foo.service",
            "foo.service ",
        ] {
            let error = UnitName::parse(malo).expect_err("no puede colarse como nombre de unidad");

            assert!(
                matches!(error, SystemdError::InvalidUnitName { .. }),
                "se esperaba un nombre inválido para {malo:?}: {error}"
            );
        }
    }

    /// Un nombre con un espacio **interior** o un carácter de control se rechaza:
    /// el sufijo lo delataría como válido, pero el nombre no lo es, y colarlo en
    /// una ruta de D-Bus sería colar basura.
    ///
    /// No es una lista blanca: `\`, `@` y `:` siguen siendo válidos (ver
    /// [`el_escape_cubre_todo_lo_que_no_es_alfanumerico`]).
    #[test]
    fn un_nombre_con_espacio_interior_o_control_se_rechaza() {
        for malo in [
            "foo bar.service",
            "foo\nbar.service",
            "foo\tbar.service",
            "foo\rbar.service",
            "foo\0bar.service",
        ] {
            let error = UnitName::parse(malo).expect_err("no puede colarse como nombre de unidad");

            assert!(
                matches!(error, SystemdError::InvalidUnitName { .. }),
                "se esperaba un nombre inválido para {malo:?}: {error}"
            );
        }
    }

    /// Los caracteres que systemd sí admite —y que una lista blanca habría
    /// tumbado por error— siguen pasando.
    #[test]
    fn los_caracteres_legitimos_siguen_siendo_validos() {
        for bueno in [
            "app-ca\\x2dautostart@autostart.service",
            "dbus-:1.1-org.gnome.Identity@0.service",
        ] {
            UnitName::parse(bueno).expect("es un nombre de unidad válido");
        }
    }

    /// La unidad de una quadlet sale como `generated` y no como `enabled`.
    #[test]
    fn solo_generated_cuenta_como_quadlet() {
        let generada = unidad("centinela-db.service", ActiveState::Active, "running");

        assert!(generada.is_generated());
        assert!(generada.is_quadlet());

        let habilitada = UnitStatus {
            unit_file_state: UnitFileState::from_dbus("enabled"),
            ..generada.clone()
        };

        assert!(!habilitada.is_generated());
        assert!(!habilitada.is_quadlet());
    }

    /// Una unidad **transitoria** no cuenta como generada.
    ///
    /// Antes `transient` se mapeaba a `Generated`, y con la lenidad de la
    /// procedencia desconocida eso dejaba colarse los `scope` de sesión y los
    /// `dbus-…@0.service` en el listado de quadlets.
    #[test]
    fn una_unidad_transitoria_no_cuenta_como_generada() {
        let transitoria = UnitFileState::from_dbus("transient");

        assert_eq!(transitoria, UnitFileState::Transient);
        assert_eq!(transitoria.as_str(), "transient");
        assert!(
            !transitoria.is_generated(),
            "una unidad transitoria no la generó ninguna quadlet"
        );
    }

    /// Regresión: una unidad `generated` **sin** fichero de origen —una
    /// transitoria— no es una quadlet; una con fichero de quadlet, sí.
    ///
    /// Es el falso positivo que el listado real enseñaba
    /// (`app-ghostty-surface-transient-13530.scope`, `<hash>.timer`): tienen
    /// `UnitFileState=transient`/`generated` y `SourcePath` vacío.
    #[test]
    fn una_unidad_generada_sin_fichero_no_es_una_quadlet() {
        let sin_fichero = UnitStatus {
            origin: UnitOrigin::desconocido(),
            ..unidad(
                "app-ghostty-surface-transient-13530.scope",
                ActiveState::Active,
                "running",
            )
        };

        assert!(sin_fichero.is_generated());
        assert!(
            !sin_fichero.is_quadlet(),
            "una unidad sin SourcePath no puede ser una quadlet"
        );

        let contenedor = UnitStatus {
            origin: UnitOrigin::desde("/x/y.container"),
            ..unidad("centinela-db.service", ActiveState::Active, "running")
        };

        assert!(
            contenedor.is_quadlet(),
            "una unidad generada con un fichero de quadlet sí lo es"
        );
    }

    /// Y las extensiones desconocidas **con** fichero no se descartan: pueden ser
    /// un tipo de quadlet que esta versión aún no nombre.
    #[test]
    fn una_extension_desconocida_con_fichero_no_se_descarta() {
        let futura = UnitStatus {
            origin: UnitOrigin::desde("/home/lorenzo/.config/containers/systemd/algo.quadlet"),
            ..unidad("algo.service", ActiveState::Active, "running")
        };

        assert!(
            futura.is_quadlet(),
            "una extensión desconocida con fichero no puede descartarse"
        );
    }

    /// Requisito «Descubrimiento de quadlets»: `generated` es del gestor, pero no
    /// distingue una quadlet de una unidad de escritorio que también es generada.
    #[test]
    fn una_unidad_generada_de_escritorio_no_es_una_quadlet() {
        let escritorio = UnitStatus {
            origin: UnitOrigin::desde("/home/lorenzo/.config/autostart/opendeck.desktop"),
            ..unidad(
                "app-opendeck@autostart.service",
                ActiveState::Inactive,
                "dead",
            )
        };

        assert!(escritorio.is_generated());
        assert!(
            !escritorio.is_quadlet(),
            "una unidad de escritorio no es una quadlet"
        );

        let contenedor = UnitStatus {
            origin: UnitOrigin::desde(
                "/home/lorenzo/.config/containers/systemd/centinela-db.container",
            ),
            ..unidad("centinela-db.service", ActiveState::Active, "running")
        };

        assert!(contenedor.is_quadlet());
    }

    /// Un `ActiveState` desconocido no se pierde: se conserva tal cual.
    #[test]
    fn un_estado_desconocido_no_se_pierde() {
        assert_eq!(ActiveState::from_dbus("active"), ActiveState::Active);
        assert_eq!(
            ActiveState::from_dbus("cocinando"),
            ActiveState::Unknown("cocinando".to_owned())
        );
        assert_eq!(
            ActiveState::Unknown("cocinando".to_owned()).as_str(),
            "cocinando"
        );
    }

    /// Las tres acciones que expone la API se reconocen; ninguna otra.
    #[test]
    fn las_acciones_reconocidas_son_tres() {
        assert_eq!(UnitAction::parse("start"), Some(UnitAction::Start));
        assert_eq!(UnitAction::parse("stop"), Some(UnitAction::Stop));
        assert_eq!(UnitAction::parse("restart"), Some(UnitAction::Restart));
        assert_eq!(UnitAction::parse("saltar"), None);

        assert_eq!(UnitAction::Start.dbus_method(), "StartUnit");
        assert_eq!(UnitAction::Stop.dbus_method(), "StopUnit");
        assert_eq!(UnitAction::Restart.dbus_method(), "RestartUnit");
    }

    /// Escenario «Nombre con caracteres especiales»: la ruta que se pasa a D-Bus
    /// es la escapada, no el nombre crudo.
    #[test]
    fn la_ruta_de_la_unidad_usa_el_nombre_escapado() {
        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");

        assert_eq!(
            unidad.object_path(),
            "/org/freedesktop/systemd1/unit/centinela_2ddb_2eservice"
        );
    }

    /// Y la procedencia se reconoce por la extensión del fichero de origen: una
    /// unidad de escritorio generada (`generated`, como una quadlet) no lo es.
    #[test]
    fn solo_los_origenes_de_quadlet_cuentan() {
        for quadlet in [
            "/home/lorenzo/.config/containers/systemd/centinela-db.container",
            "/home/lorenzo/.config/containers/systemd/atareao-mariadb-data-volume.volume",
            "/home/lorenzo/.config/containers/systemd/atareao-network.network",
            "/home/lorenzo/.config/containers/systemd/stack.pod",
            "/home/lorenzo/.config/containers/systemd/app.kube",
        ] {
            assert!(es_origen_de_quadlet(quadlet), "{quadlet} es una quadlet");
        }

        for otra in [
            "/home/lorenzo/.config/autostart/opendeck.desktop",
            "/etc/xdg/autostart/blueman.desktop",
            "/etc/fstab",
            "",
        ] {
            assert!(!es_origen_de_quadlet(otra), "{otra} no es una quadlet");
        }
    }

    /// Escenarios «Quadlet con fichero» y «Procedencia desconocida»: el nombre de
    /// fichero es el **basename** de la procedencia —no la ruta entera—, y sólo
    /// los bordes de `Path::file_name()` deciden cuándo no hay nombre.
    ///
    /// La tabla fija los bordes de la regla: una ruta normal, una sin separador,
    /// una terminada en `/` —que `Path::file_name()` resuelve al último
    /// componente, no a vacío— y los orígenes que **no** tienen basename: el
    /// vacío (`desconocido()`), la raíz y el directorio padre.
    #[test]
    fn el_nombre_de_fichero_es_el_basename_de_la_procedencia() {
        let casos: [(&str, Option<&str>); 6] = [
            // Escenario «Quadlet con fichero»: ruta normal.
            (
                "/home/lorenzo/.config/containers/systemd/web.container",
                Some("web.container"),
            ),
            // Una procedencia relativa también tiene basename.
            ("web.container", Some("web.container")),
            // El `/` final lo ignora `Path`: el último componente sigue siendo
            // `systemd`. Se documenta tal cual porque systemd siempre informa un
            // fichero, no un directorio.
            ("/home/lorenzo/.config/containers/systemd/", Some("systemd")),
            // Escenario «Procedencia desconocida»: sin fichero no hay nombre.
            ("", None),
            // La raíz y el padre no tienen componente final.
            ("/", None),
            ("..", None),
        ];

        for (origen, esperado) in casos {
            assert_eq!(
                UnitOrigin::desde(origen).file_name(),
                esperado,
                "procedencia {origen:?}"
            );
        }

        // `desconocido()` es el vacío, y no tiene nombre de fichero.
        assert_eq!(UnitOrigin::desconocido().file_name(), None);
    }

    /// Y el estado lo expone delegando en su procedencia.
    #[test]
    fn el_estado_expone_el_nombre_de_fichero_de_su_procedencia() {
        let estado = UnitStatus {
            origin: UnitOrigin::desde(
                "/home/lorenzo/.config/containers/systemd/centinela-db.container",
            ),
            ..unidad("centinela-db.service", ActiveState::Active, "running")
        };

        assert_eq!(estado.file_name(), Some("centinela-db.container"));
    }

    /// La serialización del estado **no** publica la ruta de la que salió la
    /// unidad —la procedencia sigue omitida—, pero el accesor del dominio sí da
    /// su nombre de fichero.
    #[test]
    fn la_serializacion_del_estado_no_publica_la_ruta_pero_el_accesor_da_el_nombre() {
        let estado = unidad("centinela-db.service", ActiveState::Active, "running");

        let json = serde_json::to_value(&estado).expect("el estado se serializa");

        assert!(
            json.get("origin").is_none(),
            "la procedencia no se publica: {json}"
        );
        assert!(
            !json.to_string().contains("/home/lorenzo"),
            "la ruta del sistema de ficheros no puede viajar: {json}"
        );
        assert_eq!(
            estado.file_name(),
            Some("prueba.container"),
            "el accesor sí da el basename, aunque la ruta no se publique"
        );
    }

    /// Una unidad de prueba: una quadlet —generada y con fichero de origen—. Las
    /// pruebas que miran la procedencia la fijan con la sintaxis de actualización
    /// de estructura.
    fn unidad(nombre: &str, active_state: ActiveState, sub_state: &str) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse(nombre).expect("el nombre de prueba tiene que ser válido"),
            active_state,
            sub_state: sub_state.to_owned(),
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde("/home/lorenzo/.config/containers/systemd/prueba.container"),
        }
    }

    /// Escenario «Hay quadlets instaladas»: el listado trae cada quadlet por su
    /// nombre. Lo que no es una quadlet se queda fuera aunque systemd lo llame
    /// `generated` —o aunque sea una unidad transitoria con `SourcePath` vacío—.
    #[tokio::test]
    async fn el_doble_lista_las_quadlets_y_solo_las_quadlets() {
        let cliente = FakeSystemd::con([
            unidad("centinela-db.service", ActiveState::Active, "running"),
            // `generated` también, pero de escritorio: no es una quadlet.
            UnitStatus {
                origin: UnitOrigin::desde("/home/lorenzo/.config/autostart/opendeck.desktop"),
                ..unidad(
                    "app-opendeck@autostart.service",
                    ActiveState::Inactive,
                    "dead",
                )
            },
            // Transitoria de sesión: `SourcePath` vacío, no es una quadlet.
            UnitStatus {
                unit_file_state: UnitFileState::from_dbus("transient"),
                origin: UnitOrigin::desconocido(),
                ..unidad(
                    "app-ghostty-surface-transient-13530.scope",
                    ActiveState::Active,
                    "running",
                )
            },
            // Generada pero sin fichero: tampoco.
            UnitStatus {
                origin: UnitOrigin::desconocido(),
                ..unidad(
                    "14757e563eb9460c713735ab904e0b59f1aac91762104efc23554b7c68ee54da.timer",
                    ActiveState::Active,
                    "running",
                )
            },
            // Una unidad normal: ni siquiera la generó nadie.
            UnitStatus {
                unit_file_state: UnitFileState::Enabled,
                ..unidad("cron.service", ActiveState::Active, "running")
            },
        ]);

        let listado = cliente.quadlets().await.expect("el doble no falla");

        let nombres: Vec<&str> = listado.iter().map(|u| u.name.as_str()).collect();
        assert_eq!(nombres, ["centinela-db.service"]);
    }

    /// Escenario «No hay quadlets»: el listado queda vacío sin error.
    #[tokio::test]
    async fn sin_quadlets_el_listado_queda_vacio_sin_error() {
        let cliente = FakeSystemd::new();

        let listado = cliente
            .quadlets()
            .await
            .expect("un usuario sin quadlets no es un error");

        assert!(
            listado.is_empty(),
            "se esperaba un listado vacío: {listado:?}"
        );
    }

    /// Escenario «Unidad activa»: el estado reportado es activa / en ejecución.
    #[tokio::test]
    async fn una_unidad_activa_se_reporta_activa_y_en_ejecucion() {
        let cliente = FakeSystemd::con([unidad(
            "centinela-db.service",
            ActiveState::Active,
            "running",
        )]);

        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        let estado = cliente.status(&unidad).await.expect("la unidad existe");

        assert_eq!(estado.active_state, ActiveState::Active);
        assert_eq!(estado.sub_state, "running");
        assert!(estado.is_generated());
    }

    /// Escenario «Arrancar una unidad inactiva»: la operación se completa y la
    /// unidad queda activa.
    #[tokio::test]
    async fn arrancar_una_unidad_inactiva_la_deja_activa() {
        let cliente = FakeSystemd::con([unidad(
            "centinela-db.service",
            ActiveState::Inactive,
            "dead",
        )]);

        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        let estado = cliente
            .action(&unidad, UnitAction::Start)
            .await
            .expect("arrancar una unidad que existe no falla");

        assert_eq!(estado.active_state, ActiveState::Active);

        // Y no es sólo lo que devuelve la acción: es lo que queda.
        let despues = cliente.status(&unidad).await.expect("la unidad existe");
        assert_eq!(despues.active_state, ActiveState::Active);
    }

    /// Parar una unidad activa la deja parada.
    #[tokio::test]
    async fn parar_una_unidad_activa_la_deja_inactiva() {
        let cliente = FakeSystemd::con([unidad(
            "centinela-db.service",
            ActiveState::Active,
            "running",
        )]);

        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        let estado = cliente
            .action(&unidad, UnitAction::Stop)
            .await
            .expect("parar una unidad que existe no falla");

        assert_eq!(estado.active_state, ActiveState::Inactive);
    }

    /// Reiniciar una unidad activa la deja activa.
    #[tokio::test]
    async fn reiniciar_una_unidad_activa_la_deja_activa() {
        let cliente = FakeSystemd::con([unidad(
            "centinela-db.service",
            ActiveState::Active,
            "running",
        )]);

        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        let estado = cliente
            .action(&unidad, UnitAction::Restart)
            .await
            .expect("reiniciar una unidad que existe no falla");

        assert_eq!(estado.active_state, ActiveState::Active);
    }

    /// Escenario «Unidad inexistente»: el error es tipado y nombra la unidad.
    #[tokio::test]
    async fn una_accion_sobre_una_unidad_que_no_existe_nombra_la_unidad() {
        let cliente = FakeSystemd::new();

        let fantasma = UnitName::parse("fantasma.service").expect("nombre válido");
        let error = cliente
            .action(&fantasma, UnitAction::Start)
            .await
            .expect_err("no se puede accionar una unidad que no existe");

        assert!(
            matches!(&error, SystemdError::UnitNotFound { unit } if unit == "fantasma.service"),
            "se esperaba «no existe» nombrando la unidad: {error}"
        );
    }

    /// Accionar una unidad que systemd conoce pero que no es Quadlet se
    /// contesta como no encontrada y no se ejecuta: ni el estado cambia ni
    /// el contador de acciones del doble se mueve.
    #[tokio::test]
    async fn accionar_una_unidad_no_quadlet_no_la_ejecuta() {
        let cliente = FakeSystemd::con([UnitStatus {
            unit_file_state: UnitFileState::Enabled,
            ..unidad("cron.service", ActiveState::Active, "running")
        }]);

        let cron = UnitName::parse("cron.service").expect("nombre válido");
        for accion in [UnitAction::Start, UnitAction::Stop, UnitAction::Restart] {
            let error = cliente
                .action(&cron, accion)
                .await
                .expect_err("una unidad no Quadlet no se acciona");
            assert!(
                matches!(&error, SystemdError::UnitNotFound { unit } if unit == "cron.service"),
                "se esperaba «no existe»: {error}"
            );
        }

        assert_eq!(cliente.acciones(), 0, "ninguna acción pudo ejecutarse");
        let estado = cliente.status(&cron).await.expect("la unidad existe");
        assert_eq!(estado.active_state, ActiveState::Active);
    }

    /// Y preguntar por su estado falla igual, no informa de una unidad parada.
    #[tokio::test]
    async fn el_estado_de_una_unidad_que_no_existe_nombra_la_unidad() {
        let cliente = FakeSystemd::new();

        let fantasma = UnitName::parse("fantasma.service").expect("nombre válido");
        let error = cliente
            .status(&fantasma)
            .await
            .expect_err("una unidad que no existe no tiene estado que informar");

        assert!(
            matches!(&error, SystemdError::UnitNotFound { unit } if unit == "fantasma.service"),
            "se esperaba «no existe» nombrando la unidad: {error}"
        );
    }

    /// El trait tiene que valer como objeto: el estado de la aplicación guarda un
    /// `Arc<dyn SystemdClient>`, y el doble se inyecta por ahí.
    #[tokio::test]
    async fn el_cliente_vale_detras_de_un_arco() {
        let cliente: Arc<dyn SystemdClient> = Arc::new(FakeSystemd::new());

        assert!(
            cliente
                .quadlets()
                .await
                .expect("el doble no falla")
                .is_empty()
        );
    }

    /// El progreso de un job recién creado: la fase es `new` y **no** hay
    /// resultado —un job que empieza no ha terminado—.
    #[test]
    fn un_job_recien_creado_es_de_fase_new_y_sin_resultado() {
        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");

        let progreso = ProgresoDeJob::nuevo(7, unidad.clone(), "start");

        assert_eq!(progreso.job, 7);
        assert_eq!(progreso.unit, unidad);
        assert_eq!(progreso.kind, "start");
        assert_eq!(progreso.phase, FaseDeJob::New);
        assert_eq!(progreso.result, None);
    }

    /// Y su serialización es la del evento: `phase` en `new` y **sin** `result`,
    /// para que el panel no tenga que distinguir un resultado ausente de uno nulo.
    #[test]
    fn la_serializacion_de_un_job_creado_lleva_la_fase_y_no_el_resultado() {
        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        let progreso = ProgresoDeJob::nuevo(7, unidad, "start");

        let json = serde_json::to_value(&progreso).expect("el progreso se serializa");

        assert_eq!(
            json,
            serde_json::json!({
                "job": 7,
                "unit": "centinela-db.service",
                "kind": "start",
                "phase": "new",
            }),
            "el evento de un job creado no puede llevar `result`"
        );
    }

    /// El de un job terminado sí lo lleva, y la fase es `done`.
    #[test]
    fn la_serializacion_de_un_job_terminado_lleva_la_fase_y_el_resultado() {
        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        let progreso =
            ProgresoDeJob::terminado(7, unidad, "start", ResultadoDeJob::from_dbus("done"));

        assert_eq!(progreso.phase, FaseDeJob::Done);

        let json = serde_json::to_value(&progreso).expect("el progreso se serializa");

        assert_eq!(
            json,
            serde_json::json!({
                "job": 7,
                "unit": "centinela-db.service",
                "kind": "start",
                "phase": "done",
                "result": "done",
            })
        );
    }

    /// El conjunto acotado de resultados conocidos: cada valor que systemd informa
    /// tiene su variante, y el texto que se publica es el de systemd.
    #[test]
    fn los_resultados_conocidos_de_un_job_se_reconocen() {
        for crudo in [
            "done",
            "failed",
            "canceled",
            "timeout",
            "dependency",
            "skipped",
            "abandoned",
        ] {
            let resultado = ResultadoDeJob::from_dbus(crudo);

            assert!(
                resultado != ResultadoDeJob::Unknown(crudo.to_owned()),
                "`{crudo}` es un resultado conocido y no puede caer en el cajón de sastre"
            );
            assert_eq!(resultado.as_str(), crudo, "el texto no puede cambiar");
        }
    }

    /// Y un resultado que esta versión no conozca **no se pierde**: se conserva
    /// tal cual, que es lo que permite publicar lo que diga systemd sin inventar.
    #[test]
    fn un_resultado_desconocido_no_se_pierde() {
        let raro = ResultadoDeJob::from_dbus("reencarnado");

        assert_eq!(
            raro,
            ResultadoDeJob::Unknown("reencarnado".to_owned()),
            "un resultado desconocido tiene que conservarse"
        );
        assert_eq!(raro.as_str(), "reencarnado");
    }

    /// Escenario «El doble emite eventos sin bus»: el puerto del progreso de
    /// trabajos se ejerce con el doble —sin D-Bus— y el suscriptor lo recibe.
    #[tokio::test]
    async fn el_progreso_de_trabajos_llega_al_suscriptor_sin_bus() {
        let doble = FakeSystemd::new();
        let mut suscriptor = doble.observar();

        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        doble.emitir(ProgresoDeJob::nuevo(7, unidad, "start"));

        let recibido = tokio::time::timeout(std::time::Duration::from_secs(1), suscriptor.recv())
            .await
            .expect("el evento tiene que llegar sin esperar al plazo")
            .expect("el canal sigue vivo mientras el doble exista");

        assert_eq!(recibido.job, 7);
        assert_eq!(recibido.phase, FaseDeJob::New);
        assert_eq!(recibido.kind, "start");
    }

    /// Y el puerto también vale como objeto: el estado guarda un
    /// `Arc<dyn ProgresoDeTrabajos>`, así que la implementación se inyecta por ahí.
    #[tokio::test]
    async fn el_progreso_de_trabajos_vale_detras_de_un_arco() {
        let doble = Arc::new(FakeSystemd::new());
        let trabajos: Arc<dyn ProgresoDeTrabajos> = doble.clone();
        let mut suscriptor = trabajos.observar();

        let unidad = UnitName::parse("centinela-db.service").expect("nombre válido");
        doble.emitir(ProgresoDeJob::terminado(
            9,
            unidad,
            "stop",
            ResultadoDeJob::from_dbus("failed"),
        ));

        let recibido = tokio::time::timeout(std::time::Duration::from_secs(1), suscriptor.recv())
            .await
            .expect("el evento tiene que llegar a través del trazo del puerto")
            .expect("el canal sigue vivo mientras el doble exista");

        assert_eq!(recibido.phase, FaseDeJob::Done);
        assert_eq!(
            recibido.result,
            Some(ResultadoDeJob::from_dbus("failed")),
            "el resultado tiene que llegar entero"
        );
    }

    /// Escenario «El doble emite notificaciones sin bus»: el puerto del vigilante
    /// se ejerce con el doble —sin D-Bus— y el suscriptor recibe el aviso.
    #[tokio::test]
    async fn el_vigilante_avisa_a_sus_suscriptores_sin_bus() {
        let doble = FakeSystemd::new();
        let mut suscriptor = doble.subscribe();

        doble.notificar();

        tokio::time::timeout(std::time::Duration::from_secs(1), suscriptor.recv())
            .await
            .expect("el aviso tiene que llegar sin esperar al plazo")
            .expect("el canal sigue vivo mientras el doble exista");
    }

    /// Y el puerto también vale como objeto: el fan-out guarda un
    /// `Arc<dyn UnitWatcher>`, así que el vigilante se inyecta por ahí.
    #[tokio::test]
    async fn el_vigilante_vale_detras_de_un_arco() {
        let doble = Arc::new(FakeSystemd::new());
        let vigilante: Arc<dyn UnitWatcher> = doble.clone();
        let mut suscriptor = vigilante.subscribe();

        doble.notificar();

        tokio::time::timeout(std::time::Duration::from_secs(1), suscriptor.recv())
            .await
            .expect("el aviso tiene que llegar a través del trazo del puerto")
            .expect("el canal sigue vivo mientras el doble exista");
    }
}

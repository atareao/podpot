//! La configuración de podpot, leída del entorno.
//!
//! Dos variables sin prefijo —[`BIND_ADDRESS_VAR`] y [`RUST_LOG_VAR`]— y el
//! resto con el prefijo [`ENV_PREFIX`]. [`DATABASE_URL_VAR`] ya no es una
//! variable de podpot: si sigue definida, el arranque falla nombrándola. La lectura entra
//! por [`Config::from_source`], no por `std::env` directo, para que las pruebas
//! fijen cada regla sin tocar el entorno del proceso.
//!
//! Aquí vive la **cerradura de exposición**: sin OIDC solo se arranca en
//! loopback, con OIDC se exige lista permitida también en loopback, y fuera
//! de loopback hacen falta además hosts permitidos, redirect HTTPS y los
//! secretos montados como archivos. Si la configuración no es segura no hay
//! [`Config`], y sin `Config` no se abre ningún listener.

use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use thiserror::Error;

use crate::secret::{SecretString, leer_de_archivo};

/// La variable con la dirección de escucha.
pub const BIND_ADDRESS_VAR: &str = "BIND_ADDRESS";

/// La variable de la base de datos retirada. Si sigue definida, no se arranca:
/// ignorarla en silencio dejaría despliegues viejos creyendo que el volumen de
/// estado sigue importando.
pub const DATABASE_URL_VAR: &str = "DATABASE_URL";

/// La variable con el filtro de registro.
pub const RUST_LOG_VAR: &str = "RUST_LOG";

/// El prefijo de las variables propias de podpot.
///
/// Lo de fuera de este prefijo son dos nombres convenidos con el ecosistema
/// (`BIND_ADDRESS`, `RUST_LOG`); todo lo demás que podpot invente
/// va con el prefijo, para no chocar con lo que espere otro programa del mismo
/// contenedor.
pub const ENV_PREFIX: &str = "PODPOT_";

/// El backend de systemd que debe usar el proceso.
pub const SYSTEMD_VAR: &str = "PODPOT_SYSTEMD";

/// El directorio del panel estático que sirve el propio backend.
///
/// La imagen de producción copia el build del panel a `/app/static` y exporta
/// esta variable (ver `Containerfile`); en desarrollo, sin ella, el proceso
/// arranca sólo como API.
pub const STATIC_DIR_VAR: &str = "PODPOT_STATIC_DIR";

/// La raíz de descubrimiento y el directorio canónico de escritura.
///
/// Es el directorio que podpot escanea buscando Quadlets —solo su raíz,
/// sin recursión ni drop-ins— y donde escribe las nuevas, sin factoría
/// de symlinks. Definida expresamente se valida contra el disco al leer
/// la configuración: un valor que no es un directorio impide arrancar,
/// porque quien la puso creía que se iba a usar. Sin definir, la raíz
/// es `$HOME/.config/containers/systemd` y su ausencia no impide
/// arrancar: el descubrimiento será vacío con error visible, porque un
/// usuario sin Quadlets todavía no es un error de despliegue.
pub const QUADLET_DIR_VAR: &str = "PODPOT_QUADLET_DIR";

/// El `$HOME` con el que se compone el directorio de quadlets por defecto.
///
/// **No** es una variable de podpot y por eso no lleva el prefijo: es la del
/// sistema, y sólo se lee para resolver el defecto de [`QUADLET_DIR_VAR`].
pub const HOME_VAR: &str = "HOME";

/// El socket de la API de Podman del usuario, para el inventario y el
/// borrado de objetos. Los logs salen de journald, no de este socket.
pub const PODMAN_SOCKET_VAR: &str = "PODPOT_PODMAN_SOCKET";

/// La ruta absoluta del binario que lee journald.
///
/// Sin declarar se usa el `journalctl` del `PATH`, que en la imagen es
/// el de la distribución base. Declarada vacía o relativa es error de
/// arranque que nombra la variable; que el binario no exista no impide
/// arrancar: los logs nacen degradados y dichos.
pub const JOURNALCTL_VAR: &str = "PODPOT_JOURNALCTL";

/// Los directorios de journal que se leen, absolutos y separados por
/// dos puntos.
///
/// Sin declarar se usan los conocidos `/run/log/journal` y
/// `/var/log/journal` si existen. Declarada vacía, con una entrada
/// vacía o relativa es error de arranque que nombra la variable; que
/// ningún directorio exista no impide arrancar: los logs nacen
/// degradados y dichos con el montaje que falta.
pub const JOURNAL_DIRS_VAR: &str = "PODPOT_JOURNAL_DIRS";

/// Los directorios de journal conocidos sin declarar nada.
pub const JOURNAL_DIRS_POR_DEFECTO: [&str; 2] = ["/run/log/journal", "/var/log/journal"];

/// La semilla heredada de la URL del webhook.
///
/// Ajustes manda: valor o apagado expreso allí tapa esta
/// variable. Mientras Ajustes no diga nada, la variable
/// manda como antes y su origen se enseña heredado.
/// Declarada, tiene que ser una URL http o https con host;
/// vacía o inválida es error de arranque que nombra la
/// variable sin publicar su valor, porque la URL puede
/// llevar credencial en la ruta o la consulta.
pub const WEBHOOK_URL_VAR: &str = "PODPOT_WEBHOOK_URL";

/// El directorio de ejecución del usuario, del que cuelga el socket por defecto.
///
/// **No** es una variable de podpot: es la del sistema (`pam_systemd` la pone en
/// cada sesión), y sólo se lee para resolver el defecto de
/// [`PODMAN_SOCKET_VAR`].
pub const XDG_RUNTIME_DIR_VAR: &str = "XDG_RUNTIME_DIR";

/// La ruta del socket rootless de Podman **dentro** del directorio de ejecución.
///
/// El socket de la API de Podman de un usuario vive siempre aquí: en
/// `/run/user/<uid>/podman/podman.sock`. Se compone con el directorio de
/// ejecución, que es lo único que cambia de una máquina a otra.
const SOCKET_DE_PODMAN_RELATIVO: &str = "podman/podman.sock";

/// La variable con el emisor (`issuer`) del proveedor OIDC.
///
/// Junto a [`OIDC_CLIENT_ID_VAR`] y [`OIDC_CLIENT_SECRET_VAR`] decide el modo de
/// autenticación: las tres juntas lo encienden, ninguna lo deja apagado y una
/// definición parcial no arranca (ver [`AuthMode`]).
pub const OIDC_ISSUER_URL_VAR: &str = "PODPOT_OIDC_ISSUER_URL";

/// La variable con el identificador público del cliente OIDC.
pub const OIDC_CLIENT_ID_VAR: &str = "PODPOT_OIDC_CLIENT_ID";

/// La variable con el secreto del cliente OIDC. Nunca se publica: entra envuelta
/// en un [`SecretString`]. Solo vale en loopback; fuera de loopback el secreto
/// viaja montado como archivo en [`OIDC_CLIENT_SECRET_FILE_VAR`].
pub const OIDC_CLIENT_SECRET_VAR: &str = "PODPOT_OIDC_CLIENT_SECRET";

/// La variable con la ruta del secreto del cliente OIDC montado como archivo,
/// por ejemplo desde un secreto de Podman. Es la única vía fuera de loopback.
pub const OIDC_CLIENT_SECRET_FILE_VAR: &str = "PODPOT_OIDC_CLIENT_SECRET_FILE";

/// La variable con la URL a la que el proveedor devuelve al usuario. Tiene un
/// valor por defecto coherente con el bind local; fuera de loopback es
/// obligatoria y tiene que ser HTTPS con host permitido.
pub const OIDC_REDIRECT_URL_VAR: &str = "PODPOT_OIDC_REDIRECT_URL";

/// La variable con el secreto de firma de la sesión (`HS256`).
///
/// Sólo se exige en modo `Oidc` y solo vale en loopback; fuera de loopback el
/// secreto viaja montado como archivo en [`SECRET_FILE_VAR`]. Definida sin
/// OIDC completo es una cerradura a medias y no arranca.
pub const SECRET_VAR: &str = "PODPOT_SECRET";

/// La variable con la ruta del secreto de firma montado como archivo. Es la
/// única vía fuera de loopback.
pub const SECRET_FILE_VAR: &str = "PODPOT_SECRET_FILE";

/// La variable con los usuarios permitidos, separados por comas.
///
/// Un usuario coincide por `sub` exacto o por email verificado. La lista se
/// exige no vacía —o esta o [`ALLOWED_GROUPS_VAR`]—, se parsea sin comodines
/// ni entradas vacías y se aplica en el callback y en cada petición.
pub const ALLOWED_USERS_VAR: &str = "PODPOT_ALLOWED_USERS";

/// La variable con los grupos permitidos, separados por comas.
pub const ALLOWED_GROUPS_VAR: &str = "PODPOT_ALLOWED_GROUPS";

/// La variable con los hosts públicos permitidos, separados por comas.
///
/// Cada entrada es `host` o `host:puerto`, sin esquema, ruta, credenciales ni
/// comodines. Obligatoria fuera de loopback: el host del redirect tiene que
/// estar en ella.
pub const ALLOWED_HOSTS_VAR: &str = "PODPOT_ALLOWED_HOSTS";

/// La variable con la unidad propia declarada, por ejemplo `podpot.service`.
///
/// Junto a [`SELF_QUADLET_VAR`] declara la identidad propia:
/// parar esa unidad se bloquea y reiniciarla pide reautenticación.
/// Lo declarado manda si está; sin declaración la detección por
/// contenedor propio cubre su ausencia y sin señal no se adivina
/// por nombre.
pub const SELF_UNIT_VAR: &str = "PODPOT_SELF_UNIT";

/// La variable con el fichero Quadlet propio declarado, por ejemplo
/// `podpot.container`. Borrarlo o editarlo desde el panel se bloquea.
pub const SELF_QUADLET_VAR: &str = "PODPOT_SELF_QUADLET";

/// La ruta declarada del binario generador Quadlet que valida al guardar.
///
/// Sin declarar, el generador se busca en las rutas conocidas del
/// sistema visible. Declarada, manda ella: si no existe, el generador
/// se declara no alcanzable y guardar un Quadlet se bloquea con el
/// motivo, sin impedir arrancar ni abrir. Tiene que ser absoluta: una
/// ruta relativa dependería del directorio de trabajo del proceso.
pub const QUADLET_GENERATOR_VAR: &str = "PODPOT_QUADLET_GENERATOR";

/// El directorio de copias previas restaurables del editor.
///
/// Sin declarar cuelga del estado del usuario
/// (`$XDG_STATE_HOME/podpot/backups` o `~/.local/state/podpot/backups`).
/// Declarado tiene que ser absoluto y quedar fuera de la raíz
/// descubierta: una copia dentro se descubriría como archivo suelto.
/// Sin variable, sin `XDG_STATE_HOME` y sin `HOME` queda sin resolver
/// y guardar se bloquea con motivo, sin impedir arrancar.
pub const BACKUP_DIR_VAR: &str = "PODPOT_BACKUP_DIR";

/// El directorio de estado del usuario, del que cuelgan las copias.
///
/// **No** es una variable de podpot: es la del sistema y solo se lee
/// para resolver el defecto de [`BACKUP_DIR_VAR`].
pub const XDG_STATE_HOME_VAR: &str = "XDG_STATE_HOME";

/// El directorio de configuración del usuario, del que
/// cuelgan los Ajustes. **No** es una variable de podpot:
/// es la del sistema y solo se lee para resolver
/// `~/.config/podpot/settings.toml`. Relativa se ignora
/// y se dice, como manda la especificación XDG.
pub const XDG_CONFIG_HOME_VAR: &str = "XDG_CONFIG_HOME";

/// Longitud mínima, en bytes, del secreto de firma de la sesión.
///
/// El secreto es la **única** credencial que sostiene la sesión: quien lo
/// adivine se fabrica un JWT válido y entra sin pasar por el proveedor. Un
/// secreto corto —`cambiame`, el típico de un `compose` de ejemplo— es
/// fuerza-bruta contra `HS256` en minutos, así que se exige al leer la
/// configuración: falla el **arranque**, que es donde el operador lo puede
/// arreglar, y no el primer login, con un `500` que no dice nada.
///
/// 32 bytes es el tamaño del bloque de `SHA-256` —la función que hay dentro de
/// `HS256`— y el mínimo que recomienda el RFC 7518 §3.2 para una clave `HMAC`.
/// Se cuentan **bytes**, no caracteres: la clave es la secuencia de bytes que se
/// pasa a `HMAC`, y un texto de 32 caracteres no-ASCII ocupa más bytes que esos.
pub const MIN_SECRET_LEN: usize = 32;

/// La dirección de escucha por defecto: sólo loopback.
///
/// El defecto es loopback a propósito: podpot controla contenedores del usuario.
/// Sin autenticación, exponerlo sin querer sería regalar el control de los
/// contenedores de la máquina. Con `PODPOT_OIDC_*` + `PODPOT_SECRET` la
/// superficie queda tras el *gate* de sesión, y exponerlo sigue siendo una
/// decisión explícita que se toma escribiendo `BIND_ADDRESS`.
pub const DEFAULT_BIND_ADDRESS: &str = "127.0.0.1:8080";

/// El filtro de registro por defecto.
pub const DEFAULT_LOG_FILTER: &str = "info";

/// La URL de retorno por defecto del flujo OIDC: el callback local.
///
/// Es coherente con [`DEFAULT_BIND_ADDRESS`] —el mismo host y el mismo puerto—,
/// de modo que un despliegue que sólo declare las tres variables del proveedor
/// arranca con un retorno que apunta al propio podpot. El esquema es `http`
/// porque el caso por defecto es el desarrollo en loopback; la cookie `Secure`
/// se decide a partir de este valor (ver `auth::session`).
pub const DEFAULT_OIDC_REDIRECT_URL: &str = "http://127.0.0.1:8080/api/v1/auth/callback";

/// De dónde saca podpot el estado de las unidades.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemdBackend {
    /// D-Bus contra el manager de systemd del usuario. Es el modo de verdad.
    Dbus,
    /// Un doble en memoria: fabrica datos y no habla con systemd.
    ///
    /// Existe para desarrollo y para las pruebas de proceso —arrancar podpot sin
    /// un bus de usuario, por ejemplo en un contenedor que no lo monta—, y **no**
    /// es un modo degradado: sus datos no son el estado real de ninguna unidad.
    /// En release no se puede pedir: la configuración lo rechaza al arrancar.
    Fake,
}

impl SystemdBackend {
    /// Lee el backend del valor de la variable, o `None` si no es ninguno.
    fn parse(valor: &str) -> Option<Self> {
        match valor {
            "dbus" => Some(Self::Dbus),
            "fake" => Some(Self::Fake),
            _ => None,
        }
    }

    /// El nombre del backend, tal y como lo escribe la configuración.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Dbus => "dbus",
            Self::Fake => "fake",
        }
    }
}

impl fmt::Display for SystemdBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Lista permitida: quién puede entrar una vez autenticado.
///
/// Autenticarse no basta. Una identidad entra si su `sub` está en usuarios,
/// si su email **verificado** está en usuarios o si alguno de sus grupos
/// está en grupos. Sin claim `groups` no hay grupo que coincida: la lista
/// vacía de grupos de la identidad no inventa pertenencia.
///
/// `sub` y grupos se comparan exactos, con mayúsculas: son identificadores
/// del proveedor. El email se compara sin distinguir mayúsculas y con
/// espacios recortados, que es como se escribe en la configuración.
#[derive(Clone, Default)]
pub struct Allowlist {
    usuarios: Vec<String>,
    grupos: Vec<String>,
}

impl Allowlist {
    /// Construye la lista desde usuarios y grupos ya parseados.
    pub fn nueva(usuarios: Vec<String>, grupos: Vec<String>) -> Self {
        Self { usuarios, grupos }
    }

    /// ¿Puede entrar esta identidad?
    pub fn permite(
        &self,
        sub: &str,
        email: &str,
        email_verificado: bool,
        grupos: &[String],
    ) -> bool {
        if self.usuarios.iter().any(|usuario| usuario == sub) {
            return true;
        }
        if email_verificado
            && !email.trim().is_empty()
            && self
                .usuarios
                .iter()
                .any(|usuario| usuario.eq_ignore_ascii_case(email.trim()))
        {
            return true;
        }
        grupos
            .iter()
            .any(|grupo| self.grupos.iter().any(|permitido| permitido == grupo))
    }

    /// Cuántos usuarios hay, para conteos sin publicar la lista.
    pub fn usuarios(&self) -> usize {
        self.usuarios.len()
    }

    /// Cuántos grupos hay, para conteos sin publicar la lista.
    pub fn grupos(&self) -> usize {
        self.grupos.len()
    }

    #[cfg(test)]
    fn grupos_lista(&self) -> &[String] {
        &self.grupos
    }
}

/// Configuración del proveedor OIDC, ya validada por la cerradura.
///
/// Existe sólo cuando el modo es [`AuthMode::Oidc`]: es lo que el flujo de
/// entrada necesita para descubrir el proveedor, redirigir al usuario, canjear
/// el código y verificar el ID token, más la lista permitida y los hosts que
/// la cerradura exigió al arrancar.
#[derive(Clone)]
pub struct OidcSettings {
    /// Emisor (`issuer`) del proveedor: la base del descubrimiento y el `iss`
    /// que tiene que declarar el ID token.
    pub issuer: String,
    /// Identificador público del cliente: viaja en la URL de autorización y es la
    /// audiencia (`aud`) que tiene que declarar el ID token.
    pub client_id: String,
    /// Secreto del cliente: nunca se publica —ni en `Debug` ni en el volcado de
    /// arranque—, y viaja en el **cuerpo** del canje, no en la URL.
    pub client_secret: SecretString,
    /// URL a la que el proveedor devuelve al usuario autenticado.
    pub redirect_url: String,
    /// Lista permitida ya parseada: quién puede entrar.
    ///
    /// Nunca se publica entera: el volcado de arranque y el `Debug` solo
    /// cuentan cuántos hay.
    pub allowlist: Allowlist,
    /// Hosts públicos permitidos, normalizados en minúsculas.
    ///
    /// Vacío solo en loopback, donde la variable es opcional; fuera de
    /// loopback la cerradura exige al menos uno y el redirect casa con él.
    pub allowed_hosts: Vec<String>,
}

impl fmt::Debug for OidcSettings {
    /// Ni el secreto ni la lista permitida salen por `Debug`: conteos y hosts.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OidcSettings")
            .field("issuer", &self.issuer)
            .field("client_id", &self.client_id)
            .field("client_secret", &self.client_secret)
            .field("redirect_url", &self.redirect_url)
            .field("allowed_users", &self.allowlist.usuarios())
            .field("allowed_groups", &self.allowlist.grupos())
            .field("allowed_hosts", &self.allowed_hosts)
            .finish()
    }
}

/// Modo de autenticación efectivo.
///
/// Son exactamente dos. [`AuthMode::Disabled`] —sin *gate*, superficie
/// abierta— solo existe en loopback y sin ninguna variable de autenticación:
/// es el modo de desarrollo local. Fuera de loopback el único modo que
/// arranca es [`AuthMode::Oidc`] con la cerradura completa, y una definición
/// parcial o incoherente es un error de arranque.
#[derive(Debug, Clone)]
pub enum AuthMode {
    /// Autenticación OIDC encendida: la superficie de negocio va tras el *gate*.
    Oidc(OidcSettings),
    /// Sin autenticación: es el modo de desarrollo y se anuncia en voz alta.
    Disabled,
}

impl AuthMode {
    /// Identificador del modo tal y como lo publica la API (`/health`).
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Oidc(_) => "oidc",
            Self::Disabled => "disabled",
        }
    }
}

/// Por qué no se puede arrancar con esta configuración.
///
/// Cada mensaje **nombra la variable**, nunca su valor: quien arranca el proceso
/// tiene que poder ir a arreglar el entorno sin que el registro publique lo que
/// llevaba dentro.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    /// La variable es obligatoria y no está.
    #[error("falta la variable de entorno `{var}`")]
    Missing {
        /// La variable que falta.
        var: &'static str,
    },

    /// La variable está definida pero vacía. **No** se cae al valor por defecto.
    ///
    /// Es deliberado y es el caso de un fichero de entorno o un `compose` con la
    /// variable declarada y sin valor: eso es un error de quien despliega, y
    /// resolverlo en silencio con el defecto dejaría el proceso escuchando donde
    /// no se pidió.
    #[error("la variable de entorno `{var}` está definida pero vacía")]
    Empty {
        /// La variable vacía.
        var: &'static str,
    },

    /// La variable ya no existe en podpot y sigue definida en el despliegue.
    ///
    /// Es el caso de `DATABASE_URL` tras retirar SQLite: fallar nombrándola
    /// obliga a retirarla —y el volumen de estado con ella— a conciencia, en
    /// vez de ignorarla y fingir que la base sigue importando. El valor nunca
    /// se publica: puede llevar credenciales de otro motor.
    #[error(
        "la variable de entorno `{var}` ya no se usa: retírala del despliegue \
         (podpot ya no tiene base de datos)"
    )]
    Removed {
        /// La variable retirada que sigue definida.
        var: &'static str,
    },

    /// La variable tiene un valor que no se puede leer.
    #[error("la variable de entorno `{var}` no tiene un valor válido: {causa}")]
    Invalid {
        /// La variable malformada.
        var: &'static str,
        /// El motivo, tal y como lo informó el lector.
        causa: String,
    },

    /// La configuración de OIDC está a medias: unas variables del proveedor sí y
    /// otras no.
    ///
    /// Degradar a `Disabled` dejaría el panel abierto sin que nadie se entere, y
    /// arrancar con medio proveedor sólo serviría para fallar en el primer login;
    /// el mensaje nombra la variable que falta, nunca su valor.
    #[error("la configuración de OIDC está incompleta: falta la variable de entorno `{var}`")]
    IncompleteOidc {
        /// La variable del proveedor que falta.
        var: &'static str,
    },

    /// La configuración expondría el panel sin la cerradura completa.
    ///
    /// Es el fallo de la cerradura de exposición: bind fuera de loopback sin
    /// OIDC, OIDC sin lista permitida, secreto por entorno fuera de loopback,
    /// redirect inseguro o una cerradura a medias. Nombra la variable que hay
    /// que tocar y la acción correctiva; nunca valores ni la lista permitida.
    #[error("configuración insegura en `{var}`: {causa}")]
    Insegura {
        /// La variable que hay que corregir.
        var: &'static str,
        /// Qué falta o qué sobra, sin publicar valores.
        causa: String,
    },

    /// El secreto de firma está definido pero es más corto de lo que aguanta la
    /// firma de la sesión.
    ///
    /// No se publica **cuánto** mide el secreto que hay —su longitud es parte de
    /// lo que un atacante querría saber—: sólo el mínimo que se exige.
    #[error(
        "la variable de entorno `{var}` es demasiado corta para firmar la sesión: \
         hacen falta al menos {minimo} bytes"
    )]
    ShortSecret {
        /// La variable con el secreto corto.
        var: &'static str,
        /// El mínimo exigido, en bytes.
        minimo: usize,
    },
}

/// La identidad propia declarada por el despliegue.
///
/// Es la guarda provisional de la fase 0: el despliegue dice qué unidad y
/// qué fichero son podpot, y el panel no puede pararla ni borrar o editar
/// su Quadlet; reiniciarla pide reautenticación. Sin declaración no hay
/// identidad que proteger y podpot no adivina por nombre —una unidad
/// llamada `podpot.service` sin declarar es una unidad ordinaria—.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentidadPropia {
    /// Nombre de la unidad propia (`podpot.service`).
    pub unit: String,
    /// Nombre de fichero de la Quadlet propia (`podpot.container`).
    pub quadlet: String,
}

impl IdentidadPropia {
    /// ¿Es esta la unidad propia declarada?
    pub fn es_unidad(&self, nombre: &str) -> bool {
        self.unit == nombre
    }

    /// ¿Es este el fichero Quadlet propio declarado?
    pub fn es_quadlet(&self, file_name: &str) -> bool {
        self.quadlet == file_name
    }
}

/// La configuración ya resuelta.
#[derive(Debug, Clone)]
pub struct Config {
    /// La dirección en la que escuchar.
    pub bind_address: SocketAddr,
    /// El filtro de registro.
    pub log_filter: String,
    /// De dónde se lee el estado de las unidades.
    pub systemd_backend: SystemdBackend,
    /// El directorio del panel estático, si el entorno pidió uno.
    ///
    /// Es lo que dijo `PODPOT_STATIC_DIR`, sin tocar el sistema de ficheros:
    /// para saber si hay panel que servir hay que preguntarle al disco, y eso lo
    /// hace [`Config::confirmar_panel`] —con el registro ya levantado—.
    pub static_dir: Option<PathBuf>,
    /// La raíz de descubrimiento y destino de escritura de Quadlets.
    ///
    /// Definida expresamente con [`QUADLET_DIR_VAR`] se valida contra
    /// el disco al leerla; por defecto puede no existir todavía y el
    /// descubrimiento lo enseñará como error visible sin impedir el
    /// arranque.
    pub quadlet_dir: PathBuf,
    /// El socket de la API de Podman del usuario, para inventario y
    /// borrado. **No** se comprueba contra el disco al leerlo: un socket
    /// ausente es un Podman parado, no una configuración imposible, y la
    /// capa se degrada dicha en el modelo en vez de impedir el arranque.
    pub podman_socket: PathBuf,
    /// El binario que lee journald: el declarado o `journalctl` del
    /// `PATH`. Que no exista no impide arrancar; los logs nacen
    /// degradados y dichos.
    pub journalctl: PathBuf,
    /// Los directorios de journal que se leen: los declarados o los
    /// conocidos. Que ninguno exista no impide arrancar; los logs
    /// nacen degradados y dichos con el montaje que falta.
    pub journal_dirs: Vec<PathBuf>,
    /// La semilla heredada del webhook, si se declaró.
    /// Ajustes manda sobre ella. Nunca se publica en el
    /// volcado de arranque: puede llevar credencial.
    pub webhook_url: Option<String>,
    /// Ruta de Ajustes resuelta, si se pudo.
    pub settings_path: Option<PathBuf>,
    /// Ruta del estado de actualizaciones, si se pudo.
    pub update_state_path: Option<PathBuf>,
    /// Avisos al resolver rutas de ajustes y estado.
    pub settings_path_warnings: Vec<String>,
    /// Directorio de drop-ins del temporizador nativo,
    /// si se pudo resolver: sin él la hora se enseña en
    /// solo lectura con el montaje exacto.
    pub timer_drop_in_dir: Option<PathBuf>,
    /// El modo de autenticación efectivo.
    ///
    /// Es `Disabled` salvo que estén las tres variables del proveedor: es lo que
    /// hace que la entrega sea retrocompatible y que el modo se lea en el tipo.
    pub auth: AuthMode,
    /// El secreto de firma de la sesión, ya resuelto de entorno o de archivo.
    ///
    /// Es `Some` **sólo** en modo `Oidc`, donde es obligatorio. Va envuelto en
    /// un [`SecretString`] para que no pueda salir por `Debug` ni por el
    /// volcado de arranque.
    pub secret: Option<SecretString>,
    /// La identidad propia declarada, si el despliegue la declara.
    ///
    /// `None` sin `PODPOT_SELF_UNIT`/`PODPOT_SELF_QUADLET`: la
    /// detección por contenedor propio cubre su ausencia y sin
    /// señal no se adivina ninguna por nombre.
    pub identidad_propia: Option<IdentidadPropia>,
    /// El identificador del contenedor propio, si el despliegue
    /// lo deja ver. No sale del entorno: lo resuelve el arranque
    /// desde `/run/.containerenv` o el cgroup del proceso y lo
    /// deja aquí para que cada foto resuelva la identidad
    /// contra su inventario. `None` fuera de un contenedor.
    pub contenedor_propio_id: Option<String>,
    /// La ruta declarada del generador Quadlet, si se declaró.
    ///
    /// `None` sin [`QUADLET_GENERATOR_VAR`]: la implementación real
    /// busca entonces las rutas conocidas y declara el generador no
    /// alcanzable si ninguna existe. La búsqueda no vive aquí: leer la
    /// configuración solo lee el entorno y no debe depender del disco
    /// de la máquina que compila.
    pub quadlet_generator: Option<PathBuf>,
    /// El directorio de copias previas, si se pudo resolver.
    ///
    /// `None` sin [`BACKUP_DIR_VAR`], sin `XDG_STATE_HOME` y sin
    /// `HOME`: guardar se bloquea con motivo y el proceso arranca
    /// igual, porque un despliegue que hoy arranca sin `HOME` no puede
    /// dejar de arrancar por el editor.
    pub backup_dir: Option<PathBuf>,
    /// El `$HOME` del despliegue, si el entorno lo da.
    ///
    /// Viaja al entorno del generador al validar: el generador
    /// resuelve rutas del usuario contra él.
    pub home_dir: Option<PathBuf>,
    /// El directorio de ejecución del despliegue, si se conoce.
    ///
    /// El de `XDG_RUNTIME_DIR` o el derivado del socket de Podman
    /// cuando este cuelga de `/run/user/<uid>`. Viaja al entorno del
    /// generador al validar.
    pub runtime_dir: Option<PathBuf>,
}

impl Config {
    /// Lee la configuración del entorno del proceso.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_source(|clave| std::env::var(clave).ok())
    }

    /// Lee la configuración de la fuente que se le dé.
    ///
    /// Es la puerta de las pruebas: `std::env::set_var` no es seguro con hilos
    /// —y en `edition = "2024"` ni siquiera es seguro llamarlo—, así que las
    /// variables entran por parámetro y el entorno del proceso no se toca.
    pub fn from_source(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        // La variable retirada se caza antes que nada: un despliegue viejo que
        // la conserve no arranca hasta retirarla, y el error la nombra sin
        // publicar su valor.
        if leer(DATABASE_URL_VAR).is_some() {
            return Err(ConfigError::Removed {
                var: DATABASE_URL_VAR,
            });
        }

        // El bind se lee antes que la autenticación porque la cerradura se
        // juzga contra él: lo que en loopback es desarrollo, fuera es
        // exposición.
        let bind_address = bind_address(&leer)?;
        let (auth, secret) = autenticacion(&leer, bind_address.ip().is_loopback())?;
        let quadlet_dir = quadlet_dir(&leer)?;
        let podman_socket = podman_socket(&leer)?;
        let backup_dir = backup_dir(&leer, &quadlet_dir)?;
        let home_dir = opcional(&leer, HOME_VAR).map(PathBuf::from);
        let mut settings_path_warnings = Vec::new();
        let settings_path = ruta_en_casa(
            &leer,
            XDG_CONFIG_HOME_VAR,
            home_dir.as_deref(),
            &[".config"],
            "settings.toml",
            &mut settings_path_warnings,
        );
        let timer_drop_in_dir =
            directorio_drop_ins(&leer, home_dir.as_deref(), &mut settings_path_warnings);
        let update_state_path = ruta_en_casa(
            &leer,
            XDG_STATE_HOME_VAR,
            home_dir.as_deref(),
            &[".local", "state"],
            "update-state.toml",
            &mut settings_path_warnings,
        );

        Ok(Self {
            bind_address,
            log_filter: opcional(&leer, RUST_LOG_VAR)
                .unwrap_or_else(|| DEFAULT_LOG_FILTER.to_owned()),
            systemd_backend: backend(&leer)?,
            static_dir: static_dir(&leer),
            quadlet_dir,
            runtime_dir: runtime_dir(&leer, &podman_socket),
            podman_socket,
            auth,
            secret,
            identidad_propia: identidad_propia(&leer)?,
            contenedor_propio_id: None,
            quadlet_generator: quadlet_generator(&leer)?,
            journalctl: journalctl(&leer)?,
            journal_dirs: journal_dirs(&leer)?,
            webhook_url: webhook_url(&leer)?,
            backup_dir,
            home_dir,
            settings_path,
            update_state_path,
            settings_path_warnings,
            timer_drop_in_dir,
        })
    }

    /// Confirma el panel estático: definido **y** existente, o nada.
    ///
    /// El chequeo contra el disco va aquí —y no al leer el entorno— porque el
    /// registro todavía no está en pie cuando la configuración se lee, y el aviso
    /// de un directorio que no existe se daría en el vacío. Se llama una vez, al
    /// arrancar, con el registro ya levantado: un `PODPOT_STATIC_DIR` que apunta a
    /// un directorio que no existe se descarta con un aviso —es un error de
    /// despliegue, y callarlo dejaría un panel en blanco sin explicación— y el
    /// proceso sigue en pie, sólo como API.
    pub fn confirmar_panel(&mut self) {
        let Some(dir) = self.static_dir.as_ref() else {
            return;
        };

        if dir.is_dir() {
            return;
        }

        tracing::warn!(
            directorio = %dir.display(),
            "`{STATIC_DIR_VAR}` apunta a un directorio que no existe: se arranca sólo como API"
        );
        self.static_dir = None;
    }

    /// Los hosts públicos permitidos que gobiernan la capa HTTP.
    ///
    /// Vacío en modo `disabled` —sin OIDC no hay hosts que declarar— y en
    /// OIDC loopback sin [`ALLOWED_HOSTS_VAR`]: en los dos casos la capa
    /// HTTP acepta solo loopback.
    pub fn allowed_hosts(&self) -> &[String] {
        match &self.auth {
            AuthMode::Oidc(settings) => &settings.allowed_hosts,
            AuthMode::Disabled => &[],
        }
    }

    /// Si el redirect OIDC configurado es HTTPS.
    ///
    /// Es la señal de que el panel se sirve por HTTPS —tras el proxy— y
    /// lo que decide HSTS en la capa HTTP: en loopback HTTP no se fija
    /// HTTPS donde no lo hay.
    pub fn redirect_es_https(&self) -> bool {
        match &self.auth {
            AuthMode::Oidc(settings) => settings
                .redirect_url
                .get(..8)
                .is_some_and(|esquema| esquema.eq_ignore_ascii_case("https://")),
            AuthMode::Disabled => false,
        }
    }

    /// ¿Es esta la unidad propia declarada?
    pub fn es_unidad_propia(&self, nombre: &str) -> bool {
        self.identidad_propia
            .as_ref()
            .is_some_and(|propia| propia.es_unidad(nombre))
    }

    /// ¿Es este el fichero Quadlet propio declarado?
    pub fn es_quadlet_propia(&self, file_name: &str) -> bool {
        self.identidad_propia
            .as_ref()
            .is_some_and(|propia| propia.es_quadlet(file_name))
    }

    /// Un volcado de la configuración para el registro de arranque.
    ///
    /// No lleva ningún secreto —ni el de firma ni el `client_secret` del
    /// proveedor— ni la lista permitida: de la cerradura se publican el modo,
    /// los hosts y los conteos de usuarios y grupos, que es lo que el operador
    /// necesita para ver que la configuración efectiva es la que escribió.
    pub fn describe(&self) -> String {
        let cerradura = match &self.auth {
            AuthMode::Oidc(settings) => format!(
                " usuarios_permitidos={} grupos_permitidos={} hosts_permitidos={}",
                settings.allowlist.usuarios(),
                settings.allowlist.grupos(),
                if settings.allowed_hosts.is_empty() {
                    "ninguno".to_owned()
                } else {
                    settings.allowed_hosts.join(",")
                }
            ),
            AuthMode::Disabled => String::new(),
        };

        let propia = match &self.identidad_propia {
            Some(propia) => format!(
                " unidad_propia={} quadlet_propia={} identidad=declarada",
                propia.unit, propia.quadlet
            ),
            None => " identidad=sin-declarar".to_owned(),
        };
        let propia = format!(
            "{propia} contenedor_propio={}",
            if self.contenedor_propio_id.is_some() {
                "detectado"
            } else {
                "sin-detectar"
            }
        );

        format!(
            "bind_address={} systemd={} log_filter={} panel={} quadlets={} podman_socket={} \
             generador={} copias={} journalctl={} journal_dirs={} ajustes={} estado={} drop_ins_temporizador={} webhook_semilla={} auth_mode={}{cerradura}{propia}",
            self.bind_address,
            self.systemd_backend,
            self.log_filter,
            match &self.static_dir {
                Some(dir) => dir.display().to_string(),
                None => "ausente".to_owned(),
            },
            self.quadlet_dir.display(),
            self.podman_socket.display(),
            match &self.quadlet_generator {
                Some(ruta) => ruta.display().to_string(),
                None => "busqueda-en-rutas-conocidas".to_owned(),
            },
            match &self.backup_dir {
                Some(dir) => dir.display().to_string(),
                None => "sin-resolver".to_owned(),
            },
            self.journalctl.display(),
            self.journal_dirs
                .iter()
                .map(|dir| dir.display().to_string())
                .collect::<Vec<_>>()
                .join(":"),
            match &self.settings_path {
                Some(ruta) => ruta.display().to_string(),
                None => "sin-resolver".to_owned(),
            },
            match &self.update_state_path {
                Some(ruta) => ruta.display().to_string(),
                None => "sin-resolver".to_owned(),
            },
            match &self.timer_drop_in_dir {
                Some(ruta) => ruta.display().to_string(),
                None => "sin-resolver".to_owned(),
            },
            // Solo si hay semilla: la URL puede llevar
            // credencial y no sale en el volcado. El
            // efectivo lo dice Ajustes al cargar.
            if self.webhook_url.is_some() {
                "presente"
            } else {
                "ausente"
            },
            self.auth.as_str()
        )
    }
}

/// Cómo está definida una variable: ausente, vacía o con valor.
enum Presencia {
    Ausente,
    Vacia,
    Valor(String),
}

/// Lee una variable distinguiendo los tres casos que la configuración trata distinto.
fn presencia(leer: &impl Fn(&str) -> Option<String>, var: &'static str) -> Presencia {
    match leer(var) {
        None => Presencia::Ausente,
        Some(valor) if valor.trim().is_empty() => Presencia::Vacia,
        Some(valor) => Presencia::Valor(valor.trim().to_owned()),
    }
}

/// Una variable obligatoria: ausente y vacía son errores distintos.
fn obligatoria(
    leer: &impl Fn(&str) -> Option<String>,
    var: &'static str,
) -> Result<String, ConfigError> {
    match presencia(leer, var) {
        Presencia::Ausente => Err(ConfigError::Missing { var }),
        Presencia::Vacia => Err(ConfigError::Empty { var }),
        Presencia::Valor(valor) => Ok(valor),
    }
}

/// Una variable opcional: sin valor, `None`; vacía también es `None`.
fn opcional(leer: &impl Fn(&str) -> Option<String>, var: &'static str) -> Option<String> {
    match presencia(leer, var) {
        Presencia::Valor(valor) => Some(valor),
        Presencia::Ausente | Presencia::Vacia => None,
    }
}

/// La cerradura de exposición: modo de autenticación y secreto de firma,
/// juzgados contra el bind.
///
/// Los desenlaces son exactamente dos modos y un error. Sin ninguna variable
/// de autenticación y con bind loopback, [`AuthMode::Disabled`]: desarrollo
/// local. Con el proveedor completo, lista permitida no vacía y —fuera de
/// loopback— hosts, redirect HTTPS y secretos por archivo,
/// [`AuthMode::Oidc`]. Todo lo demás no arranca: bind fuera de loopback sin
/// OIDC, OIDC parcial o sin lista, secreto por entorno fuera de loopback, o
/// una cerradura a medias —lista, hosts, redirect o secreto de sesión sin
/// OIDC completo— que daría falsa sensación de protección si se ignorara.
fn autenticacion(
    leer: &impl Fn(&str) -> Option<String>,
    loopback: bool,
) -> Result<(AuthMode, Option<SecretString>), ConfigError> {
    let issuer = opcional(leer, OIDC_ISSUER_URL_VAR);
    let client_id = opcional(leer, OIDC_CLIENT_ID_VAR);
    let secreto_cliente_entorno = presencia(leer, OIDC_CLIENT_SECRET_VAR);
    let secreto_cliente_archivo = presencia(leer, OIDC_CLIENT_SECRET_FILE_VAR);

    let proveedor_definido = issuer.is_some()
        || client_id.is_some()
        || matches!(secreto_cliente_entorno, Presencia::Valor(_))
        || matches!(secreto_cliente_archivo, Presencia::Valor(_));

    if !proveedor_definido {
        // Definida pero vacía tampoco se ignora: es un error de quien
        // despliega, como el bind vacío.
        for var in [
            OIDC_ISSUER_URL_VAR,
            OIDC_CLIENT_ID_VAR,
            OIDC_CLIENT_SECRET_VAR,
            OIDC_CLIENT_SECRET_FILE_VAR,
            OIDC_REDIRECT_URL_VAR,
            ALLOWED_USERS_VAR,
            ALLOWED_GROUPS_VAR,
            ALLOWED_HOSTS_VAR,
            SECRET_VAR,
            SECRET_FILE_VAR,
        ] {
            if matches!(presencia(leer, var), Presencia::Vacia) {
                return Err(ConfigError::Empty { var });
            }
        }

        // Una cerradura a medias no se ignora: quien escribió una lista, unos
        // hosts o un secreto creía estar protegido.
        for var in [
            OIDC_REDIRECT_URL_VAR,
            ALLOWED_USERS_VAR,
            ALLOWED_GROUPS_VAR,
            ALLOWED_HOSTS_VAR,
            SECRET_VAR,
            SECRET_FILE_VAR,
        ] {
            if !matches!(presencia(leer, var), Presencia::Ausente) {
                return Err(ConfigError::Insegura {
                    var,
                    causa: "está definida sin OIDC completo: completa el proveedor o retira \
                            la variable"
                        .to_owned(),
                });
            }
        }

        if !loopback {
            return Err(ConfigError::Insegura {
                var: BIND_ADDRESS_VAR,
                causa: format!(
                    "escucha fuera de loopback sin autenticación: define {OIDC_ISSUER_URL_VAR}, \
                     {OIDC_CLIENT_ID_VAR}, {OIDC_CLIENT_SECRET_FILE_VAR}, una lista permitida \
                     ({ALLOWED_USERS_VAR} o {ALLOWED_GROUPS_VAR}), {ALLOWED_HOSTS_VAR}, \
                     {OIDC_REDIRECT_URL_VAR} HTTPS y {SECRET_FILE_VAR}, o escucha solo en \
                     loopback"
                ),
            });
        }

        return Ok((AuthMode::Disabled, None));
    }

    // Proveedor a medias: el mensaje nombra la variable que falta, nunca su
    // valor. El secreto ausente nombra la variante que vale en este bind.
    let Some(issuer) = issuer else {
        return Err(ConfigError::IncompleteOidc {
            var: OIDC_ISSUER_URL_VAR,
        });
    };
    let Some(client_id) = client_id else {
        return Err(ConfigError::IncompleteOidc {
            var: OIDC_CLIENT_ID_VAR,
        });
    };

    let client_secret = secreto(
        secreto_cliente_entorno,
        secreto_cliente_archivo,
        OIDC_CLIENT_SECRET_VAR,
        OIDC_CLIENT_SECRET_FILE_VAR,
        loopback,
    )?
    .ok_or(ConfigError::IncompleteOidc {
        var: if loopback {
            OIDC_CLIENT_SECRET_VAR
        } else {
            OIDC_CLIENT_SECRET_FILE_VAR
        },
    })?;

    let secret = secreto(
        presencia(leer, SECRET_VAR),
        presencia(leer, SECRET_FILE_VAR),
        SECRET_VAR,
        SECRET_FILE_VAR,
        loopback,
    )?
    .ok_or(ConfigError::Missing {
        var: if loopback {
            SECRET_VAR
        } else {
            SECRET_FILE_VAR
        },
    })?;

    // La longitud se cuenta sobre el valor ya resuelto —recortado por
    // `presencia` o por la lectura del archivo—, que es el que acaba siendo
    // la clave.
    if secret.expose().len() < MIN_SECRET_LEN {
        return Err(ConfigError::ShortSecret {
            var: if matches!(presencia(leer, SECRET_FILE_VAR), Presencia::Valor(_)) {
                SECRET_FILE_VAR
            } else {
                SECRET_VAR
            },
            minimo: MIN_SECRET_LEN,
        });
    }

    let allowed_users = lista_permitida(leer, ALLOWED_USERS_VAR)?;
    let allowed_groups = lista_permitida(leer, ALLOWED_GROUPS_VAR)?;

    if allowed_users.is_empty() && allowed_groups.is_empty() {
        return Err(ConfigError::Insegura {
            var: ALLOWED_USERS_VAR,
            causa: format!(
                "OIDC exige una lista permitida no vacía: define {ALLOWED_USERS_VAR} o \
                 {ALLOWED_GROUPS_VAR} con los usuarios o grupos que pueden entrar"
            ),
        });
    }

    let allowed_hosts = hosts_permitidos(leer)?;

    if !loopback && allowed_hosts.is_empty() {
        return Err(ConfigError::Insegura {
            var: ALLOWED_HOSTS_VAR,
            causa: "es obligatoria fuera de loopback: declara los hosts públicos del panel"
                .to_owned(),
        });
    }

    validar_issuer(&issuer)?;

    let redirect_url = match presencia(leer, OIDC_REDIRECT_URL_VAR) {
        Presencia::Valor(valor) => valor,
        Presencia::Vacia => {
            return Err(ConfigError::Empty {
                var: OIDC_REDIRECT_URL_VAR,
            });
        }
        Presencia::Ausente if loopback => DEFAULT_OIDC_REDIRECT_URL.to_owned(),
        Presencia::Ausente => {
            return Err(ConfigError::Missing {
                var: OIDC_REDIRECT_URL_VAR,
            });
        }
    };
    validar_redirect(&redirect_url, loopback, &allowed_hosts)?;

    Ok((
        AuthMode::Oidc(OidcSettings {
            issuer,
            client_id,
            client_secret,
            redirect_url,
            allowlist: Allowlist::nueva(allowed_users, allowed_groups),
            allowed_hosts,
        }),
        Some(secret),
    ))
}

/// Resuelve un secreto de su variable de entorno o de su archivo.
///
/// `None` solo si ninguna de las dos está definida: quien llama decide qué
/// variable nombrar como ausente. Definidas a la vez —aunque una
/// esté vacía— es conflicto, y por entorno fuera de loopback es exposición:
/// el entorno de un contenedor se lee en `podman inspect`, el archivo montado
/// no.
fn secreto(
    entorno: Presencia,
    archivo: Presencia,
    var_entorno: &'static str,
    var_archivo: &'static str,
    loopback: bool,
) -> Result<Option<SecretString>, ConfigError> {
    match (entorno, archivo) {
        (Presencia::Ausente, Presencia::Ausente) => Ok(None),
        (Presencia::Ausente, Presencia::Vacia) => Err(ConfigError::Empty { var: var_archivo }),
        (Presencia::Vacia, Presencia::Ausente) => Err(ConfigError::Empty { var: var_entorno }),
        (Presencia::Valor(_), Presencia::Valor(_))
        | (Presencia::Valor(_), Presencia::Vacia)
        | (Presencia::Vacia, Presencia::Valor(_))
        | (Presencia::Vacia, Presencia::Vacia) => Err(ConfigError::Insegura {
            var: var_archivo,
            causa: format!("está definida a la vez que {var_entorno}: deja solo una de las dos"),
        }),
        (Presencia::Valor(valor), Presencia::Ausente) => {
            if loopback {
                Ok(Some(SecretString::new(valor)))
            } else {
                Err(ConfigError::Insegura {
                    var: var_entorno,
                    causa: format!(
                        "un secreto por entorno no vale fuera de loopback: móntalo como \
                         archivo y declara {var_archivo}"
                    ),
                })
            }
        }
        (Presencia::Ausente, Presencia::Valor(ruta)) => leer_de_archivo(Path::new(&ruta))
            .map(Some)
            .map_err(|error| ConfigError::Invalid {
                var: var_archivo,
                causa: error.to_string(),
            }),
    }
}

/// Una lista permitida: separada por comas, sin vacíos ni comodín, deduplicada.
///
/// El error nombra la variable y nunca el contenido: la lista dice quién
/// puede entrar, y eso no va al registro.
fn lista_permitida(
    leer: &impl Fn(&str) -> Option<String>,
    var: &'static str,
) -> Result<Vec<String>, ConfigError> {
    let valor = match presencia(leer, var) {
        Presencia::Ausente => return Ok(Vec::new()),
        Presencia::Vacia => return Err(ConfigError::Empty { var }),
        Presencia::Valor(valor) => valor,
    };

    let mut lista: Vec<String> = Vec::new();

    for entrada in valor.split(',') {
        let entrada = entrada.trim();

        if entrada.is_empty() {
            return Err(ConfigError::Invalid {
                var,
                causa: "contiene una entrada vacía".to_owned(),
            });
        }

        if entrada == "*" {
            return Err(ConfigError::Invalid {
                var,
                causa: "el comodín `*` permitiría entrar a todo el mundo".to_owned(),
            });
        }

        if !lista.iter().any(|previa| previa == entrada) {
            lista.push(entrada.to_owned());
        }
    }

    Ok(lista)
}

/// Los hosts permitidos: `host` o `host:puerto`, normalizados y deduplicados.
fn hosts_permitidos(leer: &impl Fn(&str) -> Option<String>) -> Result<Vec<String>, ConfigError> {
    let valor = match presencia(leer, ALLOWED_HOSTS_VAR) {
        Presencia::Ausente => return Ok(Vec::new()),
        Presencia::Vacia => {
            return Err(ConfigError::Empty {
                var: ALLOWED_HOSTS_VAR,
            });
        }
        Presencia::Valor(valor) => valor,
    };

    let mut hosts: Vec<String> = Vec::new();

    for entrada in valor.split(',') {
        let entrada = entrada.trim();

        if entrada.is_empty() {
            return Err(ConfigError::Invalid {
                var: ALLOWED_HOSTS_VAR,
                causa: "contiene una entrada vacía".to_owned(),
            });
        }

        let Some(normalizado) = normalizar_host(entrada) else {
            return Err(ConfigError::Invalid {
                var: ALLOWED_HOSTS_VAR,
                causa: "cada entrada tiene que ser `host` o `host:puerto`, sin esquema, \
                        ruta, credenciales ni comodines"
                    .to_owned(),
            });
        };

        if !hosts.contains(&normalizado) {
            hosts.push(normalizado);
        }
    }

    Ok(hosts)
}

/// Normaliza un `host` o `host:puerto` a minúsculas, o `None` si no lo es.
///
/// IPv6 va entre corchetes —`[::1]`, `[::1]:8080`— y se canoniza; un nombre
/// con punto final se queda sin él. El puerto, si viene, es 1–65535.
fn normalizar_host(entrada: &str) -> Option<String> {
    let (host, puerto) = partir_host_puerto(entrada)?;
    let puerto = match puerto {
        Some(puerto) => format!(":{puerto}"),
        None => String::new(),
    };

    Some(format!("{host}{puerto}"))
}

/// Parte un `host` o `host:puerto` ya validado en host normalizado y puerto.
///
/// El host IPv6 vuelve entre corchetes, como se escribe en una URL y en una
/// cabecera `Host`; el nombre vuelve en minúsculas y sin punto final.
pub(crate) fn partir_host_puerto(entrada: &str) -> Option<(String, Option<u16>)> {
    if entrada.is_empty()
        || entrada.contains(['/', '@', '*', '%', ' ', '\t'])
        || entrada.contains("://")
    {
        return None;
    }

    if let Some(resto) = entrada.strip_prefix('[') {
        let (ip, resto) = resto.split_once(']')?;
        let ip: std::net::Ipv6Addr = ip.parse().ok()?;
        let puerto = match resto {
            "" => None,
            _ => Some(puerto_valido(resto.strip_prefix(':')?)?),
        };

        return Some((format!("[{ip}]"), puerto));
    }

    let (host, puerto) = match entrada.rsplit_once(':') {
        Some((host, puerto)) if !host.contains(':') => (host, Some(puerto_valido(puerto)?)),
        Some(_) => return None,
        None => (entrada, None),
    };

    let host = host.strip_suffix('.').unwrap_or(host).to_lowercase();

    if host.is_empty()
        || host.starts_with(['.', '-'])
        || host.ends_with(['.', '-'])
        || host.contains("..")
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'))
    {
        return None;
    }

    // Lo que parece una IPv4 tiene que serlo: `999.1.1.1` no es un nombre.
    if host.chars().all(|c| c.is_ascii_digit() || c == '.')
        && host.parse::<std::net::Ipv4Addr>().is_err()
    {
        return None;
    }

    Some((host, puerto))
}

/// Un puerto escrito a mano: dígitos y dentro de 1–65535.
fn puerto_valido(texto: &str) -> Option<u16> {
    if texto.is_empty() || !texto.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    texto.parse::<u16>().ok().filter(|puerto| *puerto != 0)
}

/// Las partes de una URL que la cerradura juzga.
struct UrlValidada {
    /// `http` o `https`, en minúsculas.
    esquema: String,
    /// Host normalizado como en [`partir_host_puerto`]: IPv6 entre corchetes.
    host: String,
    /// Puerto explícito, si la URL lo trae.
    puerto: Option<u16>,
    /// Si la URL lleva query (`?`): el issuer no puede, el redirect sí.
    con_query: bool,
}

impl UrlValidada {
    /// El puerto efectivo: el explícito o el por defecto del esquema.
    fn puerto_efectivo(&self) -> u16 {
        self.puerto
            .unwrap_or(if self.esquema == "https" { 443 } else { 80 })
    }

    /// Si el host es loopback: IP loopback o `localhost`.
    ///
    /// `localhost` solo cuenta aquí, para las excepciones HTTP de desarrollo
    /// de issuer y redirect; el bind sigue exigiendo IP loopback.
    fn host_es_loopback(&self) -> bool {
        let sin_corchetes = self
            .host
            .strip_prefix('[')
            .and_then(|resto| resto.strip_suffix(']'))
            .unwrap_or(&self.host);

        sin_corchetes == "localhost"
            || sin_corchetes
                .parse::<IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
    }
}

/// Parsea una URL absoluta sin credenciales ni fragmento, a mano.
///
/// Sin dependencia nueva: la cerradura solo necesita esquema, host y puerto,
/// y todo lo demás —ruta, query— se deja pasar tal cual al flujo OIDC.
fn parsear_url(valor: &str, var: &'static str) -> Result<UrlValidada, ConfigError> {
    let invalida = |causa: &str| ConfigError::Invalid {
        var,
        causa: causa.to_owned(),
    };

    if valor.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(invalida("no es una URL válida"));
    }

    if valor.contains('#') {
        return Err(invalida(
            "una URL de autenticación no puede llevar fragmento",
        ));
    }

    let Some((esquema, resto)) = valor.split_once("://") else {
        return Err(invalida("tiene que ser una URL absoluta con esquema"));
    };
    let esquema = esquema.to_lowercase();

    if esquema != "http" && esquema != "https" {
        return Err(invalida("el esquema tiene que ser `http` o `https`"));
    }

    let (autoridad, camino) = match resto.find(['/', '?']) {
        Some(corte) => resto.split_at(corte),
        None => (resto, ""),
    };

    if autoridad.contains('@') {
        return Err(invalida(
            "una URL de autenticación no puede llevar credenciales",
        ));
    }

    let Some((host, puerto)) = partir_host_puerto(autoridad) else {
        return Err(invalida("el host de la URL no es válido"));
    };

    Ok(UrlValidada {
        esquema,
        host,
        puerto,
        con_query: camino.contains('?'),
    })
}

/// El issuer: HTTPS, salvo host loopback de prueba.
fn validar_issuer(issuer: &str) -> Result<(), ConfigError> {
    let url = parsear_url(issuer, OIDC_ISSUER_URL_VAR)?;

    if url.con_query {
        return Err(ConfigError::Invalid {
            var: OIDC_ISSUER_URL_VAR,
            causa: "el issuer no puede llevar query".to_owned(),
        });
    }

    if url.esquema != "https" && !url.host_es_loopback() {
        return Err(ConfigError::Insegura {
            var: OIDC_ISSUER_URL_VAR,
            causa: "el issuer tiene que ser HTTPS, salvo un host loopback de prueba".to_owned(),
        });
    }

    Ok(())
}

/// El redirect: HTTPS con host permitido, salvo HTTP loopback en desarrollo.
fn validar_redirect(
    redirect: &str,
    loopback: bool,
    allowed_hosts: &[String],
) -> Result<(), ConfigError> {
    let url = parsear_url(redirect, OIDC_REDIRECT_URL_VAR)?;

    if url.esquema != "https" && !(loopback && url.host_es_loopback()) {
        return Err(ConfigError::Insegura {
            var: OIDC_REDIRECT_URL_VAR,
            causa: "el redirect tiene que ser HTTPS, salvo HTTP con host loopback y bind \
                    loopback"
                .to_owned(),
        });
    }

    // Un redirect loopback no necesita estar en la lista: es el retorno de
    // desarrollo. Cualquier otro host sí, cuando hay lista que contrastar
    // —fuera de loopback siempre la hay—.
    if !url.host_es_loopback()
        && !allowed_hosts.is_empty()
        && !allowed_hosts.iter().any(|permitido| {
            partir_host_puerto(permitido).is_some_and(|(host, puerto)| {
                host == url.host
                    && puerto.map_or(
                        url.puerto_efectivo() == if url.esquema == "https" { 443 } else { 80 },
                        |puerto| puerto == url.puerto_efectivo(),
                    )
            })
        })
    {
        return Err(ConfigError::Insegura {
            var: OIDC_REDIRECT_URL_VAR,
            causa: format!(
                "el host del redirect no está en {ALLOWED_HOSTS_VAR}: declara el host \
                 público del panel"
            ),
        });
    }

    Ok(())
}

/// La dirección de escucha: el defecto, o la que pida la variable.
fn bind_address(leer: &impl Fn(&str) -> Option<String>) -> Result<SocketAddr, ConfigError> {
    match presencia(leer, BIND_ADDRESS_VAR) {
        // El defecto se compone en el código y no se parsea de `DEFAULT_BIND_ADDRESS`:
        // el valor por defecto no puede depender de que una cadena se pueda leer.
        Presencia::Ausente => Ok(SocketAddr::from(([127, 0, 0, 1], 8080))),
        Presencia::Vacia => Err(ConfigError::Empty {
            var: BIND_ADDRESS_VAR,
        }),
        Presencia::Valor(valor) => {
            SocketAddr::from_str(&valor).map_err(|causa| ConfigError::Invalid {
                var: BIND_ADDRESS_VAR,
                causa: causa.to_string(),
            })
        }
    }
}

/// El backend de systemd: por defecto, D-Bus contra el bus de usuario.
fn backend(leer: &impl Fn(&str) -> Option<String>) -> Result<SystemdBackend, ConfigError> {
    match opcional(leer, SYSTEMD_VAR) {
        None => Ok(SystemdBackend::Dbus),
        Some(valor) => {
            let backend = SystemdBackend::parse(&valor).ok_or_else(|| ConfigError::Invalid {
                var: SYSTEMD_VAR,
                causa: format!(
                    "se esperaba `{}` o `{}`",
                    SystemdBackend::Dbus.as_str(),
                    SystemdBackend::Fake.as_str()
                ),
            })?;

            // El fake fabrica unidades: en un binario de release no puede
            // pedirse, porque un panel enseñando datos inventados creyendo
            // que enseña la máquina es peor que un panel que no arranca.
            // En tests y desarrollo debug sigue disponible.
            if backend == SystemdBackend::Fake && !cfg!(any(test, debug_assertions)) {
                return Err(ConfigError::Insegura {
                    var: SYSTEMD_VAR,
                    causa: "el backend `fake` solo existe en tests y desarrollo debug: \
                            en release se habla con systemd por D-Bus (`dbus`)"
                        .to_owned(),
                });
            }

            Ok(backend)
        }
    }
}

/// La identidad propia declarada: las dos variables o ninguna.
///
/// Declarar solo una es una guarda a medias —protegería la unidad pero no
/// el fichero, o al revés— y no arranca, nombrando la que falta. La unidad
/// se valida como nombre de unidad de systemd y el fichero como basename
/// con extensión de Quadlet y stem válido: una identidad mal escrita que
/// nunca casa con nada daría falsa sensación de protección.
fn identidad_propia(
    leer: &impl Fn(&str) -> Option<String>,
) -> Result<Option<IdentidadPropia>, ConfigError> {
    let unidad = presencia(leer, SELF_UNIT_VAR);
    let quadlet = presencia(leer, SELF_QUADLET_VAR);

    match (unidad, quadlet) {
        (Presencia::Ausente, Presencia::Ausente) => Ok(None),
        (Presencia::Vacia, _) => Err(ConfigError::Empty { var: SELF_UNIT_VAR }),
        (_, Presencia::Vacia) => Err(ConfigError::Empty {
            var: SELF_QUADLET_VAR,
        }),
        (Presencia::Valor(_), Presencia::Ausente) => Err(ConfigError::Missing {
            var: SELF_QUADLET_VAR,
        }),
        (Presencia::Ausente, Presencia::Valor(_)) => {
            Err(ConfigError::Missing { var: SELF_UNIT_VAR })
        }
        (Presencia::Valor(unit), Presencia::Valor(quadlet)) => {
            crate::systemd::UnitName::parse(&unit).map_err(|_| ConfigError::Invalid {
                var: SELF_UNIT_VAR,
                causa: "se esperaba un nombre de unidad de systemd, por ejemplo \
                        `podpot.service`"
                    .to_owned(),
            })?;

            if !es_nombre_de_quadlet(&quadlet) {
                return Err(ConfigError::Invalid {
                    var: SELF_QUADLET_VAR,
                    causa: "se esperaba el nombre de fichero de una Quadlet, por \
                            ejemplo `podpot.container`"
                        .to_owned(),
                });
            }

            Ok(Some(IdentidadPropia { unit, quadlet }))
        }
    }
}

/// ¿Es un basename de fichero Quadlet válido?
///
/// Stem como el de la creación —empieza alfanumérico y sigue con
/// alfanuméricos, `-`, `_` o `.`— y extensión de Quadlet. Sin rutas: el
/// fichero propio se nombra como lo nombra el panel, por su basename.
fn es_nombre_de_quadlet(nombre: &str) -> bool {
    let Some((stem, _extension)) = nombre.rsplit_once('.') else {
        return false;
    };

    if stem.is_empty() || stem.len() > 200 {
        return false;
    }
    if !crate::systemd::QUADLET_EXTENSIONS
        .iter()
        .any(|extension| nombre.ends_with(extension))
    {
        return false;
    }

    let mut caracteres = stem.chars();
    let Some(primero) = caracteres.next() else {
        return false;
    };

    primero.is_ascii_alphanumeric()
        && caracteres
            .all(|caracter| caracter.is_ascii_alphanumeric() || matches!(caracter, '-' | '_' | '.'))
}

/// El directorio del panel estático tal y como lo pidió el entorno.///
/// Es `Some` sólo cuando `PODPOT_STATIC_DIR` está definida; aquí **no** se toca el
/// sistema de ficheros. Que el directorio exista —y que por tanto haya panel que
/// servir— lo confirma [`Config::confirmar_panel`] al arrancar, donde el registro
/// ya está en pie para avisar de un directorio que no existe.
fn static_dir(leer: &impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    Some(PathBuf::from(opcional(leer, STATIC_DIR_VAR)?))
}

/// El directorio de quadlets: el que pida la variable, o el del `$HOME`.
///
/// Definida expresamente sí se pregunta al disco —y se falla—: un
/// `PODPOT_QUADLET_DIR` mal puesto es un error de quien despliega, y el
/// error lo nombra a él y nunca el valor. Por defecto no se exige que
/// exista: sin Quadlets todavía, el panel arranca y el descubrimiento
/// enseña el directorio ausente como error visible.
fn quadlet_dir(leer: &impl Fn(&str) -> Option<String>) -> Result<PathBuf, ConfigError> {
    // Una variable definida manda: se valida contra el disco y, si no es un
    // directorio, el arranque falla. No se cae en silencio al defecto —quien la
    // puso creía que se iba a usar, y resolverlo a la callada escribiría donde no
    // se pidió—.
    if let Some(ruta) = opcional(leer, QUADLET_DIR_VAR) {
        let ruta = PathBuf::from(ruta);

        if ruta.is_dir() {
            return Ok(ruta);
        }

        return Err(ConfigError::Invalid {
            var: QUADLET_DIR_VAR,
            causa: "el valor no es un directorio existente".to_owned(),
        });
    }

    // Sin variable, la raíz cuelga del home del usuario y puede no
    // existir todavía: eso lo enseña el descubrimiento, no el arranque.
    // Sin `$HOME` no hay defecto que componer: se falla nombrando la
    // variable en vez de inventarse un directorio.
    let home = obligatoria(leer, HOME_VAR)?;

    Ok(PathBuf::from(home).join(".config/containers/systemd"))
}

/// El socket de la API de Podman, en tres pasos.
///
/// 1. **La variable manda**: `PODPOT_PODMAN_SOCKET` es lo que un despliegue con
///    Podman en otro sitio necesita, y se respeta tal cual —sin comprobar el
///    disco: un socket ausente es un Podman parado, y eso se explica al pedir los
///    registros, no impidiendo el arranque—.
/// 2. **`$XDG_RUNTIME_DIR`**: el defecto del usuario es
///    `$XDG_RUNTIME_DIR/podman/podman.sock`, que es donde rootless Podman lo
///    pone.
/// 3. **`/run/user/<uid>`**: sin `XDG_RUNTIME_DIR` —un servicio que no pasó por
///    `pam_systemd`, por ejemplo— se deriva el mismo directorio que el sistema
///    habría puesto, tomando el `uid` del dueño del `$HOME`. Se evita `libc`
///    porque el crate prohíbe el código inseguro (`#![forbid(unsafe_code)]`).
///
/// Sin ninguno de los tres no hay defecto que componer y se falla nombrando
/// `XDG_RUNTIME_DIR`: inventarse un socket llevaría a un `503` que no dice qué
/// arreglar.
fn podman_socket(leer: &impl Fn(&str) -> Option<String>) -> Result<PathBuf, ConfigError> {
    if let Some(ruta) = opcional(leer, PODMAN_SOCKET_VAR) {
        return Ok(PathBuf::from(ruta));
    }

    if let Some(runtime) = opcional(leer, XDG_RUNTIME_DIR_VAR) {
        return Ok(PathBuf::from(runtime).join(SOCKET_DE_PODMAN_RELATIVO));
    }

    if let Some(home) = opcional(leer, HOME_VAR)
        && let Some(uid) = uid_del_dueno(&home)
    {
        return Ok(PathBuf::from(format!("/run/user/{uid}")).join(SOCKET_DE_PODMAN_RELATIVO));
    }

    Err(ConfigError::Missing {
        var: XDG_RUNTIME_DIR_VAR,
    })
}

/// La ruta declarada del generador: absoluta o error que nombra la
/// variable sin publicar el valor.
///
/// No se comprueba contra el disco: una ruta declarada que no existe
/// es generador no alcanzable al guardar, no un arranque imposible,
/// porque abrir y leer tiene que seguir funcionando.
fn quadlet_generator(
    leer: &impl Fn(&str) -> Option<String>,
) -> Result<Option<PathBuf>, ConfigError> {
    match presencia(leer, QUADLET_GENERATOR_VAR) {
        Presencia::Ausente => Ok(None),
        Presencia::Vacia => Err(ConfigError::Empty {
            var: QUADLET_GENERATOR_VAR,
        }),
        Presencia::Valor(valor) => {
            let ruta = PathBuf::from(valor);
            if !ruta.is_absolute() {
                return Err(ConfigError::Invalid {
                    var: QUADLET_GENERATOR_VAR,
                    causa: "se esperaba la ruta absoluta del binario generador Quadlet".to_owned(),
                });
            }
            Ok(Some(ruta))
        }
    }
}

/// El binario de journal: el declarado absoluto o `journalctl` del
/// `PATH`.
///
/// Declarado vacío o relativo es error que nombra la variable. Que el
/// binario no exista no se juzga aquí: leer la configuración no debe
/// depender del disco, y los logs nacen degradados y dichos.
fn journalctl(leer: &impl Fn(&str) -> Option<String>) -> Result<PathBuf, ConfigError> {
    match presencia(leer, JOURNALCTL_VAR) {
        Presencia::Ausente => Ok(PathBuf::from("journalctl")),
        Presencia::Vacia => Err(ConfigError::Empty {
            var: JOURNALCTL_VAR,
        }),
        Presencia::Valor(valor) => {
            let ruta = PathBuf::from(valor);
            if !ruta.is_absolute() {
                return Err(ConfigError::Invalid {
                    var: JOURNALCTL_VAR,
                    causa: "se esperaba la ruta absoluta del binario journalctl".to_owned(),
                });
            }
            Ok(ruta)
        }
    }
}

/// Los directorios de journal: los declarados absolutos separados por
/// dos puntos o los conocidos.
///
/// Declarada vacía, con entrada vacía o relativa es error que nombra
/// la variable sin publicar su valor. Que un directorio no exista no
/// se juzga aquí: el lector lo dice degradado con el montaje que
/// falta.
fn journal_dirs(leer: &impl Fn(&str) -> Option<String>) -> Result<Vec<PathBuf>, ConfigError> {
    match presencia(leer, JOURNAL_DIRS_VAR) {
        Presencia::Ausente => Ok(JOURNAL_DIRS_POR_DEFECTO.iter().map(PathBuf::from).collect()),
        Presencia::Vacia => Err(ConfigError::Empty {
            var: JOURNAL_DIRS_VAR,
        }),
        Presencia::Valor(valor) => {
            let mut dirs = Vec::new();
            for entrada in valor.split(':') {
                let ruta = PathBuf::from(entrada.trim());
                if entrada.trim().is_empty() || !ruta.is_absolute() {
                    return Err(ConfigError::Invalid {
                        var: JOURNAL_DIRS_VAR,
                        causa:
                            "se esperaban directorios absolutos de journal separados por dos puntos"
                                .to_owned(),
                    });
                }
                if !dirs.contains(&ruta) {
                    dirs.push(ruta);
                }
            }
            Ok(dirs)
        }
    }
}

/// La URL del webhook: ausente apaga, presente se valida.
///
/// Tiene que parsear como URL http o https con host. El
/// error nombra la variable y la causa sin publicar el
/// valor: la URL puede llevar credencial.
fn webhook_url(leer: &impl Fn(&str) -> Option<String>) -> Result<Option<String>, ConfigError> {
    match presencia(leer, WEBHOOK_URL_VAR) {
        Presencia::Ausente => Ok(None),
        Presencia::Vacia => Err(ConfigError::Empty {
            var: WEBHOOK_URL_VAR,
        }),
        Presencia::Valor(valor) => {
            let valida = reqwest::Url::parse(&valor)
                .map(|url| {
                    matches!(url.scheme(), "http" | "https")
                        && url.host_str().is_some_and(|host| !host.is_empty())
                })
                .unwrap_or(false);
            if !valida {
                return Err(ConfigError::Invalid {
                    var: WEBHOOK_URL_VAR,
                    causa: "se esperaba una URL http o https con host".to_owned(),
                });
            }
            Ok(Some(valor))
        }
    }
}

/// El directorio de copias previas: el declarado, el del estado del
/// usuario o ninguno.
///
/// Declarado vacío o relativo es error que nombra la variable, y
/// dentro de la raíz descubierta también: la copia se descubriría
/// como archivo suelto. La comprobación es léxica —el directorio
/// puede no existir todavía— y el pipeline la repite contra el disco
/// por si un enlace lo mete dentro. Sin variable se compone desde
/// `XDG_STATE_HOME` o desde `HOME`; sin ninguno queda sin resolver.
/// Directorio de drop-ins del temporizador nativo:
/// `XDG_CONFIG_HOME` absoluto o `~/.config`, hasta
/// `systemd/user/podman-auto-update.timer.d`. Sin
/// variable nueva: es la ruta que systemd ya lee.
fn directorio_drop_ins(
    leer: &impl Fn(&str) -> Option<String>,
    home_dir: Option<&Path>,
    avisos: &mut Vec<String>,
) -> Option<PathBuf> {
    let cola = ["systemd", "user", "podman-auto-update.timer.d"];
    if let Some(valor) = opcional(leer, XDG_CONFIG_HOME_VAR) {
        let base = PathBuf::from(&valor);
        if base.is_absolute() {
            let mut ruta = base;
            for parte in cola {
                ruta.push(parte);
            }
            return Some(ruta);
        }
        avisos.push(format!(
            "{XDG_CONFIG_HOME_VAR} es relativo y se ignora para el temporizador"
        ));
    }
    match home_dir {
        Some(home) if home.is_absolute() => {
            let mut ruta = home.join(".config");
            for parte in cola {
                ruta.push(parte);
            }
            Some(ruta)
        }
        _ => None,
    }
}

/// Ruta de un archivo de podpot en casa, XDG absoluto o HOME.
///
/// XDG relativo se ignora y se dice; HOME relativo no
/// compone rutas de ajustes. Sin ruta no se impide
/// arrancar: Ajustes se degrada a solo lectura dicho.
fn ruta_en_casa(
    leer: &impl Fn(&str) -> Option<String>,
    var_xdg: &'static str,
    home_dir: Option<&Path>,
    defecto: &[&str],
    archivo: &str,
    avisos: &mut Vec<String>,
) -> Option<PathBuf> {
    if let Some(valor) = opcional(leer, var_xdg) {
        let base = PathBuf::from(&valor);
        if base.is_absolute() {
            return Some(base.join("podpot").join(archivo));
        }
        avisos.push(format!(
            "{var_xdg} es relativo y se ignora: se usa el defecto de HOME si existe"
        ));
    }
    match home_dir {
        Some(home) if home.is_absolute() => {
            let mut ruta = home.to_path_buf();
            for parte in defecto {
                ruta.push(parte);
            }
            Some(ruta.join("podpot").join(archivo))
        }
        Some(_) => {
            avisos.push("HOME no es absoluto: no se resuelven rutas de ajustes".to_owned());
            None
        }
        None => None,
    }
}

fn backup_dir(
    leer: &impl Fn(&str) -> Option<String>,
    quadlet_dir: &Path,
) -> Result<Option<PathBuf>, ConfigError> {
    let dir = match presencia(leer, BACKUP_DIR_VAR) {
        Presencia::Vacia => {
            return Err(ConfigError::Empty {
                var: BACKUP_DIR_VAR,
            });
        }
        Presencia::Valor(valor) => {
            let ruta = PathBuf::from(valor);
            if !ruta.is_absolute() {
                return Err(ConfigError::Invalid {
                    var: BACKUP_DIR_VAR,
                    causa: "se esperaba la ruta absoluta del directorio de copias".to_owned(),
                });
            }
            Some(ruta)
        }
        Presencia::Ausente => {
            if let Some(estado) = opcional(leer, XDG_STATE_HOME_VAR) {
                Some(PathBuf::from(estado).join("podpot/backups"))
            } else {
                opcional(leer, HOME_VAR)
                    .map(|home| PathBuf::from(home).join(".local/state/podpot/backups"))
            }
        }
    };

    if let Some(dir) = &dir
        && (dir == quadlet_dir || dir.starts_with(quadlet_dir))
    {
        return Err(ConfigError::Invalid {
            var: BACKUP_DIR_VAR,
            causa: "el directorio de copias tiene que quedar fuera de la raíz de Quadlets"
                .to_owned(),
        });
    }

    Ok(dir)
}

/// El directorio de ejecución del despliegue, si se conoce.
///
/// El declarado en `XDG_RUNTIME_DIR` o el que se deriva del socket de
/// Podman cuando este cuelga de `/run/user/<uid>/podman/`.
fn runtime_dir(leer: &impl Fn(&str) -> Option<String>, podman_socket: &Path) -> Option<PathBuf> {
    if let Some(runtime) = opcional(leer, XDG_RUNTIME_DIR_VAR) {
        return Some(PathBuf::from(runtime));
    }

    let podman = podman_socket.parent()?;
    if podman.file_name().is_some_and(|nombre| nombre == "podman") {
        return podman.parent().map(Path::to_path_buf);
    }
    None
}

/// El `uid` del dueño de una ruta, si se puede leer.
///
/// Es la derivación de `/run/user/<uid>` sin `libc`: el `$HOME` de un usuario es
/// suyo, así que su dueño **es** el `uid` de la sesión. Cualquier fallo —la ruta
/// no existe, no se puede leer— devuelve `None` y quien llama decide.
#[cfg(unix)]
fn uid_del_dueno(ruta: &str) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;

    std::fs::metadata(ruta)
        .ok()
        .map(|metadatos| metadatos.uid())
}

/// Fuera de Unix no hay `uid` que derivar: podpot es una aplicación de Podman y
/// systemd, y sin el concepto de usuario no hay defecto que componer.
#[cfg(not(unix))]
fn uid_del_dueno(_ruta: &str) -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    use super::{
        Allowlist, AuthMode, Config, ConfigError, DEFAULT_BIND_ADDRESS, DEFAULT_OIDC_REDIRECT_URL,
        MIN_SECRET_LEN, SystemdBackend,
    };

    /// Un entorno con sólo las variables indicadas: el resto se lee como ausente.
    ///
    /// `HOME` entra siempre, y al final, para que el defecto del directorio de
    /// quadlets se resuelva sin que cada prueba tenga que acordarse: como la
    /// búsqueda se queda con la **primera** coincidencia, una prueba que declare
    /// su propio `HOME` sigue mandando.
    ///
    /// `XDG_RUNTIME_DIR` entra por la misma razón: es lo que resuelve el defecto
    /// del socket de Podman sin tocar el disco. Una prueba que quiera medir la
    /// derivación desde `$HOME` lo deja fuera con su propia fuente.
    fn fuente(pares: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + use<> {
        let pares: Vec<(String, String)> = pares
            .iter()
            .map(|(clave, valor)| ((*clave).to_owned(), (*valor).to_owned()))
            .chain([
                (super::HOME_VAR.to_owned(), "/home/tester".to_owned()),
                (
                    super::XDG_RUNTIME_DIR_VAR.to_owned(),
                    "/run/user/1000".to_owned(),
                ),
            ])
            .collect();

        move |clave: &str| {
            pares
                .iter()
                .find(|(nombre, _)| nombre == clave)
                .map(|(_, valor)| valor.clone())
        }
    }

    /// El caso mínimo que arranca: sin ninguna variable obligatoria.
    fn minimo() -> impl Fn(&str) -> Option<String> + use<> {
        fuente(&[])
    }

    /// Escenario «Valor por defecto del bind»: sin `BIND_ADDRESS`, se escucha en
    /// `127.0.0.1:8080`.
    #[test]
    fn sin_bind_address_se_escucha_en_loopback_8080() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(
            config.bind_address,
            SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080),
            "el defecto del bind tiene que ser 127.0.0.1:8080"
        );
        assert_eq!(DEFAULT_BIND_ADDRESS, "127.0.0.1:8080");
    }

    /// Escenario «Bind vacío no cae al defecto»: definida y vacía es un error que
    /// nombra la variable, nunca el valor por defecto.
    #[test]
    fn un_bind_vacio_no_cae_al_defecto() {
        let error = Config::from_source(fuente(&[("BIND_ADDRESS", "")]))
            .expect_err("un BIND_ADDRESS vacío no puede dar una configuración en pie");

        assert_eq!(
            error,
            ConfigError::Empty {
                var: "BIND_ADDRESS"
            },
            "el error tiene que nombrar la variable vacía: {error}"
        );
        assert!(
            error.to_string().contains("BIND_ADDRESS"),
            "el mensaje tiene que nombrar la variable: {error}"
        );
    }

    /// Escenario «Valor malformado»: lo que no es `host:puerto` falla nombrando la
    /// variable, y sin dejar entrever el valor por defecto.
    #[test]
    fn un_bind_malformado_falla_nombrando_la_variable() {
        for malo in [
            "8080",
            "127.0.0.1",
            "localhost",
            "127.0.0.1:no-es-un-puerto",
        ] {
            let error = Config::from_source(fuente(&[("BIND_ADDRESS", malo)]))
                .expect_err("un BIND_ADDRESS malformado no puede dar una configuración en pie");

            assert!(
                matches!(
                    error,
                    ConfigError::Invalid {
                        var: "BIND_ADDRESS",
                        ..
                    }
                ),
                "se esperaba un error de valor inválido nombrando la variable: {error}"
            );
        }
    }

    /// Escenario «Arranque sin base de datos»: sin `DATABASE_URL` la
    /// configuración es válida; ninguna base es requisito de arranque.
    #[test]
    fn sin_database_url_la_configuracion_es_valida() {
        Config::from_source(fuente(&[])).expect("sin DATABASE_URL tiene que arrancar");
    }

    /// Escenario «Variable retirada presente»: con `DATABASE_URL` definida el
    /// arranque falla nombrándola y pidiendo retirarla, sin publicar su valor.
    #[test]
    fn con_database_url_falla_nombrandola_sin_publicar_su_valor() {
        let error = Config::from_source(fuente(&[(
            "DATABASE_URL",
            "postgres://usuario:secreto@host/base",
        )]))
        .expect_err("con DATABASE_URL no puede haber configuración");

        assert_eq!(
            error,
            ConfigError::Removed {
                var: "DATABASE_URL"
            }
        );
        assert!(
            error.to_string().contains("DATABASE_URL"),
            "el mensaje tiene que nombrar la variable: {error}"
        );
        assert!(
            !error.to_string().contains("secreto"),
            "el mensaje no puede publicar el valor: {error}"
        );
    }

    /// Requisito «Variables del entorno»: `RUST_LOG` no es obligatoria y su ausencia
    /// tiene un defecto sensato.
    #[test]
    fn rust_log_es_opcional_y_tiene_defecto() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(config.log_filter, "info");
    }

    /// Requisito «Variables del entorno»: `RUST_LOG` definida se respeta.
    #[test]
    fn rust_log_definida_se_respeta() {
        let config = Config::from_source(fuente(&[("RUST_LOG", "podpot=debug,tower_http=warn")]))
            .expect("RUST_LOG es un filtro válido");

        assert_eq!(config.log_filter, "podpot=debug,tower_http=warn");
    }

    /// Requisito «Variables del entorno»: el backend de systemd es una variable con
    /// prefijo `PODPOT_`, y sin ella se habla por D-Bus con el bus de usuario.
    #[test]
    fn el_backend_de_systemd_va_con_prefijo_y_por_defecto_es_dbus() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");
        assert_eq!(config.systemd_backend, SystemdBackend::Dbus);

        let config = Config::from_source(fuente(&[("PODPOT_SYSTEMD", "fake")]))
            .expect("`fake` es un backend conocido");
        assert_eq!(config.systemd_backend, SystemdBackend::Fake);

        let error = Config::from_source(fuente(&[("PODPOT_SYSTEMD", "telepatia")]))
            .expect_err("un backend desconocido no puede arrancar");
        assert!(
            matches!(
                error,
                ConfigError::Invalid {
                    var: "PODPOT_SYSTEMD",
                    ..
                }
            ),
            "el error tiene que nombrar la variable: {error}"
        );
    }

    /// La identidad propia se declara con las dos variables y se valida:
    /// una sin la otra no arranca, y un nombre que nunca casaría tampoco.
    #[test]
    fn la_identidad_propia_exige_las_dos_variables_validadas() {
        let config = Config::from_source(minimo()).expect("sin declarar también arranca");
        assert_eq!(config.identidad_propia, None);
        assert!(!config.es_unidad_propia("podpot.service"));

        let config = Config::from_source(fuente(&[
            ("PODPOT_SELF_UNIT", "podpot.service"),
            ("PODPOT_SELF_QUADLET", "podpot.container"),
        ]))
        .expect("la identidad propia declarada es configuración válida");
        assert!(config.es_unidad_propia("podpot.service"));
        assert!(config.es_quadlet_propia("podpot.container"));
        assert!(!config.es_unidad_propia("otra.service"));

        for (pares, var) in [
            (
                vec![("PODPOT_SELF_UNIT", "podpot.service")],
                "PODPOT_SELF_QUADLET",
            ),
            (
                vec![("PODPOT_SELF_QUADLET", "podpot.container")],
                "PODPOT_SELF_UNIT",
            ),
            (
                vec![
                    ("PODPOT_SELF_UNIT", "podpot"),
                    ("PODPOT_SELF_QUADLET", "podpot.container"),
                ],
                "PODPOT_SELF_UNIT",
            ),
            (
                vec![
                    ("PODPOT_SELF_UNIT", "podpot.service"),
                    ("PODPOT_SELF_QUADLET", "/ruta/podpot.container"),
                ],
                "PODPOT_SELF_QUADLET",
            ),
            (
                vec![
                    ("PODPOT_SELF_UNIT", "podpot.service"),
                    ("PODPOT_SELF_QUADLET", "podpot.txt"),
                ],
                "PODPOT_SELF_QUADLET",
            ),
        ] {
            let error = Config::from_source(fuente(&pares))
                .expect_err("una identidad propia a medias o inválida no arranca");
            assert!(
                error.to_string().contains(var),
                "el error tiene que nombrar {var}: {error}"
            );
        }
    }

    /// Requisito «Servicio del panel»: sin `PODPOT_STATIC_DIR` no hay panel y la
    /// configuración sigue siendo válida —la aplicación arranca sólo como API—.
    #[test]
    fn sin_podpot_static_dir_la_app_es_solo_api() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(config.static_dir, None);
    }

    /// Requisito «Servicio del panel»: definido **y** existente, se sirve desde ahí.
    #[test]
    fn un_podpot_static_dir_que_existe_se_usa() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let ruta = dir.path().to_str().expect("la ruta de prueba es UTF-8");

        let mut config = Config::from_source(fuente(&[("PODPOT_STATIC_DIR", ruta)]))
            .expect("un directorio de panel existente es configuración válida");

        config.confirmar_panel();

        assert_eq!(config.static_dir.as_deref(), Some(dir.path()));
    }

    /// El entorno pide un panel, pero quien sabe si existe es el disco: leer la
    /// configuración no toca el sistema de ficheros.
    #[test]
    fn podpot_static_dir_se_lee_tal_y_como_llega() {
        let config = Config::from_source(fuente(&[("PODPOT_STATIC_DIR", "/no/existe/este/panel")]))
            .expect("un panel ausente no puede impedir el arranque");

        assert_eq!(
            config.static_dir.as_deref(),
            Some(std::path::Path::new("/no/existe/este/panel"))
        );
    }

    /// Y al confirmarlo contra el disco, uno que no existe se descarta —con el
    /// aviso que el arranque ya puede dar—: definido pero inexistente **no**
    /// rompe el arranque, se arranca sólo como API.
    #[test]
    fn un_podpot_static_dir_inexistente_se_descarta_al_confirmar() {
        let mut config =
            Config::from_source(fuente(&[("PODPOT_STATIC_DIR", "/no/existe/este/panel")]))
                .expect("un panel ausente no puede impedir el arranque");

        config.confirmar_panel();

        assert_eq!(config.static_dir, None);
    }

    /// El volcado de arranque no puede publicar el valor de las variables que no son
    /// suyas: describe lo que sí puede contar.
    #[test]
    fn describe_cuenta_lo_que_puede_contar() {
        let config = Config::from_source(fuente(&[("BIND_ADDRESS", "127.0.0.1:9999")]))
            .expect("la configuración se lee");

        let descrito = config.describe();

        assert!(descrito.contains("127.0.0.1:9999"), "{descrito}");
        assert!(descrito.contains("dbus"), "{descrito}");
        assert!(
            descrito.contains("panel=ausente"),
            "el volcado tiene que decir si hay panel: {descrito}"
        );
    }

    /// Escenario «Generador sin declarar»: sin variable no hay ruta
    /// declarada y el volcado dice que se busca en las conocidas.
    #[test]
    fn sin_generador_declarado_se_busca_en_las_rutas_conocidas() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(config.quadlet_generator, None);
        assert!(
            config
                .describe()
                .contains("generador=busqueda-en-rutas-conocidas"),
            "{}",
            config.describe()
        );
    }

    /// Escenario «Generador declarado»: la ruta absoluta manda aunque
    /// no exista todavía; vacía o relativa no arranca.
    #[test]
    fn el_generador_declarado_tiene_que_ser_absoluto() {
        let config = Config::from_source(fuente(&[(
            super::QUADLET_GENERATOR_VAR,
            "/usr/libexec/podman/quadlet",
        )]))
        .expect("la configuración se lee");
        assert_eq!(
            config.quadlet_generator,
            Some(std::path::PathBuf::from("/usr/libexec/podman/quadlet"))
        );

        for valor in ["", "podman/quadlet"] {
            let error = Config::from_source(fuente(&[(super::QUADLET_GENERATOR_VAR, valor)]))
                .expect_err("vacío o relativo no arranca");
            assert!(
                error.to_string().contains(super::QUADLET_GENERATOR_VAR),
                "{error}"
            );
        }
    }

    /// Escenario «Journal por defecto»: sin variables, el binario del
    /// `PATH` y los directorios conocidos.
    /// Escenario «Webhook sin URL y con URL»: ausente apaga
    /// y el volcado lo dice ausente; presente válida activa
    /// sin publicar la URL, que puede llevar credencial.
    #[test]
    fn el_webhook_sin_url_no_llama_a_nadie_y_con_url_no_se_publica() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");
        assert_eq!(config.webhook_url, None);
        assert!(
            config.describe().contains("webhook_semilla=ausente"),
            "{}",
            config.describe()
        );

        let url = "https://avisos.example.test/credencial-distinguible";
        let config = Config::from_source(fuente(&[(super::WEBHOOK_URL_VAR, url)]))
            .expect("la URL válida se lee");
        assert_eq!(config.webhook_url.as_deref(), Some(url));
        assert!(
            config.describe().contains("webhook_semilla=presente"),
            "{}",
            config.describe()
        );
        assert!(
            !config.describe().contains("credencial-distinguible"),
            "la URL no sale en el volcado: {}",
            config.describe()
        );
    }

    /// Escenario «URL de webhook inválida»: vacía, sin
    /// esquema http o https o sin host no arranca, y el
    /// error nombra la variable sin publicar el valor.
    #[test]
    fn la_url_de_webhook_invalida_no_arranca() {
        for valor in [
            "",
            "avisos-distinguible",
            "ftp://avisos.example.test/credencial-distinguible",
            "https://:443/sin-host-distinguible",
        ] {
            let error = Config::from_source(fuente(&[(super::WEBHOOK_URL_VAR, valor)]))
                .expect_err("la URL inválida no arranca");
            let mensaje = error.to_string();
            assert!(
                mensaje.contains(super::WEBHOOK_URL_VAR),
                "el error nombra la variable: {mensaje}"
            );
            assert!(
                !mensaje.contains("distinguible"),
                "el error no publica el valor: {mensaje}"
            );
        }
    }

    #[test]
    fn el_journal_por_defecto_usa_el_path_y_los_directorios_conocidos() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(config.journalctl, std::path::PathBuf::from("journalctl"));
        assert_eq!(
            config.journal_dirs,
            vec![
                std::path::PathBuf::from("/run/log/journal"),
                std::path::PathBuf::from("/var/log/journal"),
            ]
        );
        assert!(
            config.describe().contains("journalctl=journalctl"),
            "{}",
            config.describe()
        );
    }

    /// Escenario «Journal declarado»: binario y directorios absolutos
    /// mandan aunque no existan; vacío o relativo no arranca y el error
    /// nombra la variable sin publicar su valor.
    #[test]
    fn el_journal_declarado_tiene_que_ser_absoluto() {
        let config = Config::from_source(fuente(&[
            (super::JOURNALCTL_VAR, "/usr/bin/journalctl"),
            (super::JOURNAL_DIRS_VAR, "/run/log/journal:/var/log/journal"),
        ]))
        .expect("la configuración se lee");
        assert_eq!(
            config.journalctl,
            std::path::PathBuf::from("/usr/bin/journalctl")
        );
        assert_eq!(config.journal_dirs.len(), 2);

        for (var, valor) in [
            (super::JOURNALCTL_VAR, ""),
            (super::JOURNALCTL_VAR, "bin/journalctl"),
            (super::JOURNAL_DIRS_VAR, ""),
            (super::JOURNAL_DIRS_VAR, "relativo-distinguible"),
            (super::JOURNAL_DIRS_VAR, "/run/log/journal:"),
            (
                super::JOURNAL_DIRS_VAR,
                "/run/log/journal:relativo-distinguible",
            ),
        ] {
            let error = Config::from_source(fuente(&[(var, valor)]))
                .expect_err("vacío o relativo no arranca");
            assert!(error.to_string().contains(var), "{error}");
            if !valor.is_empty() {
                assert!(
                    !error.to_string().contains(valor),
                    "el error no publica el valor: {error}"
                );
            }
        }
    }

    /// Escenario «Copias por defecto»: sin variable cuelgan del
    /// estado del usuario, fuera de la raíz.
    #[test]
    fn las_copias_cuelgan_del_estado_del_usuario() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");
        assert_eq!(
            config.backup_dir,
            Some(std::path::PathBuf::from(
                "/home/tester/.local/state/podpot/backups"
            ))
        );

        let config = Config::from_source(fuente(&[(
            super::XDG_STATE_HOME_VAR,
            "/home/tester/estado",
        )]))
        .expect("la configuración se lee");
        assert_eq!(
            config.backup_dir,
            Some(std::path::PathBuf::from(
                "/home/tester/estado/podpot/backups"
            ))
        );
    }

    /// Ajustes y estado cuelgan de XDG absoluto o de HOME;
    /// XDG relativo se ignora y se dice.
    #[test]
    fn ajustes_y_estado_resuelven_en_casa() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");
        assert_eq!(
            config.settings_path,
            Some(std::path::PathBuf::from(
                "/home/tester/.config/podpot/settings.toml"
            ))
        );
        assert_eq!(
            config.update_state_path,
            Some(std::path::PathBuf::from(
                "/home/tester/.local/state/podpot/update-state.toml"
            ))
        );

        let config = Config::from_source(fuente(&[
            (super::XDG_CONFIG_HOME_VAR, "relativo"),
            (super::XDG_STATE_HOME_VAR, "/home/tester/estado"),
        ]))
        .expect("la configuración se lee");
        assert_eq!(
            config.settings_path,
            Some(std::path::PathBuf::from(
                "/home/tester/.config/podpot/settings.toml"
            ))
        );
        assert_eq!(
            config.update_state_path,
            Some(std::path::PathBuf::from(
                "/home/tester/estado/podpot/update-state.toml"
            ))
        );
        assert!(
            config
                .settings_path_warnings
                .iter()
                .any(|aviso| aviso.contains("XDG_CONFIG_HOME")),
            "{:?}",
            config.settings_path_warnings
        );
    }

    /// Escenario «Copias dentro de la raíz»: declararlas dentro del
    /// directorio descubierto no arranca.
    #[test]
    fn las_copias_dentro_de_la_raiz_no_arrancan() {
        let error = Config::from_source(fuente(&[(
            super::BACKUP_DIR_VAR,
            "/home/tester/.config/containers/systemd/copias",
        )]))
        .expect_err("dentro de la raíz no arranca");
        assert!(error.to_string().contains(super::BACKUP_DIR_VAR), "{error}");
    }

    /// Escenario «Valor por defecto»: sin `PODPOT_QUADLET_DIR` el destino es
    /// `$HOME/.config/containers/systemd`.
    #[test]
    fn sin_podpot_quadlet_dir_el_destino_cuelga_del_home() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(
            config.quadlet_dir,
            std::path::Path::new("/home/tester/.config/containers/systemd"),
            "el defecto del directorio de quadlets tiene que ser el del usuario"
        );

        assert!(
            config.describe().contains("quadlets="),
            "el volcado de arranque tiene que decir dónde escribe: {}",
            config.describe()
        );
    }

    /// Sin `$HOME` no hay defecto que componer, y el error lo dice: no se
    /// inventa un directorio.
    #[test]
    fn sin_home_no_hay_directorio_de_quadlets_por_defecto() {
        let error =
            Config::from_source(|_| None).expect_err("sin HOME no se puede resolver el defecto");

        assert_eq!(
            error,
            ConfigError::Missing { var: "HOME" },
            "el error tiene que nombrar la variable que falta: {error}"
        );
    }

    /// Escenario «Valor no es un directorio»: el arranque falla nombrando la
    /// variable, nunca el valor.
    #[test]
    fn un_podpot_quadlet_dir_que_no_es_directorio_no_arranca() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let fichero = dir.path().join("no-es-un-directorio");
        std::fs::write(&fichero, "no soy un directorio").expect("el fichero de prueba se escribe");
        let ruta = fichero.to_str().expect("la ruta de prueba es UTF-8");

        let error = Config::from_source(fuente(&[("PODPOT_QUADLET_DIR", ruta)]))
            .expect_err("un destino que no es un directorio no puede dar un arranque");

        assert!(
            matches!(
                error,
                ConfigError::Invalid {
                    var: "PODPOT_QUADLET_DIR",
                    ..
                }
            ),
            "se esperaba un error nombrando la variable: {error}"
        );
        assert!(
            error.to_string().contains("PODPOT_QUADLET_DIR"),
            "el mensaje tiene que nombrar la variable: {error}"
        );
        assert!(
            !error.to_string().contains("no-es-un-directorio"),
            "el mensaje no puede publicar el valor: {error}"
        );
    }

    /// Y un `PODPOT_QUADLET_DIR` que no existe tampoco vale: el destino tiene que
    /// estar en pie, porque la creación no inventa directorios.
    #[test]
    fn un_podpot_quadlet_dir_ausente_no_arranca() {
        let error =
            Config::from_source(fuente(&[("PODPOT_QUADLET_DIR", "/no/existe/esta/carpeta")]))
                .expect_err("un destino que no existe no puede dar un arranque");

        assert!(
            matches!(
                error,
                ConfigError::Invalid {
                    var: "PODPOT_QUADLET_DIR",
                    ..
                }
            ),
            "se esperaba un error nombrando la variable: {error}"
        );
    }

    /// Escenario «Directorio por defecto ausente»: sin variable y sin
    /// directorio, la configuración es válida y el descubrimiento será
    /// vacío con error visible. Un usuario sin Quadlets todavía no es
    /// un error de despliegue.
    #[test]
    fn sin_variable_y_sin_directorio_por_defecto_se_arranca() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let home = dir.path().to_str().expect("la ruta de prueba es UTF-8");

        let config = Config::from_source(fuente(&[("HOME", home)]))
            .expect("sin directorio por defecto la configuración es válida");

        assert_eq!(
            config.quadlet_dir,
            dir.path().join(".config/containers/systemd")
        );
        assert!(
            !config.quadlet_dir.exists(),
            "el directorio de la prueba no existe de verdad"
        );
    }

    /// Escenario «Directorio válido»: existe, se usa tal cual.
    #[test]
    fn un_podpot_quadlet_dir_que_existe_se_usa() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let ruta = dir.path().to_str().expect("la ruta de prueba es UTF-8");

        let config = Config::from_source(fuente(&[("PODPOT_QUADLET_DIR", ruta)]))
            .expect("un directorio existente es configuración válida");

        assert_eq!(config.quadlet_dir, dir.path());
    }

    /// Escenario «Valor por defecto»: sin `PODPOT_PODMAN_SOCKET`, el socket es el
    /// del usuario —`$XDG_RUNTIME_DIR/podman/podman.sock`—.
    #[test]
    fn sin_podpot_podman_socket_el_defecto_cuelga_del_directorio_de_ejecucion() {
        let config = Config::from_source(minimo()).expect("la configuración mínima debe leerse");

        assert_eq!(
            config.podman_socket,
            std::path::Path::new("/run/user/1000/podman/podman.sock"),
            "el defecto del socket tiene que ser el del usuario"
        );
        assert!(
            config.describe().contains("podman_socket="),
            "el volcado de arranque tiene que decir de qué socket se leen los logs: {}",
            config.describe()
        );
    }

    /// Escenario «Valor explícito»: `PODPOT_PODMAN_SOCKET` manda tal cual, sin
    /// comprobarlo contra el disco —un socket ausente es un Podman parado, y eso
    /// se explica al pedir los registros, no impidiendo el arranque—.
    #[test]
    fn un_podpot_podman_socket_definido_se_respeta() {
        let config = Config::from_source(fuente(&[(
            "PODPOT_PODMAN_SOCKET",
            "/otro/sitio/podman.sock",
        )]))
        .expect("un socket declarado es configuración válida");

        assert_eq!(
            config.podman_socket,
            std::path::Path::new("/otro/sitio/podman.sock")
        );
    }

    /// Sin `XDG_RUNTIME_DIR` se deriva el mismo directorio que el sistema habría
    /// puesto, a partir del dueño del `$HOME`: es el caso de un servicio que no
    /// pasó por `pam_systemd`.
    #[test]
    fn sin_xdg_runtime_dir_el_socket_se_deriva_del_home() {
        let home = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");

        let config = Config::from_source(|clave| match clave {
            "HOME" => Some(home.path().to_string_lossy().into_owned()),
            _ => None,
        })
        .expect("sin XDG_RUNTIME_DIR se deriva del dueño del HOME");

        let ruta = config.podman_socket.to_string_lossy().into_owned();

        assert!(
            ruta.starts_with("/run/user/"),
            "el socket derivado tiene que colgar de /run/user: {ruta}"
        );
        assert!(
            ruta.ends_with("/podman/podman.sock"),
            "el socket derivado tiene que ser el de Podman: {ruta}"
        );
    }

    /// Y sin ninguna de las dos —ni `XDG_RUNTIME_DIR` ni un `$HOME` que exista—
    /// el arranque falla nombrando la variable, en vez de inventarse un socket
    /// que llevaría a un `503` que no dice qué arreglar.
    #[test]
    fn sin_xdg_runtime_dir_ni_home_no_hay_socket_por_defecto() {
        let error = Config::from_source(|clave| match clave {
            // Un `HOME` declarado —si no, el directorio de quadlets fallaría
            // antes— pero que no existe: no hay dueño del que derivar el `uid`.
            "HOME" => Some("/no/existe/este/home".to_owned()),
            _ => None,
        })
        .expect_err("sin directorio de ejecución no hay socket que componer");

        assert_eq!(
            error,
            ConfigError::Missing {
                var: "XDG_RUNTIME_DIR"
            },
            "el error tiene que nombrar la variable que falta: {error}"
        );
    }

    /// Secreto de firma de la sesión de las pruebas, con longitud de sobra.
    const SECRETO: &str = "secreto-de-firma-distinguible-000000000000000000000000000000";
    /// Emisor del proveedor de pruebas.
    const OIDC_ISSUER: &str = "https://idp.example.test/realms/podpot";
    /// Identificador público del cliente de pruebas.
    const OIDC_CLIENT_ID: &str = "podpot-panel";
    /// Secreto del cliente OIDC: solo tiene que estar presente.
    const OIDC_CLIENT_SECRET: &str = "secreto-de-cliente-oidc-distinguible";
    /// URL de retorno con esquema `https`: el caso del despliegue.
    const OIDC_REDIRECT_HTTPS: &str = "https://podpot.example.test/api/v1/auth/callback";

    /// Escenario «Las tres definidas activan OIDC»: el modo es `oidc` y se exige
    /// el secreto de firma de la sesión.
    #[test]
    fn las_tres_variables_oidc_juntas_en_cienden_la_autenticacion() {
        let config = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect("las tres variables del proveedor más el secreto son configuración válida");

        match &config.auth {
            AuthMode::Oidc(settings) => {
                assert_eq!(settings.issuer, OIDC_ISSUER);
                assert_eq!(settings.client_id, OIDC_CLIENT_ID);
                assert_eq!(settings.client_secret.expose(), OIDC_CLIENT_SECRET);
            }
            AuthMode::Disabled => panic!("las tres variables OIDC deben encender la autenticación"),
        }

        assert_eq!(config.auth.as_str(), "oidc");
        assert!(
            config.secret.is_some(),
            "en modo oidc tiene que haber secreto de firma"
        );
    }

    /// Escenario «Ninguna definida»: el modo es `disabled` y no se exige el
    /// secreto —la aplicación arranca como antes—.
    #[test]
    fn sin_ninguna_variable_oidc_el_modo_es_disabled_y_no_se_exige_secreto() {
        let config =
            Config::from_source(minimo()).expect("sin variables OIDC la configuración arranca");

        assert!(
            matches!(config.auth, AuthMode::Disabled),
            "sin variables OIDC el modo tiene que ser disabled"
        );
        assert_eq!(config.auth.as_str(), "disabled");
        assert!(
            config.secret.is_none(),
            "sin autenticación no hay sesión que firmar"
        );
    }

    /// Escenario «Definición parcial»: arranca fallando y nombra la variable que
    /// falta, sea cual sea.
    #[test]
    fn una_configuracion_oidc_parcial_no_arranca_y_nombra_la_que_falta() {
        // Falta el emisor.
        let error = Config::from_source(fuente(&[
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect_err("una configuración OIDC a medias no puede arrancar");

        assert_eq!(
            error,
            ConfigError::IncompleteOidc {
                var: "PODPOT_OIDC_ISSUER_URL"
            }
        );
        assert!(
            error.to_string().contains("PODPOT_OIDC_ISSUER_URL"),
            "el error tiene que nombrar la variable que falta: {error}"
        );

        // Falta el identificador del cliente.
        let error = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect_err("una configuración OIDC a medias no puede arrancar");

        assert_eq!(
            error,
            ConfigError::IncompleteOidc {
                var: "PODPOT_OIDC_CLIENT_ID"
            }
        );

        // Falta el secreto del cliente.
        let error = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect_err("una configuración OIDC a medias no puede arrancar");

        assert_eq!(
            error,
            ConfigError::IncompleteOidc {
                var: "PODPOT_OIDC_CLIENT_SECRET"
            }
        );
    }

    /// Escenario «Redirect por defecto»: sin `PODPOT_OIDC_REDIRECT_URL` el
    /// retorno es el callback local, coherente con el bind por defecto.
    #[test]
    fn sin_redirect_url_el_retorno_es_el_callback_local() {
        let config = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect("la configuración OIDC sin redirect es válida");

        let AuthMode::Oidc(settings) = &config.auth else {
            panic!("las tres variables OIDC deben encender la autenticación");
        };

        assert_eq!(
            settings.redirect_url, DEFAULT_OIDC_REDIRECT_URL,
            "sin redirect declarado el retorno tiene que ser el callback local"
        );
        assert!(
            settings.redirect_url.starts_with("http://127.0.0.1:8080/"),
            "el retorno por defecto tiene que ser coherente con el bind local: {}",
            settings.redirect_url
        );
    }

    /// Y un `PODPOT_OIDC_REDIRECT_URL` declarado se respeta tal cual.
    #[test]
    fn el_redirect_url_definido_se_respeta() {
        let config = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_OIDC_REDIRECT_URL", OIDC_REDIRECT_HTTPS),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect("la configuración OIDC con redirect es válida");

        let AuthMode::Oidc(settings) = &config.auth else {
            panic!("las tres variables OIDC deben encender la autenticación");
        };

        assert_eq!(settings.redirect_url, OIDC_REDIRECT_HTTPS);
    }

    /// Escenario «Falta el secreto en modo OIDC»: el arranque falla nombrando
    /// `PODPOT_SECRET`.
    #[test]
    fn sin_podpot_secret_en_modo_oidc_no_arranca() {
        let error = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
        ]))
        .expect_err("en modo oidc el secreto de firma es obligatorio");

        assert_eq!(
            error,
            ConfigError::Missing {
                var: "PODPOT_SECRET"
            },
            "el error tiene que nombrar PODPOT_SECRET: {error}"
        );
        assert!(
            error.to_string().contains("PODPOT_SECRET"),
            "el mensaje tiene que nombrar la variable: {error}"
        );
    }

    /// Y un `PODPOT_SECRET` definido pero vacío tampoco vale: es un error de quien
    /// despliega, y resolverlo en silencio dejaría la sesión firmada con nada.
    #[test]
    fn un_podpot_secret_vacio_en_modo_oidc_no_arranca() {
        let error = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", ""),
        ]))
        .expect_err("un secreto vacío no puede firmar una sesión");

        assert_eq!(
            error,
            ConfigError::Empty {
                var: "PODPOT_SECRET"
            }
        );
    }

    /// Y un `PODPOT_SECRET` **corto** tampoco vale: por debajo de
    /// [`MIN_SECRET_LEN`] bytes la firma de la sesión es fuerza-bruta en minutos,
    /// así que se rechaza al leer la configuración —en el arranque, donde el
    /// operador lo puede arreglar— y no en el primer login, con un `500`.
    #[test]
    fn un_podpot_secret_corto_en_modo_oidc_no_arranca() {
        let corto = "a".repeat(MIN_SECRET_LEN - 1);
        let error = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", &corto),
        ]))
        .expect_err("un secreto corto no puede firmar la sesión");

        assert_eq!(
            error,
            ConfigError::ShortSecret {
                var: "PODPOT_SECRET",
                minimo: MIN_SECRET_LEN
            },
            "el error tiene que nombrar PODPOT_SECRET y el mínimo: {error}"
        );

        let mensaje = error.to_string();

        assert!(
            mensaje.contains("PODPOT_SECRET"),
            "el mensaje tiene que nombrar la variable: {mensaje}"
        );
        assert!(
            !mensaje.contains(&corto),
            "el mensaje no puede publicar el secreto que hay: {mensaje}"
        );
    }

    /// El filo del límite: un secreto de **exactamente** [`MIN_SECRET_LEN`] bytes
    /// arranca. Sin esta prueba, subir el mínimo sin querer —o comparar con `>`
    /// en vez de con `<`— pasaría inadvertido y un despliegue correcto dejaría de
    /// arrancar.
    #[test]
    fn un_podpot_secret_justo_en_el_minimo_arranca() {
        let justo = "a".repeat(MIN_SECRET_LEN);
        let config = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", &justo),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect("un secreto justo en el mínimo tiene que arrancar");

        assert!(
            config.secret.is_some(),
            "el secreto tiene que quedar resuelto en la configuración"
        );
    }

    /// El volcado de arranque publica el modo de autenticación y **ningún**
    /// secreto: ni el del cliente del proveedor ni el de firma de la sesión.
    #[test]
    fn el_volcado_de_arranque_no_publica_ningun_secreto() {
        let config = Config::from_source(fuente(&[
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
        ]))
        .expect("la configuración OIDC es válida");

        let volcado = config.describe();

        assert!(
            volcado.contains("auth_mode=oidc"),
            "el volcado tiene que publicar el modo activo: {volcado}"
        );
        for secreto in [OIDC_CLIENT_SECRET, SECRETO] {
            assert!(
                !volcado.contains(secreto),
                "el volcado no puede publicar ningún secreto: {volcado}"
            );
        }
        assert!(
            volcado.contains("usuarios_permitidos=1"),
            "el volcado tiene que contar la lista permitida: {volcado}"
        );
        assert!(
            !volcado.contains("operador-distinguible@example.test"),
            "el volcado no puede publicar la lista permitida: {volcado}"
        );
    }
    /// Pares de un OIDC completo en loopback, con `extra` mandando: la fuente
    /// se queda con la primera coincidencia, así que `extra` pisa la base.
    fn oidc_completo<'a>(extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        extra
            .iter()
            .copied()
            .chain([
                ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
                ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
                ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
                ("PODPOT_SECRET", SECRETO),
                ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
            ])
            .collect()
    }

    /// Archivos de secreto de prueba: cliente y firma, con salto final.
    fn archivos_de_secreto() -> (tempfile::TempDir, String, String) {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let cliente = dir.path().join("client-secret");
        let firma = dir.path().join("secret");
        std::fs::write(&cliente, format!("{OIDC_CLIENT_SECRET}\n"))
            .expect("el secreto del cliente se escribe");
        std::fs::write(&firma, format!("{SECRETO}\n")).expect("el secreto de firma se escribe");

        (
            dir,
            cliente.to_string_lossy().into_owned(),
            firma.to_string_lossy().into_owned(),
        )
    }

    /// Escenario «Fuera de loopback sin OIDC»: `0.0.0.0`, `::`, LAN y VPN no
    /// arrancan sin autenticación; `127.0.0.2` y `::1` sí, en `disabled`.
    #[test]
    fn fuera_de_loopback_sin_oidc_no_arranca() {
        for bind in [
            "0.0.0.0:8080",
            "[::]:8080",
            "192.168.1.10:8080",
            "100.64.0.1:8080",
        ] {
            let error = Config::from_source(fuente(&[("BIND_ADDRESS", bind)]))
                .expect_err("fuera de loopback sin OIDC no puede arrancar");

            assert!(
                matches!(
                    error,
                    ConfigError::Insegura {
                        var: "BIND_ADDRESS",
                        ..
                    }
                ),
                "se esperaba la cerradura nombrando BIND_ADDRESS para {bind}: {error}"
            );
        }

        for bind in ["127.0.0.2:8080", "[::1]:8080"] {
            let config = Config::from_source(fuente(&[("BIND_ADDRESS", bind)]))
                .expect("loopback sin OIDC es desarrollo local");

            assert!(
                matches!(config.auth, AuthMode::Disabled),
                "en loopback sin OIDC el modo tiene que ser disabled"
            );
        }
    }

    /// Escenario «OIDC sin lista permitida»: también en loopback, encender
    /// OIDC sin lista no significa que entre cualquiera. Con grupos, con
    /// ambas y con duplicados deduplicados sí arranca.
    #[test]
    fn oidc_sin_lista_permitida_no_arranca_ni_en_loopback() {
        let sin_lista: Vec<(&str, &str)> = oidc_completo(&[])
            .into_iter()
            .filter(|(clave, _)| *clave != "PODPOT_ALLOWED_USERS")
            .collect();
        let error = Config::from_source(fuente(&sin_lista))
            .expect_err("OIDC sin lista permitida no puede arrancar");

        assert!(
            matches!(
                error,
                ConfigError::Insegura {
                    var: "PODPOT_ALLOWED_USERS",
                    ..
                }
            ),
            "se esperaba la cerradura nombrando la lista: {error}"
        );

        let error = Config::from_source(fuente(&oidc_completo(&[("PODPOT_ALLOWED_USERS", "")])))
            .expect_err("una lista vacía definida es error, no ausencia");
        assert!(matches!(
            error,
            ConfigError::Empty {
                var: "PODPOT_ALLOWED_USERS"
            }
        ));

        let solo_grupos: Vec<(&str, &str)> =
            oidc_completo(&[("PODPOT_ALLOWED_GROUPS", "operadores")])
                .into_iter()
                .filter(|(clave, _)| *clave != "PODPOT_ALLOWED_USERS")
                .collect();
        Config::from_source(fuente(&solo_grupos))
            .expect("con solo grupos la lista permitida está completa");

        let config = Config::from_source(fuente(&oidc_completo(&[(
            "PODPOT_ALLOWED_GROUPS",
            "operadores, operadores ,lectores",
        )])))
        .expect("con usuarios y grupos la configuración es válida");

        let AuthMode::Oidc(settings) = &config.auth else {
            panic!("OIDC completo tiene que encender la autenticación");
        };
        assert_eq!(
            settings.allowlist.grupos_lista(),
            vec!["operadores".to_owned(), "lectores".to_owned()],
            "los duplicados se deduplican y los espacios se recortan"
        );
    }

    /// Escenario «Lista con comodín o entrada vacía»: error que nombra la
    /// variable sin publicar la lista.
    #[test]
    fn una_lista_permitida_con_comodin_o_vacios_no_arranca() {
        for lista in ["*", "operador-distinguible@example.test,,otro", ","] {
            let error =
                Config::from_source(fuente(&oidc_completo(&[("PODPOT_ALLOWED_USERS", lista)])))
                    .expect_err("una lista con comodín o vacíos no puede arrancar");

            assert!(
                matches!(
                    error,
                    ConfigError::Invalid {
                        var: "PODPOT_ALLOWED_USERS",
                        ..
                    }
                ),
                "se esperaba un error nombrando la lista: {error}"
            );
            assert!(
                !error.to_string().contains("operador-distinguible"),
                "el error no puede publicar la lista: {error}"
            );
        }
    }

    /// Escenario «Cerradura a medias sin OIDC»: lista, hosts, redirect o
    /// secreto sin proveedor no se ignoran en silencio.
    #[test]
    fn una_cerradura_a_medias_sin_oidc_no_arranca() {
        for (var, valor) in [
            ("PODPOT_ALLOWED_USERS", "operador@example.test"),
            ("PODPOT_ALLOWED_GROUPS", "operadores"),
            ("PODPOT_ALLOWED_HOSTS", "podpot.example.test"),
            ("PODPOT_OIDC_REDIRECT_URL", OIDC_REDIRECT_HTTPS),
            ("PODPOT_SECRET", SECRETO),
            ("PODPOT_SECRET_FILE", "/run/secrets/podpot"),
        ] {
            let error = Config::from_source(fuente(&[(var, valor)]))
                .expect_err("una cerradura a medias no puede arrancar");

            assert!(
                error.to_string().contains(var),
                "el error tiene que nombrar {var}: {error}"
            );
            assert!(
                !error.to_string().contains(SECRETO),
                "el error no puede publicar el secreto: {error}"
            );
        }
    }

    /// Escenario «Fuera de loopback con la cerradura completa»: bind abierto,
    /// OIDC con lista, hosts, redirect HTTPS permitido y secretos por
    /// archivo arranca en modo `oidc`.
    #[test]
    fn fuera_de_loopback_con_la_cerradura_completa_arranca() {
        let (_dir, cliente, firma) = archivos_de_secreto();
        let config = Config::from_source(fuente(&[
            ("BIND_ADDRESS", "0.0.0.0:8080"),
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET_FILE", &cliente),
            ("PODPOT_OIDC_REDIRECT_URL", OIDC_REDIRECT_HTTPS),
            ("PODPOT_SECRET_FILE", &firma),
            ("PODPOT_ALLOWED_USERS", "operador-distinguible@example.test"),
            ("PODPOT_ALLOWED_HOSTS", "Podpot.Example.Test"),
        ]))
        .expect("la cerradura completa fuera de loopback tiene que arrancar");

        let AuthMode::Oidc(settings) = &config.auth else {
            panic!("OIDC completo tiene que encender la autenticación");
        };
        assert_eq!(settings.client_secret.expose(), OIDC_CLIENT_SECRET);
        assert_eq!(
            settings.allowed_hosts,
            vec!["podpot.example.test".to_owned()],
            "los hosts se normalizan en minúsculas"
        );
        assert_eq!(
            config.secret.as_ref().map(|secreto| secreto.expose()),
            Some(SECRETO)
        );
        assert!(
            config
                .describe()
                .contains("hosts_permitidos=podpot.example.test"),
            "el volcado tiene que publicar los hosts: {}",
            config.describe()
        );
    }

    /// Escenario «Secreto por entorno fuera de loopback»: ni el del cliente
    /// ni el de firma valen por entorno; y entorno más archivo es conflicto.
    #[test]
    fn un_secreto_por_entorno_fuera_de_loopback_no_arranca() {
        let (_dir, cliente, firma) = archivos_de_secreto();
        let base: Vec<(&str, &str)> = vec![
            ("BIND_ADDRESS", "0.0.0.0:8080"),
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_REDIRECT_URL", OIDC_REDIRECT_HTTPS),
            ("PODPOT_ALLOWED_USERS", "operador@example.test"),
            ("PODPOT_ALLOWED_HOSTS", "podpot.example.test"),
        ];

        let mut pares = base.clone();
        pares.extend([
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_SECRET_FILE", firma.as_str()),
        ]);
        let error = Config::from_source(fuente(&pares))
            .expect_err("el secreto del cliente por entorno no vale fuera de loopback");
        assert!(
            matches!(
                error,
                ConfigError::Insegura {
                    var: "PODPOT_OIDC_CLIENT_SECRET",
                    ..
                }
            ),
            "se esperaba la cerradura nombrando el secreto del cliente: {error}"
        );
        assert!(
            !error.to_string().contains(OIDC_CLIENT_SECRET),
            "el error no puede publicar el secreto: {error}"
        );

        let mut pares = base.clone();
        pares.extend([
            ("PODPOT_OIDC_CLIENT_SECRET_FILE", cliente.as_str()),
            ("PODPOT_SECRET", SECRETO),
        ]);
        let error = Config::from_source(fuente(&pares))
            .expect_err("el secreto de firma por entorno no vale fuera de loopback");
        assert!(
            matches!(
                error,
                ConfigError::Insegura {
                    var: "PODPOT_SECRET",
                    ..
                }
            ),
            "se esperaba la cerradura nombrando el secreto de firma: {error}"
        );

        let mut pares = base;
        pares.extend([
            ("PODPOT_OIDC_CLIENT_SECRET", OIDC_CLIENT_SECRET),
            ("PODPOT_OIDC_CLIENT_SECRET_FILE", cliente.as_str()),
            ("PODPOT_SECRET_FILE", firma.as_str()),
        ]);
        let error = Config::from_source(fuente(&pares))
            .expect_err("entorno y archivo a la vez es conflicto");
        assert!(
            error.to_string().contains("PODPOT_OIDC_CLIENT_SECRET_FILE"),
            "el error tiene que nombrar el conflicto: {error}"
        );
    }

    /// Escenario «Archivo de secreto inválido»: ausente o vacío nombra la
    /// variable `_FILE` sin publicar la ruta; firma corta por archivo nombra
    /// `PODPOT_SECRET_FILE`.
    #[test]
    fn un_archivo_de_secreto_invalido_no_arranca() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let vacio = dir.path().join("vacio");
        std::fs::write(&vacio, "\n").expect("el archivo vacío se escribe");
        let vacio = vacio.to_string_lossy().into_owned();
        let ausente = dir.path().join("no-existe").to_string_lossy().into_owned();

        for ruta in [&ausente, &vacio] {
            let pares: Vec<(&str, &str)> =
                oidc_completo(&[("PODPOT_OIDC_CLIENT_SECRET_FILE", ruta)])
                    .into_iter()
                    .filter(|(clave, _)| *clave != "PODPOT_OIDC_CLIENT_SECRET")
                    .collect();
            let error = Config::from_source(fuente(&pares))
                .expect_err("un archivo de secreto inválido no puede arrancar");

            assert!(
                error.to_string().contains("PODPOT_OIDC_CLIENT_SECRET_FILE"),
                "el error tiene que nombrar la variable _FILE: {error}"
            );
            assert!(
                !error.to_string().contains(ruta.as_str()),
                "el error no puede publicar la ruta: {error}"
            );
        }

        let corto = dir.path().join("corto");
        std::fs::write(&corto, "corto\n").expect("el archivo corto se escribe");
        let corto = corto.to_string_lossy().into_owned();
        let pares: Vec<(&str, &str)> = oidc_completo(&[("PODPOT_SECRET_FILE", &corto)])
            .into_iter()
            .filter(|(clave, _)| *clave != "PODPOT_SECRET")
            .collect();
        let error = Config::from_source(fuente(&pares))
            .expect_err("una firma corta por archivo no puede arrancar");

        assert_eq!(
            error,
            ConfigError::ShortSecret {
                var: "PODPOT_SECRET_FILE",
                minimo: MIN_SECRET_LEN
            }
        );
    }

    /// Escenarios de hosts y redirect fuera de loopback: sin hosts, host
    /// malformado, redirect ausente, HTTP o con host no permitido no
    /// arrancan; con puerto explícito permitido sí.
    #[test]
    fn fuera_de_loopback_hosts_y_redirect_se_exigen() {
        let (_dir, cliente, firma) = archivos_de_secreto();
        let base: Vec<(&str, &str)> = vec![
            ("BIND_ADDRESS", "0.0.0.0:8080"),
            ("PODPOT_OIDC_ISSUER_URL", OIDC_ISSUER),
            ("PODPOT_OIDC_CLIENT_ID", OIDC_CLIENT_ID),
            ("PODPOT_OIDC_CLIENT_SECRET_FILE", cliente.as_str()),
            ("PODPOT_SECRET_FILE", firma.as_str()),
            ("PODPOT_ALLOWED_USERS", "operador@example.test"),
        ];
        let con = |extra: &[(&str, &str)]| {
            let mut pares: Vec<(&str, &str)> = extra.to_vec();
            pares.extend(base.iter().copied());
            Config::from_source(fuente(&pares))
        };

        let error = con(&[("PODPOT_OIDC_REDIRECT_URL", OIDC_REDIRECT_HTTPS)])
            .expect_err("sin hosts permitidos no arranca fuera de loopback");
        assert!(
            error.to_string().contains("PODPOT_ALLOWED_HOSTS"),
            "el error tiene que nombrar los hosts: {error}"
        );

        for host in [
            "https://podpot.example.test",
            "podpot.example.test/ruta",
            "*.example.test",
            "podpot.example.test:0",
            "podpot.example.test:no-es-puerto",
            "usuario@podpot.example.test",
        ] {
            let error = con(&[
                ("PODPOT_OIDC_REDIRECT_URL", OIDC_REDIRECT_HTTPS),
                ("PODPOT_ALLOWED_HOSTS", host),
            ])
            .expect_err("un host permitido malformado no puede arrancar");

            assert!(
                matches!(
                    error,
                    ConfigError::Invalid {
                        var: "PODPOT_ALLOWED_HOSTS",
                        ..
                    }
                ),
                "se esperaba un error nombrando los hosts para {host}: {error}"
            );
        }

        let error = con(&[("PODPOT_ALLOWED_HOSTS", "podpot.example.test")])
            .expect_err("sin redirect no arranca fuera de loopback");
        assert_eq!(
            error,
            ConfigError::Missing {
                var: "PODPOT_OIDC_REDIRECT_URL"
            }
        );

        for redirect in [
            "http://podpot.example.test/api/v1/auth/callback",
            "https://otro.example.test/api/v1/auth/callback",
            "https://podpot.example.test:8443/api/v1/auth/callback",
        ] {
            let error = con(&[
                ("PODPOT_OIDC_REDIRECT_URL", redirect),
                ("PODPOT_ALLOWED_HOSTS", "podpot.example.test"),
            ])
            .expect_err("un redirect inseguro o no permitido no puede arrancar");

            assert!(
                error.to_string().contains("PODPOT_OIDC_REDIRECT_URL"),
                "el error tiene que nombrar el redirect para {redirect}: {error}"
            );
        }

        con(&[
            (
                "PODPOT_OIDC_REDIRECT_URL",
                "https://podpot.example.test:8443/api/v1/auth/callback",
            ),
            ("PODPOT_ALLOWED_HOSTS", "podpot.example.test:8443"),
        ])
        .expect("redirect con puerto explícito permitido tiene que arrancar");
    }

    /// Escenarios de URL: issuer HTTP no loopback, con credenciales o con
    /// fragmento no arranca; issuer HTTP loopback y redirect HTTP loopback
    /// en bind loopback son el desarrollo local.
    #[test]
    fn issuer_y_redirect_se_validan_como_url() {
        for issuer in [
            "http://idp.example.test/realms/podpot",
            "https://usuario:clave@idp.example.test/realms/podpot",
            "https://idp.example.test/realms/podpot#fragmento",
            "idp.example.test/realms/podpot",
        ] {
            let error = Config::from_source(fuente(&oidc_completo(&[(
                "PODPOT_OIDC_ISSUER_URL",
                issuer,
            )])))
            .expect_err("un issuer inseguro o malformado no puede arrancar");

            assert!(
                error.to_string().contains("PODPOT_OIDC_ISSUER_URL"),
                "el error tiene que nombrar el issuer para {issuer}: {error}"
            );
            assert!(
                !error.to_string().contains("clave"),
                "el error no puede publicar credenciales: {error}"
            );
        }

        Config::from_source(fuente(&oidc_completo(&[(
            "PODPOT_OIDC_ISSUER_URL",
            "http://127.0.0.1:1",
        )])))
        .expect("un issuer HTTP loopback es el proveedor de prueba");

        let error = Config::from_source(fuente(&oidc_completo(&[(
            "PODPOT_OIDC_REDIRECT_URL",
            "http://podpot.example.test/api/v1/auth/callback",
        )])))
        .expect_err("un redirect HTTP no loopback no puede arrancar ni en loopback");
        assert!(
            error.to_string().contains("PODPOT_OIDC_REDIRECT_URL"),
            "el error tiene que nombrar el redirect: {error}"
        );
    }

    /// La lista permitida: `sub` exacto, email solo verificado y grupo exacto.
    #[test]
    fn la_lista_permitida_coincide_por_sub_email_verificado_o_grupo() {
        let lista = Allowlist::nueva(
            vec!["sub-1".to_owned(), "Operadora@Example.test".to_owned()],
            vec!["operadores".to_owned()],
        );

        assert!(lista.permite("sub-1", "", false, &[]), "por sub exacto");
        assert!(
            lista.permite("otro", "operadora@example.test", true, &[]),
            "por email verificado, sin distinguir mayúsculas"
        );
        assert!(
            !lista.permite("otro", "operadora@example.test", false, &[]),
            "email sin verificar no autoriza"
        );
        assert!(
            lista.permite("otro", "", false, &["operadores".to_owned()]),
            "por grupo"
        );
        assert!(
            !lista.permite("otro", "", false, &["Operadores".to_owned()]),
            "los grupos son exactos, con mayúsculas"
        );
        assert!(
            !lista.permite("SUB-1", "", false, &[]),
            "el sub es exacto, con mayúsculas"
        );
        assert!(
            !lista.permite("otro", "", true, &[]),
            "sin sub, email ni grupo no entra"
        );
    }
}

//! El inventario de Podman: la capa de realidad del modelo.
//!
//! Podpot gobierna lo declarado en archivos, pero la realidad de si el
//! contenedor o el recurso existe la dice Podman. Este módulo lista
//! contenedores, volúmenes, redes e imágenes por la API compat, por el
//! mismo socket que ya usan los registros. El inventario es de solo
//! lectura, el borrado de objeto real vive en un puerto separado
//! —[`BorradorPodman`]— y la descarga de imágenes de registro en
//! otro —[`DescargadorPodman`]— y reetiquetar una imagen en
//! otro —[`ReetiquetadorPodman`]—, para no convertir la foto en
//! un cliente que todo lo puede. El consumo vive en otro puerto
//! —[`MedidorPodman`]— y la terminal en otro
//! —[`TerminalPodman`]—: cada capacidad que muta o entra en un
//! contenedor tiene su puerta, y la foto no gana poderes por
//! compartir socket.
//!
//! La capa es degradable por contrato: si el socket no responde, el
//! error viaja como dato para que el modelo se sirva con la capa
//! marcada, no como un 500 que tumbe el panel entero porque Podman
//! esté parado.

pub mod cliente;

/// La terminal real sobre exec de la API compat.
pub mod terminal;

/// El doble de inventario: solo en pruebas, como el de registros.
#[cfg(test)]
pub mod fake;

use std::collections::BTreeMap;
use std::fmt;

use async_trait::async_trait;
use thiserror::Error;

/// Un contenedor real del inventario.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContenedorReal {
    /// Identificador completo o el que informe la API.
    pub id: String,
    /// Nombre sin la barra inicial que pone la API compat.
    pub nombre: String,
    /// Estado tal como lo informa Podman (`running`, `exited`, …).
    pub estado: String,
    /// Imagen declarada en el contenedor, si la API la da.
    pub imagen: Option<String>,
    /// Identificador de la imagen en uso, si la API lo da.
    pub imagen_id: Option<String>,
    /// Etiquetas del contenedor, incluida `PODMAN_SYSTEMD_UNIT`.
    pub etiquetas: BTreeMap<String, String>,
    /// Fecha de creación en milisegundos, si la API la da.
    pub creado_en_ms: Option<i64>,
    /// Volúmenes nombrados que usa, según el listado.
    pub volumenes_usados: Vec<String>,
    /// Redes que usa, según el listado.
    pub redes_usadas: Vec<String>,
    /// Si montajes y redes vinieron utilizables: sin eso,
    /// la limpieza no puede afirmar que algo es huérfano.
    pub uso_conocido: bool,
    /// Si es contenedor infra o de pod conocido.
    pub es_infra: bool,
}

/// Un volumen real del inventario.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VolumenReal {
    /// Nombre real del volumen: es su identidad en Podman.
    pub nombre: String,
    /// Driver, si la API lo da.
    pub driver: Option<String>,
    /// Etiquetas del volumen.
    pub etiquetas: BTreeMap<String, String>,
    /// Fecha de creación en milisegundos, si la API la da.
    pub creado_en_ms: Option<i64>,
    /// Tamaño solo si el listado lo da sin recorrerlo.
    pub tamano_bytes: Option<u64>,
}

/// Una red real del inventario.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RedReal {
    /// Identificador de la red, si la API lo da.
    pub id: Option<String>,
    /// Nombre real de la red.
    pub nombre: String,
    /// Driver, si la API lo da.
    pub driver: Option<String>,
    /// Etiquetas de la red.
    pub etiquetas: BTreeMap<String, String>,
    /// Fecha de creación en milisegundos, si la API la da.
    pub creado_en_ms: Option<i64>,
    /// Contenedores conectados, si el listado los da.
    pub contenedores: Vec<String>,
    /// Si la red es interna, si la API lo da.
    pub interna: bool,
}

/// Una imagen real del inventario.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImagenReal {
    /// Identificador de la imagen.
    pub id: String,
    /// Etiquetas `repo:tag` conocidas, sin `<none>:<none>`.
    pub etiquetas_repo: Vec<String>,
    /// Digests `repo@sha256:…` conocidos.
    pub digests: Vec<String>,
    /// Imagen padre, si la API la da.
    pub padre_id: Option<String>,
    /// Fecha de creación en milisegundos, si la API la da.
    pub creado_en_ms: Option<i64>,
    /// Tamaño atribuido por la API, estimado al borrar.
    pub tamano_bytes: Option<u64>,
    /// Tamaño virtual atribuido por la API, si lo da.
    pub tamano_virtual_bytes: Option<u64>,
    /// Tamaño compartido atribuido por la API, si lo da.
    pub tamano_compartido_bytes: Option<u64>,
    /// Etiquetas de la imagen.
    pub etiquetas: BTreeMap<String, String>,
    /// Contenedores que la usan según la API, si lo da.
    pub contenedores: Option<i64>,
    /// Si la API la marca *dangling*, si lo da.
    pub dangling: Option<bool>,
    /// Si la API la marca de solo lectura.
    pub solo_lectura: bool,
}

/// La foto completa del inventario en un instante.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventario {
    /// Contenedores, también parados.
    pub contenedores: Vec<ContenedorReal>,
    /// Volúmenes.
    pub volumenes: Vec<VolumenReal>,
    /// Redes.
    pub redes: Vec<RedReal>,
    /// Imágenes.
    pub imagenes: Vec<ImagenReal>,
}

/// Por qué no se pudo leer el inventario.
///
/// El texto puede llevar la ruta del socket o la causa de la
/// biblioteca: es para el registro, no para el cliente. El modelo
/// publica una explicación llana sin esos detalles.
#[derive(Debug, Error)]
pub enum PodmanError {
    /// No se pudo hablar con el socket, o no contestó en plazo.
    #[error("no se pudo hablar con la API de Podman por `{socket}`: {causa}")]
    Socket {
        /// La ruta del socket con el que se intentó hablar.
        socket: String,
        /// La causa, tal como la informó la biblioteca.
        #[source]
        causa: Box<dyn std::error::Error + Send + Sync>,
    },
    /// La API contestó algo que no se puede usar.
    #[error("la API de Podman contestó algo que no se puede usar: {causa}")]
    Respuesta {
        /// La causa: estado no de éxito, cuerpo ilegible o demasiado
        /// grande.
        #[source]
        causa: Box<dyn std::error::Error + Send + Sync>,
    },
    /// Podman rechazó la operación: borrar lo que algo usa, o
    /// descargar lo que el registro niega.
    ///
    /// El mensaje es el de Podman recortado, publicable: nombra el
    /// objeto y quién lo retiene, que es justo lo que el parcial por
    /// capas tiene que enseñar. Nunca se reintenta forzando.
    #[error("{mensaje}")]
    Rechazado {
        /// Por qué se negó Podman, en su propio texto recortado.
        mensaje: String,
    },
}

/// La clase de objeto real que el borrado puede retirar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaseObjeto {
    /// Un contenedor parado, sin sus volúmenes.
    Contenedor,
    /// Un volumen, con sus datos.
    Volumen,
    /// Una red.
    Red,
    /// Una imagen.
    Imagen,
}

impl ClaseObjeto {
    /// La clase como texto estable para la API y el registro.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Contenedor => "container",
            Self::Volumen => "volume",
            Self::Red => "network",
            Self::Imagen => "image",
        }
    }
}

/// El desenlace de borrar un objeto real.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjetoBorrado {
    /// Podman lo borró ahora.
    Borrado,
    /// Ya no existía: el estado pedido ya era ese, no es parcial.
    YaAusente,
}

/// El puerto de borrado de objeto real, separado del inventario.
///
/// Solo sabe borrar contenedor parado, volumen, red e imagen por
/// el nombre o id que el modelo o la limpieza resolvieron, sin
/// borrado forzado y sin volúmenes colgando del contenedor: si
/// algo usa el objeto, Podman se niega y el error se enseña tal
/// cual.
#[async_trait]
pub trait BorradorPodman: Send + Sync + fmt::Debug {
    /// Borra el objeto real, o dice por qué Podman se negó.
    async fn borrar_objeto(
        &self,
        clase: ClaseObjeto,
        nombre_o_id: &str,
    ) -> Result<ObjetoBorrado, PodmanError>;
}

/// El puerto de descarga de imágenes de registro, separado del
/// inventario y del borrador.
///
/// Solo sabe descargar la imagen declarada que Update le pide, por
/// la API de Podman y sin credenciales del Quadlet: un `AuthFile=`
/// declarado no viaja por aquí y Update lo bloquea antes con su
/// motivo. El progreso viaja como líneas acotadas por el canal, para
/// que el trabajo lo mezcle en su salida sin retener el flujo entero.
#[async_trait]
pub trait DescargadorPodman: Send + Sync + fmt::Debug {
    /// Descarga la imagen, contando el progreso por el canal.
    async fn descargar(
        &self,
        imagen: &str,
        salida: tokio::sync::mpsc::Sender<String>,
    ) -> Result<(), PodmanError>;
}

/// El puerto de reetiquetado de imágenes, separado del
/// inventario, del borrador y del descargador.
///
/// Solo sabe poner una referencia declarada sobre una imagen
/// que el modelo y el estado ya resolvieron por identificador:
/// es el mecanismo de la vuelta atrás manual y del descarte, sin
/// editar el Quadlet. No descarga, no borra y no acepta destinos
/// que vengan del cliente sin resolver.
#[async_trait]
pub trait ReetiquetadorPodman: Send + Sync + fmt::Debug {
    /// Reetiqueta la imagen `imagen_id` como `referencia`.
    async fn reetiquetar(&self, imagen_id: &str, referencia: &str) -> Result<(), PodmanError>;
}

/// Inspección acotada de un contenedor observado: solo
/// lo que la vuelta automática necesita juzgar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InspeccionContenedor {
    /// Identificador del contenedor.
    pub container_id: String,
    /// Identificador de la imagen en uso, si se lee.
    pub image_id: Option<String>,
    /// Estado del contenedor, si se lee.
    pub estado: Option<String>,
    /// Contador de reinicios, si la API lo da.
    pub restart_count: Option<i64>,
    /// Salud: `healthy`, `unhealthy`, `starting` o ausente.
    pub health_status: Option<String>,
    /// Periodo de arranque del healthcheck, en ms.
    pub health_start_period_ms: Option<i64>,
    /// Arranque del contenedor, en ms desde la época.
    pub started_at_ms: Option<i64>,
}

/// El puerto de inspección acotada, separado del inventario.
///
/// Solo sabe inspeccionar el contenedor que la vigilancia
/// resolvió desde el modelo: ni listar, ni mutar, ni entrar.
/// Fuera de ventana nadie lo llama.
#[async_trait]
pub trait InspectorPodman: Send + Sync + fmt::Debug {
    /// La inspección del contenedor, o por qué no se leyó.
    async fn inspeccionar(&self, contenedor: &str) -> Result<InspeccionContenedor, PodmanError>;
}

/// Una muestra cruda de consumo de un contenedor.
///
/// Contadores y no porcentaje: el porcentaje es delta entre
/// muestras y quien guarda la anterior es el colector. La
/// muestra previa que la respuesta puede traer viaja también,
/// para que la primera cifra salga entera cuando la API la da
/// utilizable; si no, la primera CPU queda pendiente y se dice.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MuestraCruda {
    /// CPU total del contenedor, en nanosegundos acumulados.
    pub cpu_total_ns: u64,
    /// CPU total del sistema, en nanosegundos, si la API la da.
    pub cpu_sistema_ns: Option<u64>,
    /// Núcleos en línea, si la API los da y no son cero.
    pub nucleos: Option<u32>,
    /// CPU total del contenedor en la muestra previa de la
    /// respuesta, si vino utilizable.
    pub cpu_previa_ns: Option<u64>,
    /// CPU del sistema en la muestra previa de la respuesta.
    pub cpu_sistema_previa_ns: Option<u64>,
    /// Memoria en uso en bytes, sin caché inactiva cuando la
    /// respuesta la trae.
    pub memoria_bytes: Option<u64>,
    /// Límite de memoria en bytes, si la API lo da y es mayor
    /// que cero.
    pub memoria_limite_bytes: Option<u64>,
}

/// El puerto de medición de consumo, separado del inventario,
/// del borrador y del descargador.
///
/// Solo sabe pedir las estadísticas de un contenedor en marcha
/// por la API compat, una petición acotada por muestra y sin
/// flujo continuo: el ritmo, la ventana y el dormir cuando
/// nadie mira viven en el colector, no aquí. El socket no se
/// expone fuera de la máquina y el error no publica su ruta al
/// cliente.
#[async_trait]
pub trait MedidorPodman: Send + Sync + fmt::Debug {
    /// La muestra cruda del contenedor, o por qué no se pudo
    /// medir ese contenedor en este ciclo.
    async fn medir(&self, contenedor: &str) -> Result<MuestraCruda, PodmanError>;
}

/// El tamaño de una terminal: columnas y filas de la tty.
///
/// Con cotas dichas: una tty de una columna no es una
/// terminal y una de diez mil es un abuso contra el
/// contenedor. Quien pide fuera de cota se rechaza antes
/// de abrir, y el redimensionado fuera de cota se ignora
/// sin matar la sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TamanoTerminal {
    /// Columnas de la tty.
    pub columnas: u16,
    /// Filas de la tty.
    pub filas: u16,
}

impl TamanoTerminal {
    /// Columnas mínimas y máximas admitidas.
    pub const COLUMNAS: std::ops::RangeInclusive<u16> = 2..=500;
    /// Filas mínimas y máximas admitidas.
    pub const FILAS: std::ops::RangeInclusive<u16> = 1..=300;

    /// Un tamaño dentro de cota, o `None` si se sale.
    pub fn nuevo(columnas: u16, filas: u16) -> Option<Self> {
        (Self::COLUMNAS.contains(&columnas) && Self::FILAS.contains(&filas))
            .then_some(Self { columnas, filas })
    }
}

impl Default for TamanoTerminal {
    /// El defecto dicho cuando quien abre no declara
    /// tamaño: 80 por 24, el de toda la vida, corregido
    /// por el primer redimensionado del panel.
    fn default() -> Self {
        Self {
            columnas: 80,
            filas: 24,
        }
    }
}

/// Por qué no se pudo abrir una terminal.
///
/// Cada variante tiene su traducción HTTP estable y
/// ninguna lleva la ruta del socket, credenciales ni
/// contenido: el motivo se explica sin publicar el
/// despliegue.
#[derive(Debug, Error)]
pub enum ErrorTerminal {
    /// Ninguna shell de la lista existe en el contenedor.
    #[error("el contenedor no tiene ninguna shell de la lista")]
    SinShell,
    /// El contenedor dejó de correr entre el modelo y el
    /// exec, o Podman dice que no corre.
    #[error("el contenedor no está en marcha")]
    ContenedorParado,
    /// El socket no contesta o la API contestó algo que
    /// no se puede usar. El texto es para el registro.
    #[error("la terminal no está disponible: {0}")]
    NoDisponible(String),
}

/// Una sesión de terminal abierta dentro de un contenedor.
///
/// La salida llega en trozos tal cual salen de la tty y
/// la entrada va tal cual entra: ni retención más allá
/// del puente ni registro de lo tecleado o de la salida.
/// Soltar la sesión sin cerrarla también la mata: una
/// shell huérfana esperando entrada es justo lo que los
/// límites quieren evitar.
#[async_trait]
pub trait SesionTerminal: Send + fmt::Debug {
    /// La shell con la que se abrió, de la lista fija.
    fn shell(&self) -> &str;

    /// Manda entrada a la tty.
    async fn enviar(&mut self, datos: &[u8]) -> Result<(), ErrorTerminal>;

    /// Recibe el siguiente trozo de salida, o `None`
    /// cuando la tty termina —la shell salió o el
    /// contenedor se paró—.
    async fn recibir(&mut self) -> Option<Vec<u8>>;

    /// Redimensiona la tty. Un fallo no mata la sesión:
    /// quien llama decide si lo dice o sigue.
    async fn redimensionar(&mut self, tamano: TamanoTerminal) -> Result<(), ErrorTerminal>;

    /// Cierra la sesión y mata la shell si sigue viva.
    async fn cerrar(&mut self);
}

/// El puerto de terminal, separado del inventario, del
/// borrador, del descargador y del medidor.
///
/// Solo sabe abrir una sesión dentro del contenedor que
/// el modelo resolvió, probando la shell en orden fijo
/// antes de abrir. Nada de terminal en el anfitrión: el
/// contenedor entra por identificador resuelto, nunca
/// por un nombre que llegó de fuera.
#[async_trait]
pub trait TerminalPodman: Send + Sync + fmt::Debug {
    /// Comprueba qué shell abriría, sin abrir sesión:
    /// la misma sonda en orden fijo que la apertura, para
    /// diagnosticar un rechazo sin crear exec de sesión.
    async fn comprobar_shell(&self, contenedor: &str) -> Result<String, ErrorTerminal>;

    /// Abre la sesión, o dice por qué no: sin shell,
    /// contenedor parado o terminal no disponible.
    async fn abrir(
        &self,
        contenedor: &str,
        tamano: TamanoTerminal,
    ) -> Result<Box<dyn SesionTerminal>, ErrorTerminal>;
}

/// El puerto del inventario: lo único que el modelo conoce de Podman.
///
/// Trait y no tipo concreto por la misma razón que el cliente de
/// systemd: las pruebas inyectan el doble y ninguna depende de que la
/// máquina que compila tenga un Podman en pie.
#[async_trait]
pub trait FuenteInventario: Send + Sync + fmt::Debug {
    /// La foto completa del inventario, o el error que la impide.
    async fn inventario(&self) -> Result<Inventario, PodmanError>;

    /// La versión del servidor Podman, si se puede leer.
    ///
    /// Para contrastarla con la del generador montado: un
    /// generador de otra versión juzgando se dice. Sin
    /// lectura es desconocida y no tumba nada.
    async fn version(&self) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::fake::FakeInventario;
    use super::{ContenedorReal, FuenteInventario, Inventario};

    /// El puerto vale como objeto y el doble entrega lo que se le dio.
    #[tokio::test]
    async fn el_doble_entrega_su_inventario() {
        let fuente: Arc<dyn FuenteInventario> = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![ContenedorReal {
                id: "abc".to_owned(),
                nombre: "web".to_owned(),
                estado: "running".to_owned(),
                ..ContenedorReal::default()
            }],
            ..Inventario::default()
        }));

        let inventario = fuente.inventario().await.expect("el doble no falla");

        assert_eq!(inventario.contenedores.len(), 1);
        assert_eq!(inventario.contenedores[0].nombre, "web");
    }

    /// El doble caído finge la capa degradada sin socket de verdad.
    #[tokio::test]
    async fn el_doble_caido_falla_como_socket() {
        let fuente = FakeInventario::caido();

        assert!(fuente.inventario().await.is_err());
    }
}

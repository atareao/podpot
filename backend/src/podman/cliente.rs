//! El cliente de inventario de la API de Podman, por su socket unix.
//!
//! Reutiliza el patrón del cliente de registros —`hyper` sobre
//! `hyperlocal`, API compat, plazo por petición— porque es el camino
//! ya probado contra el socket del usuario. Son cuatro listados
//! cortos; arrastrar un cliente entero de Docker no estaría
//! justificado, y compartir el cliente de registros mezclaría dos
//! puertos con ciclos de vida distintos: los logs siguen un stream,
//! el inventario pide una foto y termina.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use async_trait::async_trait;
use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper::body::Bytes;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use hyperlocal::{UnixConnector, Uri};
use serde::Deserialize;

use super::{
    BorradorPodman, ClaseObjeto, ContenedorReal, DescargadorPodman, FuenteInventario, ImagenReal,
    Inventario, ObjetoBorrado, PodmanError, RedReal, VolumenReal,
};

/// La versión de la API compat con la que se habla, la misma que usa
/// el cliente de registros.
const VERSION: &str = "/v1.40";

/// El plazo de una petición de listado.
///
/// Sin plazo, un Podman que acepta y no contesta dejaría la
/// instantánea colgada; cinco segundos sobran para listar en una
/// máquina sana.
const PLAZO_DE_PETICION: Duration = Duration::from_secs(5);

/// El cuerpo máximo de un listado que se acepta leer.
///
/// Un inventario de un usuario cabe de sobra; el límite es la valla
/// contra una respuesta que creciera sin fin y se comiera la memoria
/// del proceso, como manda la especificación de límites duros.
const CUERPO_MAXIMO: usize = 16 * 1024 * 1024;

/// El plazo entero de una descarga de imagen.
///
/// Descargar puede tardar lo que tarde el registro y la red; una
/// hora, como construir, y vencido el plazo el servicio se dice
/// fallido sin reiniciar. No es plazo de inactividad: un registro
/// que gotea progreso sin terminar tampoco cuelga el trabajo.
const PLAZO_DE_DESCARGA: Duration = Duration::from_secs(60 * 60);

/// Cuántas líneas de progreso de una descarga se publican.
///
/// El flujo de pull repite estados por capa; publicarlas todas
/// llenaría la salida retenida del trabajo. Se publica cada estado
/// nuevo hasta este tope y el resto se consume en silencio: el
/// desenlace se dice igual al terminar.
const LINEAS_DE_PROGRESO: usize = 200;

/// El nombre del cliente sobre el socket.
type ClienteUnix = Client<UnixConnector, Full<Bytes>>;

/// La fuente de inventario real: la que habla con Podman.
pub struct PodmanInventario {
    /// La ruta del socket de la API.
    socket: PathBuf,
    /// Cuánto se espera una petición antes de darla por perdida.
    plazo: Duration,
    /// El cliente HTTP sobre el socket, con su pool de conexiones.
    cliente: ClienteUnix,
}

impl fmt::Debug for PodmanInventario {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formateador
            .debug_struct("PodmanInventario")
            .field("socket", &self.socket)
            .finish_non_exhaustive()
    }
}

impl PodmanInventario {
    /// Una fuente que lee del socket indicado.
    pub fn new(socket: PathBuf) -> Self {
        Self::construir(socket, PLAZO_DE_PETICION)
    }

    /// El constructor con el plazo explícito, para las pruebas.
    #[cfg(test)]
    fn con_plazo(socket: PathBuf, plazo: Duration) -> Self {
        Self::construir(socket, plazo)
    }

    /// El constructor de verdad.
    fn construir(socket: PathBuf, plazo: Duration) -> Self {
        Self {
            socket,
            plazo,
            cliente: Client::builder(TokioExecutor::new()).build(UnixConnector),
        }
    }

    /// La ruta del socket del que lee.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Un `GET` con el cuerpo entero, acotado y con plazo.
    async fn obtener_entero(&self, ruta: &str) -> Result<Bytes, PodmanError> {
        let uri = Uri::new(&self.socket, ruta);
        let peticion = Request::get(uri)
            .body(Full::new(Bytes::new()))
            .map_err(|causa| self.fallo_de_socket(causa))?;

        let respuesta = tokio::time::timeout(self.plazo, self.cliente.request(peticion))
            .await
            .map_err(|_| self.fallo_de_plazo(ruta))?
            .map_err(|causa| self.fallo_de_socket(causa))?;

        let estado = respuesta.status();
        if !estado.is_success() {
            return Err(PodmanError::Respuesta {
                causa: Box::new(std::io::Error::other(format!(
                    "la API de Podman contestó `{estado}` a `{ruta}`"
                ))),
            });
        }

        let mut cuerpo = respuesta.into_body();
        let mut bytes = Vec::new();

        loop {
            let cuadro = tokio::time::timeout(self.plazo, cuerpo.frame())
                .await
                .map_err(|_| self.fallo_de_plazo(ruta))?;

            let Some(cuadro) = cuadro else {
                break;
            };

            let cuadro = cuadro.map_err(|causa| PodmanError::Respuesta {
                causa: Box::new(causa),
            })?;

            if let Some(datos) = cuadro.data_ref() {
                if bytes.len() + datos.len() > CUERPO_MAXIMO {
                    return Err(PodmanError::Respuesta {
                        causa: Box::new(std::io::Error::other(format!(
                            "el listado `{ruta}` supera el cuerpo máximo aceptado"
                        ))),
                    });
                }
                bytes.extend_from_slice(datos);
            }
        }

        Ok(Bytes::from(bytes))
    }

    /// Un listado deserializado, o el error de la capa.
    async fn listar<T: serde::de::DeserializeOwned>(&self, ruta: &str) -> Result<T, PodmanError> {
        let cuerpo = self.obtener_entero(ruta).await?;

        serde_json::from_slice(&cuerpo).map_err(|causa| PodmanError::Respuesta {
            causa: Box::new(causa),
        })
    }

    /// Un fallo de transporte, con el socket que se intentó.
    fn fallo_de_socket(
        &self,
        causa: impl std::error::Error + Send + Sync + 'static,
    ) -> PodmanError {
        PodmanError::Socket {
            socket: self.socket.display().to_string(),
            causa: Box::new(causa),
        }
    }

    /// Un vencimiento del plazo: desde fuera, un Podman que no
    /// contesta es un Podman que no está.
    fn fallo_de_plazo(&self, ruta: &str) -> PodmanError {
        PodmanError::Socket {
            socket: self.socket.display().to_string(),
            causa: Box::new(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "la API de Podman no contestó a `{ruta}` en {:?}",
                    self.plazo
                ),
            )),
        }
    }
}

/// El borrador de objeto real: cliente propio sobre el mismo socket.
///
/// Separado del inventario por contrato —la foto no muta nada— aunque
/// comparta socket, versión de API y plazo. Sin borrado forzado: los
/// parámetros que Podman ofrece para forzar no se mandan nunca.
pub struct PodmanBorrado {
    /// La ruta del socket de la API.
    socket: PathBuf,
    /// Cuánto se espera la petición antes de darla por perdida.
    plazo: Duration,
    /// El cliente HTTP sobre el socket.
    cliente: ClienteUnix,
}

impl fmt::Debug for PodmanBorrado {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formateador
            .debug_struct("PodmanBorrado")
            .field("socket", &self.socket)
            .finish_non_exhaustive()
    }
}

impl PodmanBorrado {
    /// Un borrador que habla con el socket indicado.
    pub fn new(socket: PathBuf) -> Self {
        Self {
            socket,
            plazo: PLAZO_DE_PETICION,
            cliente: Client::builder(TokioExecutor::new()).build(UnixConnector),
        }
    }

    /// La ruta del socket con el que habla.
    pub fn socket(&self) -> &Path {
        &self.socket
    }
}

/// Un segmento de ruta escapado: el nombre de una imagen lleva barras
/// y dos puntos que no pueden viajar crudos en la ruta.
fn segmento_escapado(valor: &str) -> String {
    let mut escapado = String::with_capacity(valor.len());
    for byte in valor.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                escapado.push(byte as char);
            }
            _ => escapado.push_str(&format!("%{byte:02X}")),
        }
    }
    escapado
}

/// El mensaje de un rechazo de Podman, recortado y publicable.
///
/// La API contesta `{message}` o `{cause}`; sin ninguno, un texto
/// llano con el estado. Se recorta a 500 caracteres: el parcial tiene
/// que nombrar quién retiene el objeto, no volcar una novela.
fn mensaje_de_rechazo(estado: hyper::StatusCode, cuerpo: &[u8]) -> String {
    #[derive(Deserialize)]
    struct Rechazo {
        #[serde(default)]
        message: Option<String>,
        #[serde(default)]
        cause: Option<String>,
    }

    let texto = serde_json::from_slice::<Rechazo>(cuerpo)
        .ok()
        .and_then(|rechazo| rechazo.message.or(rechazo.cause))
        .filter(|mensaje| !mensaje.trim().is_empty())
        .unwrap_or_else(|| format!("Podman rechazó la operación ({estado})"));
    texto.chars().take(500).collect()
}

#[async_trait]
impl BorradorPodman for PodmanBorrado {
    async fn borrar_objeto(
        &self,
        clase: ClaseObjeto,
        nombre_o_id: &str,
    ) -> Result<ObjetoBorrado, PodmanError> {
        let coleccion = match clase {
            ClaseObjeto::Volumen => "volumes",
            ClaseObjeto::Red => "networks",
            ClaseObjeto::Imagen => "images",
        };
        let ruta = format!("{VERSION}/{coleccion}/{}", segmento_escapado(nombre_o_id));
        let uri = Uri::new(&self.socket, &ruta);
        let peticion = Request::delete(uri)
            .body(Full::new(Bytes::new()))
            .map_err(|causa| PodmanError::Socket {
                socket: self.socket.display().to_string(),
                causa: Box::new(causa),
            })?;

        let respuesta = tokio::time::timeout(self.plazo, self.cliente.request(peticion))
            .await
            .map_err(|_| PodmanError::Socket {
                socket: self.socket.display().to_string(),
                causa: Box::new(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    format!(
                        "la API de Podman no contestó a `{ruta}` en {:?}",
                        self.plazo
                    ),
                )),
            })?
            .map_err(|causa| PodmanError::Socket {
                socket: self.socket.display().to_string(),
                causa: Box::new(causa),
            })?;

        let estado = respuesta.status();
        let cuerpo = tokio::time::timeout(self.plazo, respuesta.into_body().collect())
            .await
            .map_err(|_| PodmanError::Socket {
                socket: self.socket.display().to_string(),
                causa: Box::new(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    format!("la API de Podman no terminó de contestar a `{ruta}`"),
                )),
            })?
            .map(|recogido| recogido.to_bytes())
            .unwrap_or_default();

        if estado.is_success() {
            return Ok(ObjetoBorrado::Borrado);
        }
        if estado == hyper::StatusCode::NOT_FOUND {
            return Ok(ObjetoBorrado::YaAusente);
        }
        if estado.is_client_error() {
            return Err(PodmanError::Rechazado {
                mensaje: mensaje_de_rechazo(estado, &cuerpo),
            });
        }
        Err(PodmanError::Respuesta {
            causa: Box::new(std::io::Error::other(format!(
                "la API de Podman contestó `{estado}` a `{ruta}`"
            ))),
        })
    }
}

/// El descargador de imágenes de registro: cliente propio sobre el
/// mismo socket.
///
/// Separado del inventario y del borrador por contrato —la foto no
/// muta nada y descargar no borra nada— aunque comparta socket y
/// versión de API. Sin credenciales: el `AuthFile=` del Quadlet no
/// viaja por aquí y Update bloquea ese servicio antes de pedir.
pub struct PodmanDescarga {
    /// La ruta del socket de la API.
    socket: PathBuf,
    /// Cuánto puede durar la descarga entera.
    plazo: Duration,
    /// El cliente HTTP sobre el socket.
    cliente: ClienteUnix,
}

impl fmt::Debug for PodmanDescarga {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formateador
            .debug_struct("PodmanDescarga")
            .field("socket", &self.socket)
            .finish_non_exhaustive()
    }
}

impl PodmanDescarga {
    /// Un descargador que habla con el socket indicado.
    pub fn new(socket: PathBuf) -> Self {
        Self::construir(socket, PLAZO_DE_DESCARGA)
    }

    /// El constructor de verdad.
    fn construir(socket: PathBuf, plazo: Duration) -> Self {
        Self {
            socket,
            plazo,
            cliente: Client::builder(TokioExecutor::new()).build(UnixConnector),
        }
    }

    /// La ruta del socket con el que habla.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Un fallo de transporte, con el socket que se intentó.
    fn fallo_de_socket(
        &self,
        causa: impl std::error::Error + Send + Sync + 'static,
    ) -> PodmanError {
        PodmanError::Socket {
            socket: self.socket.display().to_string(),
            causa: Box::new(causa),
        }
    }

    /// El plazo entero vencido: la descarga no terminó a tiempo.
    fn fallo_de_plazo(&self, imagen: &str) -> PodmanError {
        PodmanError::Rechazado {
            mensaje: format!(
                "la descarga de {imagen} no terminó en {:?}: no se reinicia nada con una imagen a medias",
                self.plazo
            ),
        }
    }
}

/// Parte una referencia en nombre y etiqueta para la API compat.
///
/// La API pide `fromImage` y `tag` por separado. Con digest fijado
/// viaja la referencia entera sin etiqueta; sin etiqueta declarada
/// se pide `latest`, que es lo que el nombre pelado significa.
fn partir_referencia(imagen: &str) -> (String, Option<String>) {
    let imagen = imagen.trim();
    if imagen.contains('@') {
        return (imagen.to_owned(), None);
    }
    let tras_barra = imagen.rsplit('/').next().unwrap_or(imagen);
    if let Some((_, etiqueta)) = tras_barra.rsplit_once(':')
        && !etiqueta.is_empty()
    {
        let nombre = &imagen[..imagen.len() - etiqueta.len() - 1];
        return (nombre.to_owned(), Some(etiqueta.to_owned()));
    }
    (imagen.to_owned(), Some("latest".to_owned()))
}

/// Una línea del flujo de progreso de la API compat.
#[derive(Debug, Default, Deserialize)]
struct LineaDeDescarga {
    /// Estado en curso, si la línea lo trae.
    #[serde(default)]
    status: Option<String>,
    /// Capa a la que se refiere el estado, si la trae.
    #[serde(default)]
    id: Option<String>,
    /// Error en texto, cuando el flujo lo trae así.
    #[serde(default)]
    error: Option<String>,
    /// Error estructurado, cuando el flujo lo trae así.
    #[serde(rename = "errorDetail", default)]
    error_detail: Option<DetalleDeError>,
}

/// El detalle de un error del flujo de descarga.
#[derive(Debug, Default, Deserialize)]
struct DetalleDeError {
    /// El mensaje de Podman o del registro.
    #[serde(default)]
    message: Option<String>,
}

#[async_trait]
impl DescargadorPodman for PodmanDescarga {
    async fn descargar(
        &self,
        imagen: &str,
        salida: tokio::sync::mpsc::Sender<String>,
    ) -> Result<(), PodmanError> {
        let (nombre, etiqueta) = partir_referencia(imagen);
        let mut ruta = format!(
            "{VERSION}/images/create?fromImage={}",
            segmento_escapado(&nombre)
        );
        if let Some(etiqueta) = &etiqueta {
            ruta.push_str(&format!("&tag={}", segmento_escapado(etiqueta)));
        }
        let uri = Uri::new(&self.socket, &ruta);
        let peticion = Request::post(uri)
            .body(Full::new(Bytes::new()))
            .map_err(|causa| self.fallo_de_socket(causa))?;

        let limite = tokio::time::Instant::now() + self.plazo;
        let respuesta = tokio::time::timeout_at(limite, self.cliente.request(peticion))
            .await
            .map_err(|_| self.fallo_de_plazo(imagen))?
            .map_err(|causa| self.fallo_de_socket(causa))?;

        let estado = respuesta.status();
        let mut cuerpo = respuesta.into_body();
        if !estado.is_success() {
            let bytes = tokio::time::timeout_at(limite, cuerpo.collect())
                .await
                .map_err(|_| self.fallo_de_plazo(imagen))?
                .map(|recogido| recogido.to_bytes())
                .unwrap_or_default();
            if estado.is_client_error() {
                return Err(PodmanError::Rechazado {
                    mensaje: mensaje_de_rechazo(estado, &bytes),
                });
            }
            return Err(PodmanError::Respuesta {
                causa: Box::new(std::io::Error::other(format!(
                    "la API de Podman contestó `{estado}` al descargar `{imagen}`"
                ))),
            });
        }

        // El flujo es JSON por líneas: se consume entero aunque ya
        // no se publique progreso, porque el error puede venir al
        // final con el estado HTTP ya en éxito.
        let mut resto: Vec<u8> = Vec::new();
        let mut publicadas = 0usize;
        let mut ultima: Option<String> = None;
        loop {
            let cuadro = tokio::time::timeout_at(limite, cuerpo.frame())
                .await
                .map_err(|_| self.fallo_de_plazo(imagen))?;
            let Some(cuadro) = cuadro else {
                break;
            };
            let cuadro = cuadro.map_err(|causa| PodmanError::Respuesta {
                causa: Box::new(causa),
            })?;
            let Some(datos) = cuadro.data_ref() else {
                continue;
            };
            resto.extend_from_slice(datos);
            if resto.len() > CUERPO_MAXIMO {
                return Err(PodmanError::Respuesta {
                    causa: Box::new(std::io::Error::other(
                        "el flujo de descarga supera el cuerpo máximo aceptado",
                    )),
                });
            }
            while let Some(corte) = resto.iter().position(|byte| *byte == b'\n') {
                let linea: Vec<u8> = resto.drain(..=corte).collect();
                publicar_linea_de_descarga(&linea, &salida, &mut publicadas, &mut ultima).await?;
            }
        }
        if !resto.iter().all(|byte| byte.is_ascii_whitespace()) {
            publicar_linea_de_descarga(&resto, &salida, &mut publicadas, &mut ultima).await?;
        }
        Ok(())
    }
}

/// Juzga una línea del flujo: error dicho o progreso publicado.
///
/// Una línea ilegible no tumba la descarga —el desenlace lo dice el
/// identificador resuelto después—, pero un error del flujo sí es
/// el fallo del pull, con su mensaje recortado.
async fn publicar_linea_de_descarga(
    linea: &[u8],
    salida: &tokio::sync::mpsc::Sender<String>,
    publicadas: &mut usize,
    ultima: &mut Option<String>,
) -> Result<(), PodmanError> {
    let Ok(linea) = serde_json::from_slice::<LineaDeDescarga>(linea) else {
        return Ok(());
    };
    if let Some(mensaje) = linea
        .error_detail
        .and_then(|detalle| detalle.message)
        .or(linea.error)
        .filter(|mensaje| !mensaje.trim().is_empty())
    {
        return Err(PodmanError::Rechazado {
            mensaje: mensaje.chars().take(500).collect(),
        });
    }
    let Some(estado) = linea.status.filter(|estado| !estado.trim().is_empty()) else {
        return Ok(());
    };
    let texto = match linea.id.filter(|id| !id.is_empty()) {
        Some(id) => format!("{id}: {estado}"),
        None => estado,
    };
    if ultima.as_deref() == Some(texto.as_str()) || *publicadas >= LINEAS_DE_PROGRESO {
        return Ok(());
    }
    *ultima = Some(texto.clone());
    *publicadas += 1;
    // Si quien escucha se fue, la descarga sigue: el progreso es
    // salida del trabajo, no su condición.
    let _ = salida.send(texto).await;
    Ok(())
}

/// Un contenedor del listado compat, recortado a lo que el modelo usa.
///
/// Todo con defecto: la API compat y la nativa no coinciden en cada
/// campo entre versiones, y un campo ausente no debe tumbar la capa
/// entera si el resto se puede leer.
#[derive(Debug, Default, Deserialize)]
struct ContenedorListado {
    /// Identificador.
    #[serde(rename = "Id", default)]
    id: String,
    /// Nombres con barra inicial; el primero es el principal.
    #[serde(rename = "Names", default)]
    nombres: Vec<String>,
    /// Imagen declarada.
    #[serde(rename = "Image", default)]
    imagen: Option<String>,
    /// Identificador de la imagen en uso.
    #[serde(rename = "ImageID", default)]
    imagen_id: Option<String>,
    /// Estado como texto en la API compat.
    #[serde(rename = "State", default)]
    estado: EstadoListado,
    /// Etiquetas.
    #[serde(rename = "Labels", default)]
    etiquetas: Option<BTreeMap<String, String>>,
}

/// El estado de un contenedor listado: texto u objeto según la API.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(untagged)]
enum EstadoListado {
    /// La forma compat: `running`, `exited`, …
    Texto(String),
    /// La forma objeto con su campo de estado.
    Objeto {
        /// El estado dentro del objeto.
        #[serde(rename = "Status", default)]
        estado: String,
    },
    /// Ausente: no se inventa.
    #[default]
    Ausente,
}

impl EstadoListado {
    /// El estado como texto, o `unknown` si la API no lo dio.
    fn como_texto(&self) -> String {
        match self {
            Self::Texto(estado) if !estado.is_empty() => estado.clone(),
            Self::Objeto { estado } if !estado.is_empty() => estado.clone(),
            _ => "unknown".to_owned(),
        }
    }
}

/// La respuesta de volúmenes: una envoltura con la lista dentro.
#[derive(Debug, Default, Deserialize)]
struct VolumenesListados {
    /// Los volúmenes; la API puede contestar `null` si no hay.
    #[serde(rename = "Volumes", default)]
    volumenes: Option<Vec<VolumenListado>>,
}

/// Un volumen del listado.
#[derive(Debug, Default, Deserialize)]
struct VolumenListado {
    /// Nombre real.
    #[serde(rename = "Name", default)]
    nombre: String,
    /// Driver.
    #[serde(rename = "Driver", default)]
    driver: Option<String>,
    /// Etiquetas.
    #[serde(rename = "Labels", default)]
    etiquetas: Option<BTreeMap<String, String>>,
}

/// Una red del listado.
#[derive(Debug, Default, Deserialize)]
struct RedListada {
    /// Identificador.
    #[serde(rename = "Id", default)]
    id: Option<String>,
    /// Nombre real.
    #[serde(rename = "Name", default)]
    nombre: String,
    /// Driver.
    #[serde(rename = "Driver", default)]
    driver: Option<String>,
    /// Etiquetas.
    #[serde(rename = "Labels", default)]
    etiquetas: Option<BTreeMap<String, String>>,
}

/// Una imagen del listado.
#[derive(Debug, Default, Deserialize)]
struct ImagenListada {
    /// Identificador.
    #[serde(rename = "Id", default)]
    id: String,
    /// Etiquetas de repositorio; puede venir `null`.
    #[serde(rename = "RepoTags", default)]
    etiquetas_repo: Option<Vec<String>>,
    /// Digests de repositorio; puede venir `null`.
    #[serde(rename = "RepoDigests", default)]
    digests: Option<Vec<String>>,
}

/// Las etiquetas de un listado, o el mapa vacío si vinieron nulas.
fn etiquetas(mapa: Option<BTreeMap<String, String>>) -> BTreeMap<String, String> {
    mapa.unwrap_or_default()
}

/// Los nombres útiles de una lista de la API: sin nulos de relleno.
fn nombres_utiles(lista: Option<Vec<String>>) -> Vec<String> {
    lista
        .unwrap_or_default()
        .into_iter()
        .filter(|nombre| !nombre.is_empty() && nombre != "<none>:<none>" && nombre != "<none>")
        .collect()
}

#[async_trait]
impl FuenteInventario for PodmanInventario {
    async fn inventario(&self) -> Result<Inventario, PodmanError> {
        // Los cuatro listados en secuencia: son cortos, comparten pool
        // y un fallo de cualquiera degrada la capa entera en vez de
        // enseñar media foto como si fuera completa.
        let contenedores: Vec<ContenedorListado> = self
            .listar(&format!("{VERSION}/containers/json?all=true"))
            .await?;
        let volumenes: VolumenesListados = self.listar(&format!("{VERSION}/volumes")).await?;
        let redes: Vec<RedListada> = self.listar(&format!("{VERSION}/networks")).await?;
        let imagenes: Vec<ImagenListada> = self
            .listar(&format!("{VERSION}/images/json?all=true"))
            .await?;

        Ok(Inventario {
            contenedores: contenedores
                .into_iter()
                .map(|contenedor| ContenedorReal {
                    id: contenedor.id,
                    nombre: contenedor
                        .nombres
                        .first()
                        .map(|nombre| nombre.trim_start_matches('/').to_owned())
                        .unwrap_or_default(),
                    estado: contenedor.estado.como_texto(),
                    imagen: contenedor.imagen.filter(|imagen| !imagen.is_empty()),
                    imagen_id: contenedor.imagen_id.filter(|id| !id.is_empty()),
                    etiquetas: etiquetas(contenedor.etiquetas),
                })
                .collect(),
            volumenes: volumenes
                .volumenes
                .unwrap_or_default()
                .into_iter()
                .map(|volumen| VolumenReal {
                    nombre: volumen.nombre,
                    driver: volumen.driver,
                    etiquetas: etiquetas(volumen.etiquetas),
                })
                .collect(),
            redes: redes
                .into_iter()
                .map(|red| RedReal {
                    id: red.id.filter(|id| !id.is_empty()),
                    nombre: red.nombre,
                    driver: red.driver,
                    etiquetas: etiquetas(red.etiquetas),
                })
                .collect(),
            imagenes: imagenes
                .into_iter()
                .map(|imagen| ImagenReal {
                    id: imagen.id,
                    etiquetas_repo: nombres_utiles(imagen.etiquetas_repo),
                    digests: nombres_utiles(imagen.digests),
                })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::UnixListener;

    use super::super::{
        BorradorPodman, ClaseObjeto, DescargadorPodman, FuenteInventario, ObjetoBorrado,
        PodmanError,
    };
    use super::{
        PodmanBorrado, PodmanDescarga, PodmanInventario, partir_referencia, segmento_escapado,
    };

    /// Un Podman de mentira sobre socket efímero que contesta por ruta.
    ///
    /// Atiende las cuatro peticiones del inventario y se queda con las
    /// rutas pedidas para poder afirmarlas.
    async fn servidor(
        respuestas: Vec<(&'static str, &'static str)>,
    ) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let ruta = dir.path().join("podman.sock");
        let escucha = UnixListener::bind(&ruta).expect("socket de prueba");

        tokio::spawn(async move {
            for _ in 0..respuestas.len() {
                let Ok((mut flujo, _)) = escucha.accept().await else {
                    return;
                };
                let mut peticion = Vec::new();
                let mut trozo = [0_u8; 1024];

                // La petición es una línea y cabeceras: se lee hasta el
                // doble salto que la cierra.
                loop {
                    match flujo.read(&mut trozo).await {
                        Ok(0) | Err(_) => break,
                        Ok(leidos) => {
                            peticion.extend_from_slice(&trozo[..leidos]);
                            if peticion.windows(4).any(|ventana| ventana == b"\r\n\r\n") {
                                break;
                            }
                        }
                    }
                }

                let texto = String::from_utf8_lossy(&peticion).into_owned();
                let cuerpo = respuestas
                    .iter()
                    .find(|(fragmento, _)| texto.contains(fragmento))
                    .map(|(_, cuerpo)| *cuerpo)
                    .unwrap_or("[]");
                let respuesta = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
                    cuerpo.len()
                );
                let _ = flujo.write_all(respuesta.as_bytes()).await;
            }
        });

        (dir, ruta)
    }

    /// Los cuatro listados se leen y se traducen al inventario.
    #[tokio::test]
    async fn el_inventario_se_lee_entero() {
        let (_dir, socket) = servidor(vec![
            (
                "/containers/json",
                r#"[{"Id":"c1","Names":["/web"],"Image":"nginx:latest","ImageID":"sha256:i1","State":"running","Labels":{"PODMAN_SYSTEMD_UNIT":"web.service"}}]"#,
            ),
            (
                "/volumes",
                r#"{"Volumes":[{"Name":"systemd-datos","Driver":"local","Labels":null}]}"#,
            ),
            (
                "/networks",
                r#"[{"Id":"n1","Name":"systemd-app","Driver":"bridge","Labels":{}}]"#,
            ),
            (
                "/images/json",
                r#"[{"Id":"sha256:i1","RepoTags":["docker.io/library/nginx:latest"],"RepoDigests":["docker.io/library/nginx@sha256:d1"]},{"Id":"sha256:i2","RepoTags":null,"RepoDigests":null}]"#,
            ),
        ])
        .await;

        let fuente = PodmanInventario::new(socket);
        let inventario = fuente.inventario().await.expect("el inventario se lee");

        assert_eq!(inventario.contenedores.len(), 1);
        assert_eq!(inventario.contenedores[0].nombre, "web");
        assert_eq!(inventario.contenedores[0].estado, "running");
        assert_eq!(
            inventario.contenedores[0]
                .etiquetas
                .get("PODMAN_SYSTEMD_UNIT")
                .map(String::as_str),
            Some("web.service")
        );
        assert_eq!(inventario.volumenes[0].nombre, "systemd-datos");
        assert_eq!(inventario.redes[0].nombre, "systemd-app");
        assert_eq!(inventario.imagenes.len(), 2);
        assert_eq!(
            inventario.imagenes[0].etiquetas_repo,
            ["docker.io/library/nginx:latest"]
        );
        assert!(inventario.imagenes[1].etiquetas_repo.is_empty());
    }

    /// Un Podman de mentira que contesta un estado dado al borrado y
    /// se queda con la línea de petición para afirmarla.
    async fn servidor_de_borrado(
        estado: &'static str,
        cuerpo: &'static str,
    ) -> (
        tempfile::TempDir,
        PathBuf,
        std::sync::Arc<std::sync::Mutex<String>>,
    ) {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let ruta = dir.path().join("podman.sock");
        let escucha = UnixListener::bind(&ruta).expect("socket de prueba");
        let pedida = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let destino = pedida.clone();

        tokio::spawn(async move {
            let Ok((mut flujo, _)) = escucha.accept().await else {
                return;
            };
            let mut peticion = Vec::new();
            let mut trozo = [0_u8; 1024];
            loop {
                match flujo.read(&mut trozo).await {
                    Ok(0) | Err(_) => break,
                    Ok(leidos) => {
                        peticion.extend_from_slice(&trozo[..leidos]);
                        if peticion.windows(4).any(|ventana| ventana == b"\r\n\r\n") {
                            break;
                        }
                    }
                }
            }
            *destino.lock().expect("candado") = String::from_utf8_lossy(&peticion)
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned();
            let respuesta = format!(
                "HTTP/1.1 {estado}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
                cuerpo.len()
            );
            let _ = flujo.write_all(respuesta.as_bytes()).await;
        });

        (dir, ruta, pedida)
    }

    /// Borrar escapa el nombre, no manda forzado y el 404 es ausencia.
    #[tokio::test]
    async fn borrar_objeto_escapa_y_no_fuerza() {
        assert_eq!(
            segmento_escapado("docker.io/library/nginx:1.27"),
            "docker.io%2Flibrary%2Fnginx%3A1.27"
        );

        let (_dir, socket, pedida) = servidor_de_borrado("204 No Content", "").await;
        let borrador = PodmanBorrado::new(socket);
        let desenlace = borrador
            .borrar_objeto(ClaseObjeto::Imagen, "docker.io/library/nginx:1.27")
            .await
            .expect("borra");
        assert_eq!(desenlace, ObjetoBorrado::Borrado);
        let linea = pedida.lock().expect("candado").clone();
        assert!(
            linea.starts_with("DELETE /v1.40/images/docker.io%2Flibrary%2Fnginx%3A1.27 "),
            "{linea}"
        );
        assert!(!linea.contains("force"), "sin forzado: {linea}");

        let (_dir, socket, _pedida) =
            servidor_de_borrado("404 Not Found", r#"{"message":"no such volume"}"#).await;
        let borrador = PodmanBorrado::new(socket);
        assert_eq!(
            borrador
                .borrar_objeto(ClaseObjeto::Volumen, "systemd-datos")
                .await
                .expect("ausencia"),
            ObjetoBorrado::YaAusente
        );
    }

    /// La negativa de Podman viaja con su mensaje, sin reintento.
    #[tokio::test]
    async fn la_negativa_de_podman_se_ensena() {
        let (_dir, socket, _pedida) = servidor_de_borrado(
            "409 Conflict",
            r#"{"message":"volume systemd-datos is in use"}"#,
        )
        .await;
        let borrador = PodmanBorrado::new(socket);

        let error = borrador
            .borrar_objeto(ClaseObjeto::Volumen, "systemd-datos")
            .await
            .expect_err("se niega");
        assert!(
            matches!(error, PodmanError::Rechazado { ref mensaje } if mensaje.contains("in use")),
            "{error}"
        );
    }

    /// Sin socket, el error es de transporte y la capa se degrada.
    #[tokio::test]
    async fn sin_socket_el_inventario_falla() {
        let fuente = PodmanInventario::new(PathBuf::from("/no/existe/podman.sock"));

        assert!(fuente.inventario().await.is_err());
    }

    /// El pull separa nombre y etiqueta, escapa la ruta y publica
    /// el progreso sin repetir estados.
    #[tokio::test]
    async fn el_pull_separa_etiqueta_y_publica_progreso() {
        assert_eq!(
            partir_referencia("docker.io/library/nginx:1.27"),
            (
                "docker.io/library/nginx".to_owned(),
                Some("1.27".to_owned())
            )
        );
        assert_eq!(
            partir_referencia("nginx"),
            ("nginx".to_owned(), Some("latest".to_owned()))
        );
        assert_eq!(
            partir_referencia("localhost:5000/app"),
            ("localhost:5000/app".to_owned(), Some("latest".to_owned()))
        );
        assert_eq!(
            partir_referencia("docker.io/library/nginx@sha256:abc"),
            ("docker.io/library/nginx@sha256:abc".to_owned(), None)
        );

        let cuerpo = "{\"status\":\"Pulling from library/nginx\"}\n{\"status\":\"Downloading\"}\n{\"status\":\"Downloading\"}\n{\"status\":\"Download complete\"}\n";
        let (_dir, socket, pedida) = servidor_de_borrado("200 OK", cuerpo).await;
        let descargador = PodmanDescarga::new(socket);
        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(16);
        descargador
            .descargar("docker.io/library/nginx:1.27", tx)
            .await
            .expect("descarga");
        let linea = pedida.lock().expect("candado").clone();
        assert!(
            linea.starts_with(
                "POST /v1.40/images/create?fromImage=docker.io%2Flibrary%2Fnginx&tag=1.27 "
            ),
            "{linea}"
        );
        let mut progreso = Vec::new();
        while let Ok(linea) = rx.try_recv() {
            progreso.push(linea);
        }
        assert_eq!(
            progreso,
            [
                "Pulling from library/nginx",
                "Downloading",
                "Download complete"
            ]
        );
    }

    /// Un error dentro del flujo es fallo del pull, con su mensaje.
    #[tokio::test]
    async fn el_error_en_el_flujo_es_fallo_del_pull() {
        let cuerpo = "{\"status\":\"Pulling\"}\n{\"errorDetail\":{\"message\":\"manifest unknown\"},\"error\":\"manifest unknown\"}\n";
        let (_dir, socket, _pedida) = servidor_de_borrado("200 OK", cuerpo).await;
        let descargador = PodmanDescarga::new(socket);
        let (tx, _rx) = tokio::sync::mpsc::channel::<String>(16);
        let error = descargador
            .descargar("nginx:inexistente", tx)
            .await
            .expect_err("falla");
        assert!(
            matches!(error, PodmanError::Rechazado { ref mensaje } if mensaje.contains("manifest unknown")),
            "{error}"
        );
    }

    /// Un estado no de éxito sin mensaje se dice sin hablar de borrar.
    #[tokio::test]
    async fn el_estado_no_exito_del_pull_se_dice() {
        let (_dir, socket, _pedida) = servidor_de_borrado("403 Forbidden", "{}").await;
        let descargador = PodmanDescarga::new(socket);
        let (tx, _rx) = tokio::sync::mpsc::channel::<String>(16);
        let error = descargador.descargar("nginx", tx).await.expect_err("falla");
        assert!(
            error.to_string().contains("rechazó la operación"),
            "{error}"
        );
        assert!(!error.to_string().contains("borrar"), "{error}");
    }

    /// Una respuesta que no es JSON degrada la capa, no la inventa.
    #[tokio::test]
    async fn una_respuesta_ilegible_falla() {
        let (_dir, socket) = servidor(vec![("/containers/json", "esto no es json")]).await;
        let fuente = PodmanInventario::con_plazo(socket, Duration::from_secs(2));

        assert!(fuente.inventario().await.is_err());
    }
}

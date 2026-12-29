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
    ContenedorReal, FuenteInventario, ImagenReal, Inventario, PodmanError, RedReal, VolumenReal,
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

    use super::super::FuenteInventario;
    use super::PodmanInventario;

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

    /// Sin socket, el error es de transporte y la capa se degrada.
    #[tokio::test]
    async fn sin_socket_el_inventario_falla() {
        let fuente = PodmanInventario::new(PathBuf::from("/no/existe/podman.sock"));

        assert!(fuente.inventario().await.is_err());
    }

    /// Una respuesta que no es JSON degrada la capa, no la inventa.
    #[tokio::test]
    async fn una_respuesta_ilegible_falla() {
        let (_dir, socket) = servidor(vec![("/containers/json", "esto no es json")]).await;
        let fuente = PodmanInventario::con_plazo(socket, Duration::from_secs(2));

        assert!(fuente.inventario().await.is_err());
    }
}

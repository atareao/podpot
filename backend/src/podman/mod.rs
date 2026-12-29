//! El inventario de Podman: la capa de realidad del modelo.
//!
//! Podpot gobierna lo declarado en archivos, pero la realidad de si el
//! contenedor o el recurso existe la dice Podman. Este módulo lista
//! contenedores, volúmenes, redes e imágenes por la API compat, por el
//! mismo socket que ya usan los registros. Solo inventario: consumo,
//! terminal y limpieza son fases posteriores y no nacen aquí.
//!
//! La capa es degradable por contrato: si el socket no responde, el
//! error viaja como dato para que el modelo se sirva con la capa
//! marcada, no como un 500 que tumbe el panel entero porque Podman
//! esté parado.

pub mod cliente;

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

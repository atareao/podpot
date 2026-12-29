//! El doble del inventario de Podman: una foto en memoria.
//!
//! Solo existe en pruebas. Permite construir el modelo entero —
//! externos, discrepancias, capas caídas— sin un Podman en pie en la
//! máquina que compila.

use async_trait::async_trait;

use super::{FuenteInventario, Inventario, PodmanError};

/// Una fuente de inventario que contesta lo que se le dio, o falla.
#[derive(Debug)]
pub struct FakeInventario {
    /// La foto a entregar, o `None` para fingir la capa caída.
    foto: Option<Inventario>,
}

impl FakeInventario {
    /// Un doble con el inventario vacío: Podman responde y no hay nada.
    pub fn new() -> Self {
        Self {
            foto: Some(Inventario::default()),
        }
    }

    /// Un doble con la foto que se le dé.
    pub fn con(foto: Inventario) -> Self {
        Self { foto: Some(foto) }
    }

    /// Un doble que finge el socket caído: la capa degradada.
    pub fn caido() -> Self {
        Self { foto: None }
    }
}

impl Default for FakeInventario {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl FuenteInventario for FakeInventario {
    async fn inventario(&self) -> Result<Inventario, PodmanError> {
        match &self.foto {
            Some(foto) => Ok(foto.clone()),
            None => Err(PodmanError::Socket {
                socket: "/run/podpot-de-prueba/podman.sock".to_owned(),
                causa: Box::new(std::io::Error::new(
                    std::io::ErrorKind::ConnectionRefused,
                    "el doble finge un Podman caído",
                )),
            }),
        }
    }
}

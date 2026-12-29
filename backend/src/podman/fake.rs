//! Los dobles de Podman: la foto del inventario y el borrador.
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

/// El doble del borrador: registra y puede negarse o fingir ausencia.
///
/// Solo existe en pruebas. Lo registrado es la lista exacta de
/// objetos que se le pidió borrar, en orden: es lo que permite medir
/// que el borrado normal no toca ningún objeto real y que la casilla
/// borra justo el resuelto, sin forzado que valga.
#[derive(Debug, Default)]
pub struct FakeBorrado {
    /// Objetos pedidos, por clase y nombre o id, en orden.
    pedidos: std::sync::Mutex<Vec<(super::ClaseObjeto, String)>>,
    /// Nombres o ids cuyo borrado debe rechazarse como en uso.
    rechazos: std::sync::Mutex<std::collections::BTreeSet<String>>,
    /// Nombres o ids que ya no existen.
    ausentes: std::sync::Mutex<std::collections::BTreeSet<String>>,
}

impl FakeBorrado {
    /// Un doble que borra todo lo que se le pida.
    pub fn new() -> Self {
        Self::default()
    }

    /// Hace que borrar este nombre o id se rechace como en uso.
    pub fn rechazar(&self, nombre_o_id: &str) {
        self.rechazos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(nombre_o_id.to_owned());
    }

    /// Hace que este nombre o id ya no exista al borrarlo.
    pub fn ausente(&self, nombre_o_id: &str) {
        self.ausentes
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(nombre_o_id.to_owned());
    }

    /// Los objetos pedidos hasta ahora, en orden.
    pub fn pedidos(&self) -> Vec<(super::ClaseObjeto, String)> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }
}

#[async_trait]
impl super::BorradorPodman for FakeBorrado {
    async fn borrar_objeto(
        &self,
        clase: super::ClaseObjeto,
        nombre_o_id: &str,
    ) -> Result<super::ObjetoBorrado, PodmanError> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push((clase, nombre_o_id.to_owned()));

        if self
            .rechazos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .contains(nombre_o_id)
        {
            return Err(PodmanError::Rechazado {
                mensaje: format!("{nombre_o_id} está en uso por un contenedor"),
            });
        }
        if self
            .ausentes
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .contains(nombre_o_id)
        {
            return Ok(super::ObjetoBorrado::YaAusente);
        }
        Ok(super::ObjetoBorrado::Borrado)
    }
}

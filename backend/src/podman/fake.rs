//! Los dobles de Podman: la foto del inventario y el borrador.
//!
//! Solo existe en pruebas. Permite construir el modelo entero —
//! externos, discrepancias, capas caídas— sin un Podman en pie en la
//! máquina que compila.

use async_trait::async_trait;

use super::{DescargadorPodman, FuenteInventario, Inventario, PodmanError};

/// Una fuente de inventario que contesta lo que se le dio, o falla.
///
/// La foto puede sustituirse a mitad de prueba: es lo que permite
/// medir que una descarga cambia el identificador resuelto entre el
/// antes y el después de Update sin un Podman en pie.
#[derive(Debug)]
pub struct FakeInventario {
    /// La foto a entregar, o `None` para fingir la capa caída.
    foto: std::sync::Mutex<Option<Inventario>>,
}

impl FakeInventario {
    /// Un doble con el inventario vacío: Podman responde y no hay nada.
    pub fn new() -> Self {
        Self {
            foto: std::sync::Mutex::new(Some(Inventario::default())),
        }
    }

    /// Un doble con la foto que se le dé.
    pub fn con(foto: Inventario) -> Self {
        Self {
            foto: std::sync::Mutex::new(Some(foto)),
        }
    }

    /// Un doble que finge el socket caído: la capa degradada.
    pub fn caido() -> Self {
        Self {
            foto: std::sync::Mutex::new(None),
        }
    }

    /// Sustituye la foto: el mundo cambió entre dos lecturas.
    pub fn reemplazar(&self, foto: Inventario) {
        *self
            .foto
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = Some(foto);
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
        let foto = self
            .foto
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        match &*foto {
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

/// El doble del descargador: registra, puede fallar y puede cambiar
/// el inventario al descargar.
///
/// Solo existe en pruebas. Lo registrado es la lista exacta de
/// imágenes pedidas, en orden: es lo que permite medir que la
/// fuente compartida se descarga una sola vez y que el servicio con
/// `AuthFile=` no llega ni a pedirse. El efecto sobre el inventario
/// finge que el registro trajo una imagen nueva.
#[derive(Debug, Default)]
pub struct FakeDescarga {
    /// Imágenes pedidas, en orden.
    pedidos: std::sync::Mutex<Vec<String>>,
    /// Imágenes cuya descarga debe fallar como un pull rechazado.
    fallos: std::sync::Mutex<std::collections::BTreeSet<String>>,
    /// Foto que el inventario pasa a enseñar tras descargar cada
    /// imagen programada.
    efectos: std::sync::Mutex<Vec<(String, std::sync::Arc<FakeInventario>, Inventario)>>,
}

impl FakeDescarga {
    /// Un doble que descarga todo lo que se le pida.
    pub fn new() -> Self {
        Self::default()
    }

    /// Hace que descargar esta imagen falle como un pull rechazado.
    pub fn fallar(&self, imagen: &str) {
        self.fallos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(imagen.to_owned());
    }

    /// Al descargar esta imagen, el inventario pasa a enseñar la
    /// foto dada: el registro trajo una imagen nueva.
    pub fn al_descargar(
        &self,
        imagen: &str,
        inventario: std::sync::Arc<FakeInventario>,
        foto: Inventario,
    ) {
        self.efectos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push((imagen.to_owned(), inventario, foto));
    }

    /// Las imágenes pedidas hasta ahora, en orden.
    pub fn pedidos(&self) -> Vec<String> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }
}

#[async_trait]
impl DescargadorPodman for FakeDescarga {
    async fn descargar(
        &self,
        imagen: &str,
        salida: tokio::sync::mpsc::Sender<String>,
    ) -> Result<(), PodmanError> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push(imagen.to_owned());

        if self
            .fallos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .contains(imagen)
        {
            return Err(PodmanError::Rechazado {
                mensaje: format!("el registro rechazó descargar {imagen}"),
            });
        }
        let efectos: Vec<_> = self
            .efectos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .iter()
            .filter(|(programada, _, _)| programada == imagen)
            .map(|(_, inventario, foto)| (inventario.clone(), foto.clone()))
            .collect();
        for (inventario, foto) in efectos {
            inventario.reemplazar(foto);
        }
        let _ = salida.send(format!("descargada {imagen}")).await;
        Ok(())
    }
}

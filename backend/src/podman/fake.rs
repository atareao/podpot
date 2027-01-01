//! Los dobles de Podman: inventario, borrador, descargador,
//! reetiquetador, medidor de consumo y terminal.
//!
//! Solo existe en pruebas. Permite construir el modelo entero —
//! externos, discrepancias, capas caídas— sin un Podman en pie en la
//! máquina que compila.

use async_trait::async_trait;

use super::{
    DescargadorPodman, FuenteInventario, InspeccionContenedor, InspectorPodman, Inventario,
    MedidorPodman, MuestraCruda, PodmanError, ReetiquetadorPodman,
};

/// Una fuente de inventario que contesta lo que se le dio, o falla.
///
/// La foto puede sustituirse a mitad de prueba: es lo que permite
/// medir que una descarga cambia el identificador resuelto entre el
/// antes y el después de Update sin un Podman en pie.
#[derive(Debug)]
pub struct FakeInventario {
    /// La foto a entregar, o `None` para fingir la capa caída.
    foto: std::sync::Mutex<Option<Inventario>>,
    /// La versión del servidor a decir, si se programó.
    version: Option<String>,
}

impl FakeInventario {
    /// Un doble con el inventario vacío: Podman responde y no hay nada.
    pub fn new() -> Self {
        Self {
            foto: std::sync::Mutex::new(Some(Inventario::default())),
            version: None,
        }
    }

    /// Un doble con la foto que se le dé.
    pub fn con(foto: Inventario) -> Self {
        Self {
            foto: std::sync::Mutex::new(Some(foto)),
            version: None,
        }
    }

    /// Un doble que finge el socket caído: la capa degradada.
    pub fn caido() -> Self {
        Self {
            foto: std::sync::Mutex::new(None),
            version: None,
        }
    }

    /// Dice esta versión del servidor en la lectura.
    pub fn con_version(mut self, version: &str) -> Self {
        self.version = Some(version.to_owned());
        self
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
    async fn version(&self) -> Option<String> {
        self.version.clone()
    }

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

/// El doble del reetiquetador: registra y puede negarse.
///
/// Solo existe en pruebas. Lo registrado es la lista exacta de
/// pares imagen y referencia pedidos, en orden: es lo que
/// permite medir que la vuelta atrás reetiqueta la anterior una
/// sola vez y el descarte la candidata sin reiniciar.
#[derive(Debug, Default)]
pub struct FakeReetiquetado {
    /// Pares pedidos, en orden.
    pedidos: std::sync::Mutex<Vec<(String, String)>>,
    /// Identificadores cuyo reetiquetado debe rechazarse.
    rechazos: std::sync::Mutex<std::collections::BTreeSet<String>>,
}

impl FakeReetiquetado {
    /// Un doble que reetiqueta todo lo que se le pida.
    pub fn new() -> Self {
        Self::default()
    }

    /// Hace que reetiquetar este identificador se rechace.
    pub fn rechazar(&self, imagen_id: &str) {
        self.rechazos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(imagen_id.to_owned());
    }

    /// Los pares pedidos hasta ahora, en orden.
    pub fn pedidos(&self) -> Vec<(String, String)> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }
}

#[async_trait]
impl ReetiquetadorPodman for FakeReetiquetado {
    async fn reetiquetar(&self, imagen_id: &str, referencia: &str) -> Result<(), PodmanError> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push((imagen_id.to_owned(), referencia.to_owned()));
        if self
            .rechazos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .contains(imagen_id)
        {
            return Err(PodmanError::Rechazado {
                mensaje: format!("la imagen {imagen_id} no se pudo reetiquetar"),
            });
        }
        Ok(())
    }
}

/// El doble del medidor: muestras fabricadas por contenedor,
/// fallos programados y concurrencia contada.
///
/// Solo existe en pruebas. Lo registrado es la lista exacta de
/// contenedores pedidos, en orden: es lo que permite medir que
/// sin suscriptores no sale ninguna petición y que lo parado no
/// se mide. La puerta opcional retiene cada medición hasta que
/// la prueba la abre, para afirmar el tope de concurrencia por
/// condición y no por reloj.
#[derive(Debug, Default)]
pub struct FakeMedicion {
    /// Muestras por contenedor: se entrega la primera y se
    /// avanza hasta quedarse en la última, que se repite.
    muestras: std::sync::Mutex<
        std::collections::BTreeMap<String, std::collections::VecDeque<MuestraCruda>>,
    >,
    /// Contenedores cuya medición debe fallar.
    fallos: std::sync::Mutex<std::collections::BTreeSet<String>>,
    /// Si todo falla, como el socket caído.
    caido: std::sync::Mutex<bool>,
    /// Contenedores pedidos hasta ahora, en orden.
    pedidos: std::sync::Mutex<Vec<String>>,
    /// Mediciones en curso ahora mismo.
    en_curso: std::sync::Mutex<usize>,
    /// El máximo de mediciones a la vez que se ha visto.
    max_en_curso: std::sync::Mutex<usize>,
    /// Puerta que retiene las mediciones hasta abrirla.
    puerta: Option<std::sync::Arc<tokio::sync::Semaphore>>,
}

impl FakeMedicion {
    /// Un doble sin muestras: medir lo no programado falla dicho.
    pub fn new() -> Self {
        Self::default()
    }

    /// Un doble que retiene cada medición hasta que la prueba
    /// abra la puerta con [`FakeMedicion::abrir_puerta`].
    pub fn con_puerta() -> Self {
        Self {
            puerta: Some(std::sync::Arc::new(tokio::sync::Semaphore::new(0))),
            ..Self::default()
        }
    }

    /// Abre la puerta para tantas mediciones como se diga.
    pub fn abrir_puerta(&self, cuantas: usize) {
        if let Some(puerta) = &self.puerta {
            puerta.add_permits(cuantas);
        }
    }

    /// Programa las muestras de un contenedor, en orden de ciclo.
    pub fn poner(&self, contenedor: &str, muestras: Vec<MuestraCruda>) {
        self.muestras
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(contenedor.to_owned(), muestras.into());
    }

    /// Hace que medir este contenedor falle.
    pub fn fallar(&self, contenedor: &str) {
        self.fallos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(contenedor.to_owned());
    }

    /// Hace que toda medición falle, como el socket caído.
    pub fn caer(&self) {
        *self
            .caido
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = true;
    }

    /// Los contenedores pedidos hasta ahora, en orden.
    pub fn pedidos(&self) -> Vec<String> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }

    /// Cuántas mediciones hay en curso ahora mismo.
    pub fn en_curso(&self) -> usize {
        *self
            .en_curso
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }

    /// El máximo de mediciones a la vez que se ha visto.
    pub fn max_en_curso(&self) -> usize {
        *self
            .max_en_curso
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }
}

#[async_trait]
impl MedidorPodman for FakeMedicion {
    async fn medir(&self, contenedor: &str) -> Result<MuestraCruda, PodmanError> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push(contenedor.to_owned());
        {
            let mut en_curso = self
                .en_curso
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner());
            *en_curso += 1;
            let mut maximo = self
                .max_en_curso
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner());
            *maximo = (*maximo).max(*en_curso);
        }

        let resultado = async {
            if let Some(puerta) = &self.puerta {
                // La puerta retiene sin reloj: la prueba abre
                // cuando ha afirmado lo que quería afirmar.
                let _permiso = puerta.acquire().await;
            }
            if *self
                .caido
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                || self
                    .fallos
                    .lock()
                    .unwrap_or_else(|envenenado| envenenado.into_inner())
                    .contains(contenedor)
            {
                return Err(PodmanError::Socket {
                    socket: "/run/podpot-de-prueba/podman.sock".to_owned(),
                    causa: Box::new(std::io::Error::new(
                        std::io::ErrorKind::ConnectionRefused,
                        "el doble finge que no se puede medir",
                    )),
                });
            }
            let mut muestras = self
                .muestras
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner());
            match muestras.get_mut(contenedor) {
                Some(cola) if cola.len() > 1 => Ok(cola.pop_front().expect("hay muestra")),
                Some(cola) => cola.front().copied().ok_or_else(|| PodmanError::Rechazado {
                    mensaje: format!("sin muestra fabricada para {contenedor}"),
                }),
                None => Err(PodmanError::Rechazado {
                    mensaje: format!("sin muestra fabricada para {contenedor}"),
                }),
            }
        }
        .await;

        *self
            .en_curso
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) -= 1;
        resultado
    }
}

/// El doble de la terminal: eco, fallos programados y
/// sesiones contadas.
///
/// Solo existe en pruebas. La sesión fabricada devuelve
/// por salida lo que entra —eco— para que el puente se
/// mida entero sin contenedor, y puede terminarse desde
/// fuera con [`FakeTerminal::terminar`] para fingir que
/// la shell salió o el contenedor se paró a mitad. Lo
/// contado —abiertas, cerradas, redimensionados y
/// contenedores pedidos— es lo que permite afirmar los
/// límites por condición y no por reloj.
#[derive(Debug, Default)]
pub struct FakeTerminal {
    /// Shell que la apertura dice haber encontrado.
    shell: std::sync::Mutex<Option<String>>,
    /// Si abrir falla como sin shell.
    sin_shell: std::sync::Mutex<bool>,
    /// Si abrir falla como contenedor parado.
    parado: std::sync::Mutex<bool>,
    /// Si abrir falla como socket caído.
    caido: std::sync::Mutex<bool>,
    /// Contenedores pedidos hasta ahora, en orden.
    pedidos: std::sync::Mutex<Vec<String>>,
    /// Sesiones abiertas ahora mismo.
    abiertas: std::sync::Mutex<usize>,
    /// Sesiones cerradas desde el principio.
    cerradas: std::sync::Mutex<usize>,
    /// Redimensionados recibidos, en orden.
    redimensionados: std::sync::Mutex<Vec<super::TamanoTerminal>>,
    /// Salida programada que la próxima sesión entrega al
    /// abrir, antes de cualquier entrada.
    saludo: std::sync::Mutex<Option<Vec<u8>>>,
    /// Terminadores de las sesiones vivas: dispararlos
    /// termina su salida como si la tty hubiera acabado.
    terminadores: std::sync::Mutex<
        Vec<(
            tokio::sync::oneshot::Sender<()>,
            std::sync::Arc<std::sync::atomic::AtomicBool>,
        )>,
    >,
}

impl FakeTerminal {
    /// Un doble que abre con `/bin/sh` y hace eco.
    pub fn new() -> Self {
        Self::default()
    }

    /// La shell que la próxima apertura dice encontrar.
    pub fn con_shell(&self, shell: &str) {
        *self
            .shell
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = Some(shell.to_owned());
    }

    /// Hace que abrir falle como sin shell.
    pub fn sin_shell(&self) {
        *self
            .sin_shell
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = true;
    }

    /// Hace que abrir falle como contenedor parado.
    pub fn parado(&self) {
        *self
            .parado
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = true;
    }

    /// Hace que abrir falle como socket caído.
    pub fn caer(&self) {
        *self
            .caido
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = true;
    }

    /// La salida que la próxima sesión entrega al abrir.
    pub fn con_saludo(&self, saludo: &[u8]) {
        *self
            .saludo
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) = Some(saludo.to_vec());
    }

    /// Termina la salida de todas las sesiones vivas:
    /// la shell salió o el contenedor se paró a mitad.
    pub fn terminar(&self) {
        for (terminador, terminada) in self
            .terminadores
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .drain(..)
        {
            terminada.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = terminador.send(());
        }
    }

    /// Los contenedores pedidos hasta ahora, en orden.
    pub fn pedidos(&self) -> Vec<String> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }

    /// Cuántas sesiones hay abiertas ahora mismo.
    pub fn abiertas(&self) -> usize {
        *self
            .abiertas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }

    /// Cuántas sesiones se han cerrado desde el principio.
    pub fn cerradas(&self) -> usize {
        *self
            .cerradas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }

    /// Los redimensionados recibidos, en orden.
    pub fn redimensionados(&self) -> Vec<super::TamanoTerminal> {
        self.redimensionados
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }
}

/// Una sesión fabricada: eco por un canal acotado.
///
/// La entrada vuelve por salida tal cual. Cerrar —o
/// soltar— descuenta la abierta y suma la cerrada una
/// sola vez, como la sesión real retira su exec una
/// sola vez.
#[derive(Debug)]
struct SesionFabricada {
    /// La shell que el doble dijo encontrar.
    shell: String,
    /// Salida pendiente de entregar, en orden.
    salida: tokio::sync::mpsc::Receiver<Vec<u8>>,
    /// La entrada que vuelve como eco.
    eco: tokio::sync::mpsc::Sender<Vec<u8>>,
    /// El doble dueño, para contar el cierre.
    dueno: std::sync::Arc<FakeTerminal>,
    /// Si ya se contó el cierre.
    contada: bool,
    /// Si la salida se terminó desde fuera.
    terminada: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// El aviso de terminación, para despertar la espera.
    fin: Option<tokio::sync::oneshot::Receiver<()>>,
}

impl SesionFabricada {
    /// Cuenta el cierre una sola vez.
    fn contar_cierre(&mut self) {
        if self.contada {
            return;
        }
        self.contada = true;
        *self
            .dueno
            .abiertas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) -= 1;
        *self
            .dueno
            .cerradas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) += 1;
    }
}

impl Drop for SesionFabricada {
    fn drop(&mut self) {
        self.contar_cierre();
    }
}

#[async_trait]
impl super::SesionTerminal for SesionFabricada {
    fn shell(&self) -> &str {
        &self.shell
    }

    async fn enviar(&mut self, datos: &[u8]) -> Result<(), super::ErrorTerminal> {
        if self.terminada.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(super::ErrorTerminal::ContenedorParado);
        }
        self.eco
            .send(datos.to_vec())
            .await
            .map_err(|_| super::ErrorTerminal::ContenedorParado)
    }

    async fn recibir(&mut self) -> Option<Vec<u8>> {
        if self.terminada.load(std::sync::atomic::Ordering::SeqCst) {
            // Lo ya ecoado antes de terminar se entrega
            // primero; después, fin de la tty.
            return self.salida.try_recv().ok();
        }
        match &mut self.fin {
            Some(fin) => {
                tokio::select! {
                    trozo = self.salida.recv() => trozo,
                    _ = fin => {
                        self.fin = None;
                        self.salida.try_recv().ok()
                    }
                }
            }
            None => self.salida.recv().await,
        }
    }

    async fn redimensionar(
        &mut self,
        tamano: super::TamanoTerminal,
    ) -> Result<(), super::ErrorTerminal> {
        self.dueno
            .redimensionados
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push(tamano);
        Ok(())
    }

    async fn cerrar(&mut self) {
        self.contar_cierre();
    }
}

#[async_trait]
impl super::TerminalPodman for std::sync::Arc<FakeTerminal> {
    async fn comprobar_shell(&self, contenedor: &str) -> Result<String, super::ErrorTerminal> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push(contenedor.to_owned());
        if *self
            .caido
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
        {
            return Err(super::ErrorTerminal::NoDisponible(
                "el doble finge un Podman caído".to_owned(),
            ));
        }
        if *self
            .parado
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
        {
            return Err(super::ErrorTerminal::ContenedorParado);
        }
        if *self
            .sin_shell
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
        {
            return Err(super::ErrorTerminal::SinShell);
        }
        Ok(self
            .shell
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
            .unwrap_or_else(|| "/bin/sh".to_owned()))
    }

    async fn abrir(
        &self,
        contenedor: &str,
        _tamano: super::TamanoTerminal,
    ) -> Result<Box<dyn super::SesionTerminal>, super::ErrorTerminal> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push(contenedor.to_owned());

        if *self
            .caido
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
        {
            return Err(super::ErrorTerminal::NoDisponible(
                "el doble finge un Podman caído".to_owned(),
            ));
        }
        if *self
            .parado
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
        {
            return Err(super::ErrorTerminal::ContenedorParado);
        }
        if *self
            .sin_shell
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
        {
            return Err(super::ErrorTerminal::SinShell);
        }

        let shell = self
            .shell
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
            .unwrap_or_else(|| "/bin/sh".to_owned());
        let (eco, salida) = tokio::sync::mpsc::channel::<Vec<u8>>(16);
        if let Some(saludo) = self
            .saludo
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .take()
        {
            let _ = eco.try_send(saludo);
        }
        // El terminador marca la sesión terminada y
        // despierta su espera de salida: la tty acabó y
        // el eco posterior falla como contenedor parado.
        let (terminador, fin) = tokio::sync::oneshot::channel::<()>();
        let terminada = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.terminadores
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push((terminador, terminada.clone()));

        *self
            .abiertas
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner()) += 1;

        Ok(Box::new(SesionFabricada {
            shell,
            salida,
            eco,
            dueno: self.clone(),
            contada: false,
            terminada,
            fin: Some(fin),
        }))
    }
}

/// El doble del inspector: inspecciones programadas por
/// contenedor y cuenta de pedidos, para medir que fuera
/// de ventana no se inspecciona nada.
#[derive(Debug, Default)]
pub struct FakeInspector {
    inspecciones: std::sync::Mutex<std::collections::BTreeMap<String, InspeccionContenedor>>,
    pedidos: std::sync::Mutex<Vec<String>>,
}

impl FakeInspector {
    /// Un doble sin inspecciones programadas.
    pub fn new() -> Self {
        Self::default()
    }

    /// Programa la inspección de un contenedor.
    pub fn programar(&self, contenedor: &str, inspeccion: InspeccionContenedor) {
        self.inspecciones
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .insert(contenedor.to_owned(), inspeccion);
    }

    /// Contenedores inspeccionados hasta ahora, en orden.
    pub fn pedidos(&self) -> Vec<String> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .clone()
    }
}

#[async_trait]
impl InspectorPodman for FakeInspector {
    async fn inspeccionar(&self, contenedor: &str) -> Result<InspeccionContenedor, PodmanError> {
        self.pedidos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .push(contenedor.to_owned());
        Ok(self
            .inspecciones
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .get(contenedor)
            .cloned()
            .unwrap_or(InspeccionContenedor {
                container_id: contenedor.to_owned(),
                ..InspeccionContenedor::default()
            }))
    }
}

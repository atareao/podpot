//! La terminal real: exec de la API compat por el socket.
//!
//! Crear, inspeccionar, redimensionar y retirar usan el
//! cliente con pool de la casa; arrancar la sesión habla
//! HTTP a mano sobre una conexión unix propia, porque el
//! flujo secuestrado es la tty cruda y una conexión así
//! nunca puede volver a un pool. La shell se prueba antes
//! de abrir con un exec corto sin tty: distinguir «esa
//! shell no existe» de «existió y salió» mirando solo el
//! flujo sería una carrera, y el sin shell tiene que
//! contestar antes del upgrade, en la envoltura habitual.
//!
//! Sin usuario declarado en el exec —corre el que el
//! contenedor ya usa—, sin privilegios y con entorno
//! mínimo de solo `TERM`. El socket no se expone fuera
//! de la máquina y ningún error publica su ruta.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper::body::Bytes;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use hyperlocal::{UnixConnector, Uri};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use super::{ErrorTerminal, SesionTerminal, TamanoTerminal, TerminalPodman};

/// La versión de la API compat, la misma del resto de
/// clientes de la casa.
const VERSION: &str = "/v1.40";

/// Las shells buscadas, en orden fijo.
const SHELLS: [&str; 3] = ["/bin/bash", "/bin/sh", "/bin/ash"];

/// El plazo de una petición corta de exec: crear,
/// inspeccionar, redimensionar, retirar.
const PLAZO_DE_PETICION: Duration = Duration::from_secs(5);

/// El plazo de una sonda de shell entera. Una shell que
/// no responde a `exit 0` en este plazo no va a atender
/// una terminal: se retira y se prueba la siguiente.
const PLAZO_DE_SONDA: Duration = Duration::from_secs(3);

/// El plazo de la retirada forzada al cerrar. Cerrar no
/// espera a un Podman que no contesta.
const PLAZO_DE_RETIRADA: Duration = Duration::from_secs(2);

/// La salida de sonda que se descarta como mucho: la
/// sonda no debería decir nada, y lo que diga no se
/// retiene ni se enseña.
const SALIDA_DE_SONDA_MAXIMA: usize = 64 * 1024;

/// Las cabeceras del arranque secuestrado que se acepta
/// leer: más que esto no es una respuesta de exec.
const CABECERAS_MAXIMAS: usize = 16 * 1024;

/// El trozo de salida que se entrega de una vez al
/// puente: la tty manda lo que manda y el puente no
/// retiene más que un trozo.
const TROZO_DE_SALIDA: usize = 32 * 1024;

/// El cuerpo máximo de una respuesta corta de exec.
const CUERPO_MAXIMO: usize = 1024 * 1024;

/// El nombre del cliente sobre el socket.
type ClienteUnix = Client<UnixConnector, Full<Bytes>>;

/// El interior compartido entre el puerto y sus sesiones:
/// socket, plazos y cliente con pool para lo corto. La
/// sesión lo conserva para redimensionar y retirarse sin
/// que el puerto tenga que seguir vivo en el manejador.
struct InteriorTerminal {
    /// La ruta del socket de la API.
    socket: PathBuf,
    /// Cuánto se espera una petición corta.
    plazo: Duration,
    /// El cliente HTTP sobre el socket, con su pool.
    cliente: ClienteUnix,
}

/// La terminal real: cliente propio sobre el mismo socket.
///
/// Separada del inventario y de los demás puertos por
/// contrato —entrar en un contenedor no lista, no borra,
/// no descarga y no mide— aunque comparta socket y
/// versión de API.
pub struct PodmanTerminal {
    /// El interior compartido con las sesiones abiertas.
    interior: Arc<InteriorTerminal>,
}

impl fmt::Debug for PodmanTerminal {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formateador
            .debug_struct("PodmanTerminal")
            .field("socket", &self.interior.socket)
            .finish_non_exhaustive()
    }
}

impl PodmanTerminal {
    /// Una terminal que habla con el socket indicado.
    pub fn new(socket: PathBuf) -> Self {
        Self {
            interior: Arc::new(InteriorTerminal {
                socket,
                plazo: PLAZO_DE_PETICION,
                cliente: Client::builder(TokioExecutor::new()).build(UnixConnector),
            }),
        }
    }

    /// La ruta del socket con el que habla.
    pub fn socket(&self) -> &Path {
        &self.interior.socket
    }
}

/// Cómo falló un arranque o una creación de exec.
///
/// La clasificación decide el siguiente paso: shell
/// ausente prueba la siguiente candidata, contenedor
/// parado se dice y no disponible no sigue probando
/// contra un Podman que no contesta.
enum FalloExec {
    /// Esa shell no existe o no se puede ejecutar.
    Ausente,
    /// El contenedor no corre o ya no existe.
    Parado,
    /// Socket caído o respuesta inutilizable. El texto
    /// es para el registro, no para el cliente.
    NoDisponible(String),
}

impl From<FalloExec> for ErrorTerminal {
    fn from(fallo: FalloExec) -> Self {
        match fallo {
            FalloExec::Ausente => ErrorTerminal::SinShell,
            FalloExec::Parado => ErrorTerminal::ContenedorParado,
            FalloExec::NoDisponible(causa) => ErrorTerminal::NoDisponible(causa),
        }
    }
}

/// Clasifica un rechazo de Podman por su mensaje.
///
/// El orden importa: «no such container» contiene el
/// «no such» de la shell ausente y es contenedor parado,
/// no shell que falta.
fn clasificar_rechazo(mensaje: &str) -> FalloExec {
    let texto = mensaje.to_lowercase();
    if texto.contains("not running")
        || texto.contains("is paused")
        || texto.contains("no such container")
        || texto.contains("container not found")
    {
        return FalloExec::Parado;
    }
    if texto.contains("executable file not found")
        || texto.contains("no such file or directory")
        || texto.contains("permission denied")
    {
        return FalloExec::Ausente;
    }
    FalloExec::NoDisponible(format!("Podman rechazó el exec: {mensaje}"))
}

/// El mensaje de un rechazo, recortado y sin publicar
/// más que el motivo de Podman.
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

impl InteriorTerminal {
    /// Una petición corta con cuerpo JSON, acotada y con
    /// plazo, por el cliente con pool.
    async fn peticion(
        &self,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<serde_json::Value>,
    ) -> Result<(hyper::StatusCode, Bytes), FalloExec> {
        let uri = Uri::new(&self.socket, ruta);
        let bytes = cuerpo
            .map(|valor| Bytes::from(valor.to_string()))
            .unwrap_or_default();
        let mut constructor = Request::builder().method(metodo).uri(uri);
        if !bytes.is_empty() {
            constructor = constructor.header(hyper::header::CONTENT_TYPE, "application/json");
        }
        let peticion = constructor
            .body(Full::new(bytes))
            .map_err(|causa| FalloExec::NoDisponible(causa.to_string()))?;

        let respuesta = tokio::time::timeout(self.plazo, self.cliente.request(peticion))
            .await
            .map_err(|_| {
                FalloExec::NoDisponible(format!(
                    "la API de Podman no contestó a `{ruta}` en {:?}",
                    self.plazo
                ))
            })?
            .map_err(|causa| FalloExec::NoDisponible(causa.to_string()))?;

        let estado = respuesta.status();
        let recogido = tokio::time::timeout(self.plazo, respuesta.into_body().collect())
            .await
            .map_err(|_| {
                FalloExec::NoDisponible(format!(
                    "la API de Podman no terminó de contestar a `{ruta}`"
                ))
            })?
            .map_err(|causa| FalloExec::NoDisponible(causa.to_string()))?
            .to_bytes();
        if recogido.len() > CUERPO_MAXIMO {
            return Err(FalloExec::NoDisponible(format!(
                "la respuesta de `{ruta}` supera el cuerpo máximo aceptado"
            )));
        }
        Ok((estado, recogido))
    }

    /// Crea un exec y devuelve su identificador.
    ///
    /// Sin `User`: corre el usuario que el contenedor ya
    /// usa. Sin privilegios. Con tty, entorno mínimo de
    /// solo `TERM` y tamaño inicial en `ConsoleSize`; la
    /// sonda va sin tty, sin entrada y sin entorno.
    async fn crear_exec(
        &self,
        contenedor: &str,
        comando: &[&str],
        tty: bool,
        tamano: Option<TamanoTerminal>,
    ) -> Result<String, FalloExec> {
        let mut cuerpo = serde_json::json!({
            "AttachStdin": tty,
            "AttachStdout": true,
            "AttachStderr": true,
            "Tty": tty,
            "Cmd": comando,
            "Privileged": false,
        });
        if tty {
            cuerpo["Env"] = serde_json::json!(["TERM=xterm-256color"]);
            if let Some(tamano) = tamano {
                cuerpo["ConsoleSize"] = serde_json::json!([tamano.filas, tamano.columnas]);
            }
        }

        let ruta = format!(
            "{VERSION}/containers/{}/exec",
            segmento_escapado(contenedor)
        );
        let (estado, respuesta) = self.peticion("POST", &ruta, Some(cuerpo)).await?;
        if !estado.is_success() {
            return Err(clasificar_rechazo(&mensaje_de_rechazo(estado, &respuesta)));
        }

        #[derive(Deserialize)]
        struct Creado {
            #[serde(alias = "ID", alias = "id")]
            #[serde(rename = "Id")]
            id: String,
        }
        serde_json::from_slice::<Creado>(&respuesta)
            .map(|creado| creado.id)
            .map_err(|causa| {
                FalloExec::NoDisponible(format!("exec creado sin identificador usable: {causa}"))
            })
    }

    /// Arranca un exec secuestrado sobre una conexión
    /// propia y devuelve el flujo crudo con lo que ya
    /// hubiera llegado tras las cabeceras.
    ///
    /// Se acepta `101` o `200` con el flujo a
    /// continuación, que es lo que las versiones de la
    /// API compat han contestado al secuestro; otra cosa
    /// es rechazo clasificado por su mensaje.
    async fn arrancar(&self, exec: &str, tty: bool) -> Result<(UnixStream, Vec<u8>), FalloExec> {
        let mut flujo = tokio::time::timeout(self.plazo, UnixStream::connect(&self.socket))
            .await
            .map_err(|_| {
                FalloExec::NoDisponible("la API de Podman no aceptó la conexión".to_owned())
            })?
            .map_err(|causa| FalloExec::NoDisponible(causa.to_string()))?;

        let cuerpo = serde_json::json!({ "Detach": false, "Tty": tty }).to_string();
        let peticion = format!(
            "POST {VERSION}/exec/{}/start HTTP/1.1\r\n\
             Host: localhost\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: Upgrade\r\n\
             Upgrade: tcp\r\n\
             \r\n\
             {cuerpo}",
            segmento_escapado(exec),
            cuerpo.len()
        );
        tokio::time::timeout(self.plazo, flujo.write_all(peticion.as_bytes()))
            .await
            .map_err(|_| {
                FalloExec::NoDisponible("la API de Podman no aceptó el arranque".to_owned())
            })?
            .map_err(|causa| FalloExec::NoDisponible(causa.to_string()))?;

        // Cabeceras hasta el doble salto, con tope. Lo que
        // llegue en el mismo trozo tras las cabeceras ya es
        // salida de la tty y se conserva, no se tira.
        let mut recibido = Vec::new();
        let mut trozo = [0_u8; 4096];
        let fin_cabeceras = loop {
            if let Some(posicion) = recibido
                .windows(4)
                .position(|ventana| ventana == b"\r\n\r\n")
            {
                break posicion + 4;
            }
            if recibido.len() > CABECERAS_MAXIMAS {
                return Err(FalloExec::NoDisponible(
                    "las cabeceras del arranque superan el tope aceptado".to_owned(),
                ));
            }
            let leidos = tokio::time::timeout(self.plazo, flujo.read(&mut trozo))
                .await
                .map_err(|_| {
                    FalloExec::NoDisponible("la API de Podman no contestó al arranque".to_owned())
                })?
                .map_err(|causa| FalloExec::NoDisponible(causa.to_string()))?;
            if leidos == 0 {
                return Err(FalloExec::NoDisponible(
                    "la API de Podman cerró sin contestar al arranque".to_owned(),
                ));
            }
            recibido.extend_from_slice(&trozo[..leidos]);
        };

        let cabeceras = String::from_utf8_lossy(&recibido[..fin_cabeceras]).into_owned();
        let estado = cabeceras
            .split_whitespace()
            .nth(1)
            .and_then(|codigo| codigo.parse::<u16>().ok())
            .unwrap_or(0);
        let resto = recibido.split_off(fin_cabeceras);

        if estado == 101 || estado == 200 {
            return Ok((flujo, resto));
        }

        // Rechazo: el cuerpo que ya llegó más lo que falte
        // por llegar, acotado y con plazo corto, solo para
        // clasificar el motivo.
        let mut cuerpo = resto;
        while cuerpo.len() < CUERPO_MAXIMO {
            match tokio::time::timeout(Duration::from_millis(500), flujo.read(&mut trozo)).await {
                Ok(Ok(0)) | Err(_) => break,
                Ok(Ok(leidos)) => cuerpo.extend_from_slice(&trozo[..leidos]),
                Ok(Err(_)) => break,
            }
        }
        let estado_http =
            hyper::StatusCode::from_u16(estado).unwrap_or(hyper::StatusCode::BAD_GATEWAY);
        Err(clasificar_rechazo(&mensaje_de_rechazo(
            estado_http,
            &cuerpo,
        )))
    }

    /// Inspecciona un exec: si sigue corriendo y con qué
    /// código salió.
    async fn inspeccionar(&self, exec: &str) -> Result<(bool, Option<i64>), FalloExec> {
        let ruta = format!("{VERSION}/exec/{}/json", segmento_escapado(exec));
        let (estado, respuesta) = self.peticion("GET", &ruta, None).await?;
        if !estado.is_success() {
            return Err(clasificar_rechazo(&mensaje_de_rechazo(estado, &respuesta)));
        }

        #[derive(Deserialize)]
        struct Inspeccion {
            #[serde(rename = "Running", default)]
            corriendo: bool,
            #[serde(rename = "ExitCode", default)]
            codigo: Option<i64>,
        }
        serde_json::from_slice::<Inspeccion>(&respuesta)
            .map(|inspeccion| (inspeccion.corriendo, inspeccion.codigo))
            .map_err(|causa| {
                FalloExec::NoDisponible(format!("inspección de exec ilegible: {causa}"))
            })
    }

    /// Retira una sesión exec con forzado, matándola si
    /// sigue corriendo. Es la única vía de matar un exec
    /// por API y vive en la superficie libpod; la compat
    /// no la tiene. Best-effort con plazo corto: cerrar
    /// no espera a un Podman que no contesta y un fallo
    /// se registra sin contenido, sin reintento en bucle.
    async fn retirar(&self, exec: &str) {
        let ruta = format!("{VERSION}/libpod/exec/{}/remove", segmento_escapado(exec));
        let cuerpo = serde_json::json!({ "Force": true });
        let interior = InteriorTerminal {
            socket: self.socket.clone(),
            plazo: PLAZO_DE_RETIRADA,
            cliente: Client::builder(TokioExecutor::new()).build(UnixConnector),
        };
        if let Err(fallo) = interior.peticion("POST", &ruta, Some(cuerpo)).await {
            let causa = match fallo {
                FalloExec::Ausente => "la sesión ya no existe".to_owned(),
                FalloExec::Parado => "el contenedor ya no corre".to_owned(),
                FalloExec::NoDisponible(causa) => causa,
            };
            tracing::debug!(causa = %causa, "no se pudo retirar la sesión exec al cerrar");
        }
    }

    /// Prueba una shell candidata con un exec corto sin
    /// tty. `Ok(true)` existe y responde, `Ok(false)` no
    /// está o no sirve y toca la siguiente.
    async fn probar_shell(&self, contenedor: &str, shell: &str) -> Result<bool, FalloExec> {
        let exec = match self
            .crear_exec(contenedor, &[shell, "-c", "exit 0"], false, None)
            .await
        {
            Ok(exec) => exec,
            Err(FalloExec::Ausente) => return Ok(false),
            Err(fallo) => return Err(fallo),
        };

        let (mut flujo, resto) = match self.arrancar(&exec, false).await {
            Ok(par) => par,
            Err(FalloExec::Ausente) => return Ok(false),
            Err(fallo) => return Err(fallo),
        };

        // La salida se descarta con tope: la sonda no
        // debería decir nada y lo que diga no se retiene.
        let mut descartados = resto.len();
        let mut trozo = [0_u8; 4096];
        let espera = async {
            loop {
                match flujo.read(&mut trozo).await {
                    Ok(0) | Err(_) => break true,
                    Ok(leidos) => {
                        descartados += leidos;
                        if descartados > SALIDA_DE_SONDA_MAXIMA {
                            break false;
                        }
                    }
                }
            }
        };
        let termino = tokio::time::timeout(PLAZO_DE_SONDA, espera)
            .await
            .unwrap_or(false);
        drop(flujo);

        if !termino {
            // No respondió a `exit 0`: se retira y no sirve
            // como shell de terminal.
            self.retirar(&exec).await;
            return Ok(false);
        }

        // El código de salida manda. La inspección puede
        // llegar un instante antes de que Podman marque el
        // fin: se espera por condición, no por reloj fijo.
        for _ in 0..20 {
            let (corriendo, codigo) = self.inspeccionar(&exec).await?;
            if !corriendo {
                return Ok(codigo == Some(0));
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        self.retirar(&exec).await;
        Ok(false)
    }

    /// Redimensiona la tty de un exec.
    async fn redimensionar(&self, exec: &str, tamano: TamanoTerminal) -> Result<(), ErrorTerminal> {
        let ruta = format!(
            "{VERSION}/exec/{}/resize?h={}&w={}",
            segmento_escapado(exec),
            tamano.filas,
            tamano.columnas
        );
        let (estado, respuesta) = self
            .peticion("POST", &ruta, None)
            .await
            .map_err(ErrorTerminal::from)?;
        if estado.is_success() {
            return Ok(());
        }
        Err(ErrorTerminal::from(clasificar_rechazo(
            &mensaje_de_rechazo(estado, &respuesta),
        )))
    }
}

/// Un segmento de ruta escapado, como en el resto de
/// clientes: el identificador no viaja crudo.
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

#[async_trait]
impl TerminalPodman for PodmanTerminal {
    async fn comprobar_shell(&self, contenedor: &str) -> Result<String, ErrorTerminal> {
        for shell in SHELLS {
            if self
                .interior
                .probar_shell(contenedor, shell)
                .await
                .map_err(ErrorTerminal::from)?
            {
                return Ok(shell.to_owned());
            }
        }
        Err(ErrorTerminal::SinShell)
    }

    async fn abrir(
        &self,
        contenedor: &str,
        tamano: TamanoTerminal,
    ) -> Result<Box<dyn SesionTerminal>, ErrorTerminal> {
        for shell in SHELLS {
            if !self
                .interior
                .probar_shell(contenedor, shell)
                .await
                .map_err(ErrorTerminal::from)?
            {
                continue;
            }

            let exec = match self
                .interior
                .crear_exec(contenedor, &[shell], true, Some(tamano))
                .await
            {
                Ok(exec) => exec,
                Err(FalloExec::Ausente) => continue,
                Err(fallo) => return Err(ErrorTerminal::from(fallo)),
            };

            let (flujo, resto) = match self.interior.arrancar(&exec, true).await {
                Ok(par) => par,
                Err(FalloExec::Ausente) => continue,
                Err(fallo) => return Err(ErrorTerminal::from(fallo)),
            };

            // El tamaño inicial ya viajó en la creación y
            // se refuerza aquí; si falla, la sesión sigue
            // con el tamaño que tenga y el primer
            // redimensionado del panel lo corrige.
            let _ = self.interior.redimensionar(&exec, tamano).await;

            let (lectura, escritura) = flujo.into_split();
            return Ok(Box::new(SesionReal {
                shell: shell.to_owned(),
                exec,
                interior: self.interior.clone(),
                lectura: Some(lectura),
                escritura: Some(escritura),
                pendiente: resto,
                cerrada: false,
            }));
        }

        Err(ErrorTerminal::SinShell)
    }
}

/// Una sesión real: el flujo secuestrado partido en
/// lectura y escritura, con lo que ya hubiera llegado
/// tras las cabeceras por delante.
struct SesionReal {
    /// La shell elegida de la lista fija.
    shell: String,
    /// El identificador de la sesión exec.
    exec: String,
    /// El interior para redimensionar y retirarse.
    interior: Arc<InteriorTerminal>,
    /// La mitad de lectura de la tty.
    lectura: Option<tokio::net::unix::OwnedReadHalf>,
    /// La mitad de escritura de la tty.
    escritura: Option<tokio::net::unix::OwnedWriteHalf>,
    /// Salida que llegó con las cabeceras y aún no se
    /// entregó al puente.
    pendiente: Vec<u8>,
    /// Si ya se cerró y retiró.
    cerrada: bool,
}

impl fmt::Debug for SesionReal {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        formateador
            .debug_struct("SesionReal")
            .field("shell", &self.shell)
            .finish_non_exhaustive()
    }
}

impl SesionReal {
    /// Suelta el flujo: cerrar la conexión manda fin de
    /// entrada y colgar a la shell.
    fn soltar_flujo(&mut self) {
        self.lectura = None;
        self.escritura = None;
    }
}

impl Drop for SesionReal {
    /// Soltar sin cerrar también mata: el flujo se cierra
    /// al caer y la retirada forzada va en tarea aparte,
    /// sin bloquear a quien suelta.
    fn drop(&mut self) {
        if self.cerrada {
            return;
        }
        self.cerrada = true;
        self.soltar_flujo();
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let interior = self.interior.clone();
            let exec = self.exec.clone();
            runtime.spawn(async move {
                interior.retirar(&exec).await;
            });
        }
    }
}

#[async_trait]
impl SesionTerminal for SesionReal {
    fn shell(&self) -> &str {
        &self.shell
    }

    async fn enviar(&mut self, datos: &[u8]) -> Result<(), ErrorTerminal> {
        let Some(escritura) = &mut self.escritura else {
            return Err(ErrorTerminal::ContenedorParado);
        };
        escritura
            .write_all(datos)
            .await
            .map_err(|_| ErrorTerminal::ContenedorParado)?;
        escritura
            .flush()
            .await
            .map_err(|_| ErrorTerminal::ContenedorParado)
    }

    async fn recibir(&mut self) -> Option<Vec<u8>> {
        if !self.pendiente.is_empty() {
            return Some(std::mem::take(&mut self.pendiente));
        }
        let lectura = self.lectura.as_mut()?;
        let mut trozo = vec![0_u8; TROZO_DE_SALIDA];
        match lectura.read(&mut trozo).await {
            Ok(0) | Err(_) => None,
            Ok(leidos) => {
                trozo.truncate(leidos);
                Some(trozo)
            }
        }
    }

    async fn redimensionar(&mut self, tamano: TamanoTerminal) -> Result<(), ErrorTerminal> {
        self.interior.redimensionar(&self.exec, tamano).await
    }

    async fn cerrar(&mut self) {
        if self.cerrada {
            return;
        }
        self.cerrada = true;
        self.soltar_flujo();
        self.interior.retirar(&self.exec).await;
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{UnixListener, UnixStream};

    use super::super::{ErrorTerminal, TamanoTerminal, TerminalPodman};
    use super::PodmanTerminal;

    /// Cómo finge el Podman de mentira una shell ausente:
    /// rechazando el arranque o saliendo con 127, que son
    /// las dos caras que la sonda tiene que distinguir.
    #[derive(Clone, Copy)]
    enum Ausente {
        /// El arranque contesta 500 con el motivo.
        ArranqueRechazado,
        /// El arranque abre, termina y el código es 127.
        Codigo127,
    }

    /// La configuración del Podman de mentira.
    struct Guion {
        /// Shells que existen en el contenedor fingido.
        presentes: HashSet<String>,
        /// Cómo se finge la ausente.
        ausente: Ausente,
        /// Si crear exec contesta contenedor parado.
        parado: bool,
    }

    /// Lee una petición HTTP entera: cabeceras y cuerpo
    /// según su longitud. El cliente no manda nada más
    /// hasta que se le contesta, así que no se lee de más.
    async fn leer_peticion(flujo: &mut UnixStream) -> String {
        let mut recibido = Vec::new();
        let mut trozo = [0_u8; 4096];
        loop {
            let texto = String::from_utf8_lossy(&recibido).into_owned();
            if let Some(fin) = texto.find("\r\n\r\n") {
                let longitud = texto[..fin]
                    .lines()
                    .find_map(|linea| {
                        linea
                            .to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|valor| valor.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                if recibido.len() >= fin + 4 + longitud {
                    return texto;
                }
            }
            match flujo.read(&mut trozo).await {
                Ok(0) | Err(_) => return String::from_utf8_lossy(&recibido).into_owned(),
                Ok(leidos) => recibido.extend_from_slice(&trozo[..leidos]),
            }
        }
    }

    /// Contesta JSON corto y cierra, como la API compat en
    /// las peticiones que no secuestran.
    async fn contestar(flujo: &mut UnixStream, estado: &str, cuerpo: &str) {
        let respuesta = format!(
            "HTTP/1.1 {estado}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
            cuerpo.len()
        );
        let _ = flujo.write_all(respuesta.as_bytes()).await;
    }

    /// Un Podman de mentira sobre socket efímero que habla
    /// el protocolo de exec fijado y se queda con las
    /// peticiones para poder afirmarlas.
    async fn servidor(guion: Guion) -> (tempfile::TempDir, PathBuf, Arc<Mutex<Vec<String>>>) {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let ruta = dir.path().join("podman.sock");
        let escucha = UnixListener::bind(&ruta).expect("socket de prueba");
        let pedidas = Arc::new(Mutex::new(Vec::new()));
        let destino = pedidas.clone();
        let guion = Arc::new(guion);

        tokio::spawn(async move {
            loop {
                let Ok((mut flujo, _)) = escucha.accept().await else {
                    return;
                };
                let destino = destino.clone();
                let guion = guion.clone();
                tokio::spawn(async move {
                    let peticion = leer_peticion(&mut flujo).await;
                    destino.lock().expect("candado").push(peticion.clone());
                    let linea = peticion.lines().next().unwrap_or_default().to_owned();
                    let cuerpo = peticion
                        .split("\r\n\r\n")
                        .nth(1)
                        .unwrap_or_default()
                        .to_owned();

                    if linea.contains("/containers/") && linea.contains("/exec") {
                        if guion.parado {
                            contestar(
                                &mut flujo,
                                "409 Conflict",
                                "{\"message\":\"container is not running\"}",
                            )
                            .await;
                            return;
                        }
                        let valor: serde_json::Value =
                            serde_json::from_str(&cuerpo).unwrap_or_default();
                        let comando: Vec<String> = valor["Cmd"]
                            .as_array()
                            .map(|lista| {
                                lista
                                    .iter()
                                    .filter_map(|parte| parte.as_str().map(str::to_owned))
                                    .collect()
                            })
                            .unwrap_or_default();
                        let shell = comando
                            .first()
                            .map(|shell| shell.trim_start_matches("/bin/").to_owned())
                            .unwrap_or_default();
                        let tipo = if comando.len() > 1 { "sonda" } else { "sesion" };
                        contestar(
                            &mut flujo,
                            "201 Created",
                            &format!("{{\"Id\":\"{tipo}-{shell}\"}}"),
                        )
                        .await;
                        return;
                    }

                    if linea.contains("/start") {
                        let id = linea.split('/').nth(3).unwrap_or_default().to_owned();
                        let shell = id
                            .split('-')
                            .nth(1)
                            .map(|nombre| format!("/bin/{nombre}"))
                            .unwrap_or_default();
                        if id.starts_with("sonda-") {
                            if guion.presentes.contains(&shell) {
                                contestar(&mut flujo, "200 OK", "").await;
                            } else {
                                match guion.ausente {
                                    Ausente::ArranqueRechazado => {
                                        contestar(
                                            &mut flujo,
                                            "500 Internal Server Error",
                                            "{\"message\":\"executable file not found in $PATH\"}",
                                        )
                                        .await;
                                    }
                                    Ausente::Codigo127 => {
                                        contestar(&mut flujo, "200 OK", "").await;
                                    }
                                }
                            }
                            return;
                        }
                        // Sesión: secuestro con prompt y eco
                        // hasta que el cliente cierre.
                        let _ = flujo
                            .write_all(
                                b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: tcp\r\n\r\nprompt$ ",
                            )
                            .await;
                        let mut trozo = [0_u8; 4096];
                        loop {
                            match flujo.read(&mut trozo).await {
                                Ok(0) | Err(_) => break,
                                Ok(leidos) => {
                                    if flujo.write_all(&trozo[..leidos]).await.is_err() {
                                        break;
                                    }
                                }
                            }
                        }
                        return;
                    }

                    if linea.contains("/json") {
                        let id = linea.split('/').nth(3).unwrap_or_default();
                        let shell = id
                            .split('-')
                            .nth(1)
                            .map(|nombre| format!("/bin/{nombre}"))
                            .unwrap_or_default();
                        let codigo = if guion.presentes.contains(&shell) {
                            0
                        } else {
                            127
                        };
                        contestar(
                            &mut flujo,
                            "200 OK",
                            &format!("{{\"Running\":false,\"ExitCode\":{codigo}}}"),
                        )
                        .await;
                        return;
                    }

                    if linea.contains("/resize") {
                        contestar(&mut flujo, "201 Created", "").await;
                        return;
                    }

                    if linea.contains("/remove") {
                        contestar(&mut flujo, "200 OK", "").await;
                        return;
                    }

                    contestar(&mut flujo, "404 Not Found", "{\"message\":\"no\"}").await;
                });
            }
        });

        (dir, ruta, pedidas)
    }

    /// Espera una condición sobre las peticiones grabadas.
    async fn esperar_peticion(pedidas: &Arc<Mutex<Vec<String>>>, fragmento: &str) {
        tokio::time::timeout(Duration::from_secs(5), async {
            while !pedidas
                .lock()
                .expect("candado")
                .iter()
                .any(|peticion| peticion.contains(fragmento))
            {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("petición no vista: {fragmento}"));
    }

    /// La sonda prueba en orden, la sesión abre con la
    /// primera shell que existe, hace eco, redimensiona y
    /// al cerrar retira el exec con forzado.
    #[tokio::test]
    async fn abre_con_la_primera_shell_que_existe() {
        let (_dir, socket, pedidas) = servidor(Guion {
            presentes: ["/bin/sh".to_owned()].into_iter().collect(),
            ausente: Ausente::ArranqueRechazado,
            parado: false,
        })
        .await;
        let terminal = PodmanTerminal::new(socket);

        let mut sesion = terminal
            .abrir(
                "id-web",
                TamanoTerminal::nuevo(80, 24).expect("dentro de cota"),
            )
            .await
            .expect("abre con sh");
        assert_eq!(sesion.shell(), "/bin/sh");

        let prompt = sesion.recibir().await.expect("prompt");
        assert_eq!(&prompt, b"prompt$ ");
        sesion.enviar(b"ls\n").await.expect("envía");
        let eco = sesion.recibir().await.expect("eco");
        assert_eq!(&eco, b"ls\n");

        sesion
            .redimensionar(TamanoTerminal::nuevo(100, 30).expect("dentro de cota"))
            .await
            .expect("redimensiona");
        sesion.cerrar().await;
        esperar_peticion(&pedidas, "/libpod/exec/sesion-sh/remove").await;

        let todas = pedidas.lock().expect("candado").join("\n---\n");
        assert!(todas.contains("\"/bin/bash\",\"-c\",\"exit 0\""), "{todas}");
        assert!(todas.contains("\"/bin/sh\",\"-c\",\"exit 0\""), "{todas}");
        assert!(todas.contains("\"Cmd\":[\"/bin/sh\"]"), "{todas}");
        assert!(todas.contains("TERM=xterm-256color"), "{todas}");
        assert!(todas.contains("\"ConsoleSize\":[24,80]"), "{todas}");
        assert!(
            !todas.contains("\"User\""),
            "sin usuario declarado: {todas}"
        );
        assert!(todas.contains("\"Privileged\":false"), "{todas}");
        assert!(todas.contains("/resize?h=30&w=100"), "{todas}");
        assert!(todas.contains("\"Force\":true"), "{todas}");
    }

    /// Sin ninguna shell, saliendo con 127: sin shell
    /// dicho y ninguna sesión creada.
    #[tokio::test]
    async fn sin_shell_ninguna_sesion() {
        let (_dir, socket, pedidas) = servidor(Guion {
            presentes: HashSet::new(),
            ausente: Ausente::Codigo127,
            parado: false,
        })
        .await;
        let terminal = PodmanTerminal::new(socket);

        let error = terminal
            .abrir("id-web", TamanoTerminal::default())
            .await
            .expect_err("sin shell no abre");
        assert!(matches!(error, ErrorTerminal::SinShell), "{error}");

        let todas = pedidas.lock().expect("candado").join("\n---\n");
        for shell in ["/bin/bash", "/bin/sh", "/bin/ash"] {
            assert!(todas.contains(&format!("\"{shell}\",\"-c\"")), "{todas}");
        }
        assert!(
            !todas.contains("ConsoleSize"),
            "ninguna sesión creada: {todas}"
        );
    }

    /// Contenedor parado al crear: parado dicho, sin
    /// seguir probando shells.
    #[tokio::test]
    async fn parado_al_crear_se_dice() {
        let (_dir, socket, pedidas) = servidor(Guion {
            presentes: ["/bin/sh".to_owned()].into_iter().collect(),
            ausente: Ausente::Codigo127,
            parado: true,
        })
        .await;
        let terminal = PodmanTerminal::new(socket);

        let error = terminal
            .abrir("id-web", TamanoTerminal::default())
            .await
            .expect_err("parado no abre");
        assert!(matches!(error, ErrorTerminal::ContenedorParado), "{error}");
        assert_eq!(pedidas.lock().expect("candado").len(), 1);
    }

    /// Socket caído: no disponible, sin publicar la ruta
    /// en el desenlace que viaja al cliente.
    #[tokio::test]
    async fn socket_caido_no_disponible() {
        let terminal = PodmanTerminal::new(PathBuf::from("/no/existe/podman.sock"));

        let error = terminal
            .abrir("id-web", TamanoTerminal::default())
            .await
            .expect_err("sin socket no abre");
        assert!(matches!(error, ErrorTerminal::NoDisponible(_)), "{error}");
    }

    /// Soltar sin cerrar también retira el exec: no queda
    /// shell huérfana.
    #[tokio::test]
    async fn soltar_sin_cerrar_retira() {
        let (_dir, socket, pedidas) = servidor(Guion {
            presentes: ["/bin/ash".to_owned()].into_iter().collect(),
            ausente: Ausente::Codigo127,
            parado: false,
        })
        .await;
        let terminal = PodmanTerminal::new(socket);

        let sesion = terminal
            .abrir("id-web", TamanoTerminal::default())
            .await
            .expect("abre con ash");
        assert_eq!(sesion.shell(), "/bin/ash");
        drop(sesion);

        esperar_peticion(&pedidas, "/libpod/exec/sesion-ash/remove").await;
    }
}

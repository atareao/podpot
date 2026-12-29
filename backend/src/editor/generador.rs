//! El puerto de validación con el generador Quadlet.
//!
//! La primera CLI canónica del backend: el generador de Podman en
//! `--dryrun` es el único juez de si un candidato es un Quadlet
//! válido, porque reimplementar su parser sería crear una segunda
//! verdad que se desincroniza cuando Podman evolucione. Se invoca con
//! argumentos separados, sin shell, con plazo y salida acotada, y
//! apuntado a un temporal con la raíz entera y el candidato
//! sustituido: un Quadlet que referencia a un vecino solo valida
//! junto a él.
//!
//! Sin generador alcanzable no se guarda ningún Quadlet. Es un estado
//! declarado, no un error de arranque: abrir y leer sigue
//! funcionando y guardar se bloquea con el motivo.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;
use tokio::io::AsyncReadExt;

use super::EditorError;
use crate::systemd::QUADLET_EXTENSIONS;

/// Las rutas conocidas del generador de usuario, en orden de búsqueda.
///
/// El generador de usuario y el de sistema son el mismo binario con
/// distinto nombre según la distribución; con `--user` juzga los
/// Quadlets rootless en los dos casos.
pub const RUTAS_CONOCIDAS: &[&str] = &[
    "/usr/lib/systemd/user-generators/podman-user-generator",
    "/usr/lib/systemd/system-generators/podman-system-generator",
    "/usr/libexec/podman/quadlet",
];

/// Cuánto se espera al generador antes de darlo por no alcanzable.
const PLAZO: Duration = Duration::from_secs(10);

/// Cuánto se captura de cada flujo del generador.
const CAPTURA_MAXIMA: u64 = 64 * 1024;

/// Cuánta salida del generador se enseña a quien guarda: la cola.
const SALIDA_ENSENADA: usize = 8 * 1024;

/// El contexto de validación entero no puede crecer sin límite: la
/// raíz se copia a un temporal y una raíz desmedida se declara no
/// alcanzable en vez de validar a medias.
const CONTEXTO_MAXIMO: u64 = 16 * 1024 * 1024;

/// El estado del generador tal como lo enseña la API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoGenerador {
    /// Si hay un binario generador alcanzable.
    pub available: bool,
    /// La ruta que valida, o la declarada que falta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Por qué no está alcanzable, si no lo está.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Las rutas buscadas cuando no hay ninguna.
    pub searched_paths: Vec<String>,
}

/// El puerto de validación: lo único que el pipeline conoce del
/// generador.
#[async_trait]
pub trait ValidadorQuadlet: Send + Sync + fmt::Debug {
    /// El estado del generador, para enseñarlo al abrir.
    fn estado(&self) -> EstadoGenerador;

    /// Valida el candidato en el contexto de la raíz.
    ///
    /// `Ok` si el generador lo acepta junto a sus vecinos,
    /// [`EditorError::NoValida`] con su salida si lo rechaza y
    /// [`EditorError::GeneradorNoAlcanzable`] si no hay generador que
    /// juzgue o el contexto no se puede preparar.
    async fn validar(
        &self,
        raiz: &Path,
        file_name: &str,
        contenido: &str,
    ) -> Result<(), EditorError>;

    /// Valida un conjunto de candidatos como el estado que va a
    /// existir: todos sustituidos a la vez.
    ///
    /// El defecto valida de uno en uno nombrando el que rechaza; la
    /// implementación real lo hace en un mismo contexto y una sola
    /// invocación, porque validar contra el disco viejo juzgaría un
    /// estado que nunca va a existir.
    async fn validar_conjunto(
        &self,
        raiz: &Path,
        candidatos: &[(String, String)],
    ) -> Result<(), EditorError> {
        for (file_name, contenido) in candidatos {
            if let Err(error) = self.validar(raiz, file_name, contenido).await {
                return Err(match error {
                    EditorError::NoValida {
                        salida,
                        file_name: None,
                    } => EditorError::NoValida {
                        salida,
                        file_name: Some(file_name.clone()),
                    },
                    otro => otro,
                });
            }
        }
        Ok(())
    }
}

/// La implementación real: el binario generador por CLI.
#[derive(Debug)]
pub struct GeneradorQuadlet {
    /// La ruta declarada por configuración, si se declaró.
    declarada: Option<PathBuf>,
    /// La ruta que valida de verdad, si alguna existe.
    ruta: Option<PathBuf>,
    /// El HOME del despliegue, para el entorno del generador.
    home: Option<PathBuf>,
    /// El directorio de ejecución del despliegue, si se conoce.
    runtime: Option<PathBuf>,
}

impl GeneradorQuadlet {
    /// Compone el generador desde la configuración resuelta.
    ///
    /// Con ruta declarada manda ella, exista o no: si falta, el
    /// estado es no alcanzable con esa ruta, sin caer a otra en
    /// silencio. Sin declarada se buscan las rutas conocidas y la
    /// primera que existe es la que valida.
    pub fn new(
        declarada: Option<PathBuf>,
        home: Option<PathBuf>,
        runtime: Option<PathBuf>,
    ) -> Self {
        let ruta = match &declarada {
            Some(ruta) => ruta.is_file().then(|| ruta.clone()),
            None => RUTAS_CONOCIDAS
                .iter()
                .map(PathBuf::from)
                .find(|ruta| ruta.is_file()),
        };

        Self {
            declarada,
            ruta,
            home,
            runtime,
        }
    }

    /// El error de no alcanzable con el motivo y las rutas buscadas.
    fn no_alcanzable(&self, motivo: String) -> EditorError {
        EditorError::GeneradorNoAlcanzable {
            motivo,
            ruta: self.declarada.clone(),
            buscadas: self.buscadas(),
        }
    }

    /// Las rutas que se buscaron o la declarada.
    fn buscadas(&self) -> Vec<PathBuf> {
        match &self.declarada {
            Some(ruta) => vec![ruta.clone()],
            None => RUTAS_CONOCIDAS.iter().map(PathBuf::from).collect(),
        }
    }
}

impl GeneradorQuadlet {
    /// Juzga los candidatos en un mismo contexto: la raíz entera con
    /// todos sustituidos y una sola invocación `--dryrun`.
    ///
    /// El código de salida no basta: el generador sale con cero
    /// también cuando no parsea ningún archivo del directorio. Se
    /// exige además el bloque de la unidad esperada de cada
    /// candidato: sin él, ese candidato no se juzgó y no se guarda,
    /// y el rechazo lo nombra.
    async fn juzgar(
        &self,
        raiz: &Path,
        candidatos: &[(String, String)],
    ) -> Result<(), EditorError> {
        let Some(ruta) = &self.ruta else {
            return Err(self.no_alcanzable(
                "el generador Quadlet no está alcanzable: montar el del anfitrión \
                 y declarar PODPOT_QUADLET_GENERATOR para poder guardar"
                    .to_owned(),
            ));
        };

        let contexto = preparar_contexto(raiz, candidatos)
            .await
            .map_err(|motivo| self.no_alcanzable(motivo))?;

        let mut comando = tokio::process::Command::new(ruta);
        comando
            .args(["--user", "--dryrun"])
            .env_clear()
            .env("QUADLET_UNIT_DIRS", contexto.ruta())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(home) = &self.home {
            comando.env("HOME", home);
        }
        if let Some(runtime) = &self.runtime {
            comando.env("XDG_RUNTIME_DIR", runtime);
        }
        if let Some(path) = std::env::var_os("PATH") {
            comando.env("PATH", path);
        }

        let mut hijo = comando.spawn().map_err(|causa| {
            self.no_alcanzable(format!("no se pudo ejecutar el generador Quadlet: {causa}"))
        })?;

        let salida = hijo.stdout.take().map(leer_acotado);
        let errores = hijo.stderr.take().map(leer_acotado);
        let salida = tokio::spawn(async move {
            match salida {
                Some(futuro) => futuro.await,
                None => Vec::new(),
            }
        });
        let errores = tokio::spawn(async move {
            match errores {
                Some(futuro) => futuro.await,
                None => Vec::new(),
            }
        });

        let estado = match tokio::time::timeout(PLAZO, hijo.wait()).await {
            Ok(Ok(estado)) => estado,
            Ok(Err(causa)) => {
                salida.abort();
                errores.abort();
                return Err(self.no_alcanzable(format!(
                    "el generador Quadlet no terminó de forma usable: {causa}"
                )));
            }
            Err(_) => {
                let _ = hijo.kill().await;
                salida.abort();
                errores.abort();
                return Err(self.no_alcanzable(format!(
                    "el generador Quadlet no contestó en {} segundos",
                    PLAZO.as_secs()
                )));
            }
        };

        let salida = salida.await.unwrap_or_default();
        let errores = errores.await.unwrap_or_default();

        if !estado.success() {
            return Err(EditorError::NoValida {
                salida: salida_ensenada(&errores, &salida),
                file_name: None,
            });
        }
        for (file_name, contenido) in candidatos {
            if !genero_la_unidad(&salida, file_name, contenido) {
                return Err(EditorError::NoValida {
                    salida: format!(
                        "el generador no generó la unidad esperada de {file_name}\n{}",
                        salida_ensenada(&errores, &salida)
                    ),
                    file_name: Some(file_name.clone()),
                });
            }
        }
        Ok(())
    }
}

#[async_trait]
impl ValidadorQuadlet for GeneradorQuadlet {
    fn estado(&self) -> EstadoGenerador {
        match &self.ruta {
            Some(ruta) => EstadoGenerador {
                available: true,
                path: Some(ruta.display().to_string()),
                message: None,
                searched_paths: Vec::new(),
            },
            None => EstadoGenerador {
                available: false,
                path: self
                    .declarada
                    .as_ref()
                    .map(|ruta| ruta.display().to_string()),
                message: Some(
                    "el generador Quadlet no está alcanzable: montar el del \
                     anfitrión y declarar PODPOT_QUADLET_GENERATOR para poder guardar"
                        .to_owned(),
                ),
                searched_paths: self
                    .buscadas()
                    .iter()
                    .map(|ruta| ruta.display().to_string())
                    .collect(),
            },
        }
    }

    async fn validar(
        &self,
        raiz: &Path,
        file_name: &str,
        contenido: &str,
    ) -> Result<(), EditorError> {
        self.juzgar(raiz, &[(file_name.to_owned(), contenido.to_owned())])
            .await
    }

    async fn validar_conjunto(
        &self,
        raiz: &Path,
        candidatos: &[(String, String)],
    ) -> Result<(), EditorError> {
        self.juzgar(raiz, candidatos).await
    }
}

/// Si la salida del generador trae el bloque de la unidad esperada.
///
/// En `--dryrun` cada unidad generada se imprime como
/// `---<unidad>---`. La esperada sale de `ServiceName=` si el
/// candidato lo declara —sin sufijo se completa con `.service`, como
/// hace el modelo— o del sufijo por tipo.
fn genero_la_unidad(salida: &[u8], file_name: &str, contenido: &str) -> bool {
    let esperada = unidad_esperada(file_name, contenido);
    let cabecera = format!("---{esperada}---");
    String::from_utf8_lossy(salida)
        .lines()
        .any(|linea| linea.trim() == cabecera)
}

/// La unidad que el generador tiene que generar para el candidato.
fn unidad_esperada(file_name: &str, contenido: &str) -> String {
    let mut en_install = false;
    for linea in contenido.lines() {
        let linea = linea.trim();
        if linea.starts_with('[') {
            en_install = linea == "[Install]";
            continue;
        }
        if en_install && let Some(nombre) = linea.strip_prefix("ServiceName=") {
            let nombre = nombre.trim();
            if !nombre.is_empty() {
                return if nombre.contains('.') {
                    nombre.to_owned()
                } else {
                    format!("{nombre}.service")
                };
            }
        }
    }

    let (stem, extension) = file_name.rsplit_once('.').unwrap_or((file_name, ""));
    match extension {
        "container" => format!("{stem}.service"),
        otra => format!("{stem}-{otra}.service"),
    }
}

/// Lee un flujo hasta el tope de captura, sin dejar que un generador
/// locuaz llene la memoria del proceso.
async fn leer_acotado(flujo: impl tokio::io::AsyncRead + Unpin) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = flujo.take(CAPTURA_MAXIMA).read_to_end(&mut bytes).await;
    bytes
}

/// La salida que se enseña: errores primero y la cola recortada.
///
/// El generador imprime las unidades generadas por un flujo y los
/// mensajes por el otro; el error que importa suele ir al final. Se
/// enseña la cola con marca de recorte, nunca entera.
fn salida_ensenada(errores: &[u8], salida: &[u8]) -> String {
    let mut texto = String::from_utf8_lossy(errores).into_owned();
    if !salida.is_empty() {
        if !texto.is_empty() && !texto.ends_with('\n') {
            texto.push('\n');
        }
        texto.push_str(&String::from_utf8_lossy(salida));
    }
    let texto = texto.trim_end().to_owned();

    if texto.len() <= SALIDA_ENSENADA {
        return texto;
    }

    let mut inicio = texto.len() - SALIDA_ENSENADA;
    while !texto.is_char_boundary(inicio) {
        inicio += 1;
    }
    format!("[salida recortada]\n{}", &texto[inicio..])
}

/// El directorio temporal de contexto, borrado al caer.
struct Contexto {
    ruta: PathBuf,
}

impl Contexto {
    fn ruta(&self) -> &Path {
        &self.ruta
    }
}

impl Drop for Contexto {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.ruta);
    }
}

/// Prepara el temporal con la raíz y los candidatos sustituidos.
///
/// Copia los archivos regulares con extensión Quadlet del primer
/// nivel —un vecino que es enlace a archivo regular se copia por su
/// contenido, como lo lee el descubrimiento— y escribe cada
/// candidato encima o nuevo. Todo con permisos cerrados: el
/// contexto puede llevar secretos escritos en los Quadlets.
async fn preparar_contexto(
    raiz: &Path,
    candidatos: &[(String, String)],
) -> Result<Contexto, String> {
    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    let ruta = std::env::temp_dir().join(format!(
        "podpot-editor-{}-{}",
        std::process::id(),
        CONTADOR.fetch_add(1, Ordering::SeqCst)
    ));
    tokio::fs::create_dir(&ruta)
        .await
        .map_err(|causa| format!("no se pudo preparar el contexto de validación: {causa}"))?;
    let contexto = Contexto { ruta };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = tokio::fs::set_permissions(contexto.ruta(), std::fs::Permissions::from_mode(0o700))
            .await;
    }

    let mut total: u64 = candidatos
        .iter()
        .map(|(_, contenido)| contenido.len() as u64)
        .sum();
    match tokio::fs::read_dir(raiz).await {
        Ok(mut entradas) => {
            let mut nombres: Vec<String> = Vec::new();
            while let Some(entrada) = entradas
                .next_entry()
                .await
                .map_err(|causa| format!("no se pudo leer la raíz de Quadlets: {causa}"))?
            {
                if let Some(nombre) = entrada.file_name().to_str().map(str::to_owned) {
                    nombres.push(nombre);
                }
            }
            nombres.sort();

            for nombre in nombres {
                if candidatos.iter().any(|(candidato, _)| *candidato == nombre)
                    || !QUADLET_EXTENSIONS
                        .iter()
                        .any(|extension| nombre.ends_with(extension))
                {
                    continue;
                }
                let origen = raiz.join(&nombre);
                // Un vecino que no es archivo regular —directorio,
                // enlace roto, fifo— no se copia: el generador de la
                // recarga real tampoco lo leería como Quadlet.
                let Ok(metadatos) = tokio::fs::metadata(&origen).await else {
                    continue;
                };
                if !metadatos.is_file() {
                    continue;
                }
                total = total.saturating_add(metadatos.len());
                if total > CONTEXTO_MAXIMO {
                    return Err(
                        "la raíz de Quadlets es demasiado grande para validar en contexto"
                            .to_owned(),
                    );
                }
                let bytes = tokio::fs::read(&origen).await.map_err(|causa| {
                    format!("no se pudo copiar un vecino al contexto de validación: {causa}")
                })?;
                escribir_cerrado(&contexto.ruta().join(&nombre), &bytes).await?;
            }
        }
        // Sin raíz todavía —crear el primer Quadlet— el contexto son
        // solo los candidatos.
        Err(causa) if causa.kind() == std::io::ErrorKind::NotFound => {}
        Err(causa) => {
            return Err(format!("no se pudo leer la raíz de Quadlets: {causa}"));
        }
    }

    for (file_name, contenido) in candidatos {
        escribir_cerrado(&contexto.ruta().join(file_name), contenido.as_bytes()).await?;
    }
    Ok(contexto)
}

/// Escribe un archivo del contexto naciendo `0600`.
async fn escribir_cerrado(destino: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut opciones = tokio::fs::OpenOptions::new();
    opciones.write(true).create_new(true);
    #[cfg(unix)]
    opciones.mode(0o600);

    let mut fichero = opciones
        .open(destino)
        .await
        .map_err(|causa| format!("no se pudo preparar el contexto de validación: {causa}"))?;
    tokio::io::AsyncWriteExt::write_all(&mut fichero, bytes)
        .await
        .map_err(|causa| format!("no se pudo preparar el contexto de validación: {causa}"))
}

/// El doble del generador: solo en tests, como el de Podman.
///
/// Valida, rechaza con la salida que se le dé o se declara no
/// alcanzable, y apunta cada llamada con los vecinos que había en la
/// raíz para medir que la validación es en contexto.
#[cfg(test)]
pub mod fake {
    use std::path::Path;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering};

    use async_trait::async_trait;

    use super::{EstadoGenerador, ValidadorQuadlet};
    use crate::editor::EditorError;

    /// Cómo contesta el doble.
    #[derive(Debug, Clone)]
    enum Modo {
        Valida,
        Rechaza(String),
        /// Rechaza solo el candidato de ese archivo, con su salida:
        /// para medir que un conjunto no escribe ninguno.
        RechazaEn(String, String),
        NoAlcanzable,
    }

    /// Un generador en memoria que contesta lo que se le programó.
    #[derive(Debug)]
    pub struct FakeGenerador {
        modo: Modo,
        llamadas: AtomicU32,
        contextos: Mutex<Vec<Vec<String>>>,
        conjuntos: Mutex<Vec<Vec<String>>>,
    }

    impl FakeGenerador {
        /// Un doble que acepta todo candidato.
        pub fn valida() -> Self {
            Self::con(Modo::Valida)
        }

        /// Un doble que rechaza con la salida dada.
        pub fn rechaza(salida: &str) -> Self {
            Self::con(Modo::Rechaza(salida.to_owned()))
        }

        /// Un doble que rechaza el candidato de un archivo concreto.
        pub fn rechaza_en(file_name: &str, salida: &str) -> Self {
            Self::con(Modo::RechazaEn(file_name.to_owned(), salida.to_owned()))
        }

        /// Un doble sin generador alcanzable.
        pub fn no_alcanzable() -> Self {
            Self::con(Modo::NoAlcanzable)
        }

        fn con(modo: Modo) -> Self {
            Self {
                modo,
                llamadas: AtomicU32::new(0),
                contextos: Mutex::new(Vec::new()),
                conjuntos: Mutex::new(Vec::new()),
            }
        }

        /// Cuántas validaciones se le han pedido.
        pub fn llamadas(&self) -> u32 {
            self.llamadas.load(Ordering::SeqCst)
        }

        /// Los nombres que había en la raíz en cada validación.
        pub fn contextos(&self) -> Vec<Vec<String>> {
            self.contextos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .clone()
        }

        /// Los archivos de cada conjunto validado de una vez.
        pub fn conjuntos(&self) -> Vec<Vec<String>> {
            self.conjuntos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .clone()
        }

        /// El desenlace programado para un candidato concreto.
        fn desenlace(&self, file_name: &str) -> Result<(), EditorError> {
            match &self.modo {
                Modo::Valida => Ok(()),
                Modo::Rechaza(salida) => Err(EditorError::NoValida {
                    salida: salida.clone(),
                    file_name: Some(file_name.to_owned()),
                }),
                Modo::RechazaEn(rechazado, salida) if rechazado == file_name => {
                    Err(EditorError::NoValida {
                        salida: salida.clone(),
                        file_name: Some(file_name.to_owned()),
                    })
                }
                Modo::RechazaEn(_, _) => Ok(()),
                Modo::NoAlcanzable => Err(EditorError::GeneradorNoAlcanzable {
                    motivo: "el generador Quadlet no está alcanzable".to_owned(),
                    ruta: None,
                    buscadas: vec!["/ruta/buscada/podman-user-generator".into()],
                }),
            }
        }
    }

    #[async_trait]
    impl ValidadorQuadlet for FakeGenerador {
        fn estado(&self) -> EstadoGenerador {
            match self.modo {
                Modo::NoAlcanzable => EstadoGenerador {
                    available: false,
                    path: None,
                    message: Some("el generador Quadlet no está alcanzable".to_owned()),
                    searched_paths: vec!["/ruta/buscada/podman-user-generator".to_owned()],
                },
                _ => EstadoGenerador {
                    available: true,
                    path: Some("/ruta/de/prueba/podman-user-generator".to_owned()),
                    message: None,
                    searched_paths: Vec::new(),
                },
            }
        }

        async fn validar(
            &self,
            raiz: &Path,
            file_name: &str,
            _contenido: &str,
        ) -> Result<(), EditorError> {
            self.llamadas.fetch_add(1, Ordering::SeqCst);

            let mut nombres: Vec<String> = std::fs::read_dir(raiz)
                .map(|entradas| {
                    entradas
                        .filter_map(|entrada| entrada.ok())
                        .filter_map(|entrada| entrada.file_name().into_string().ok())
                        .collect()
                })
                .unwrap_or_default();
            nombres.sort();
            self.contextos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .push(nombres);

            self.desenlace(file_name)
        }

        async fn validar_conjunto(
            &self,
            raiz: &Path,
            candidatos: &[(String, String)],
        ) -> Result<(), EditorError> {
            // Una sola llamada de conjunto, como la implementación
            // real: los candidatos se apuntan juntos.
            self.llamadas.fetch_add(1, Ordering::SeqCst);
            let mut nombres: Vec<String> = std::fs::read_dir(raiz)
                .map(|entradas| {
                    entradas
                        .filter_map(|entrada| entrada.ok())
                        .filter_map(|entrada| entrada.file_name().into_string().ok())
                        .collect()
                })
                .unwrap_or_default();
            nombres.sort();
            self.contextos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .push(nombres);
            self.conjuntos
                .lock()
                .unwrap_or_else(|envenenado| envenenado.into_inner())
                .push(
                    candidatos
                        .iter()
                        .map(|(file_name, _)| file_name.clone())
                        .collect(),
                );
            for (file_name, _) in candidatos {
                self.desenlace(file_name)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{genero_la_unidad, salida_ensenada};

    /// La salida enseñada es la cola recortada con su marca, y los
    /// errores van delante de la salida normal.
    #[test]
    fn la_salida_se_recorta_por_la_cola() {
        let errores = "error del generador\n".as_bytes();
        let salida = "x".repeat(20_000);
        let ensenada = salida_ensenada(errores, salida.as_bytes());

        assert!(ensenada.starts_with("[salida recortada]"), "{ensenada}");
        assert!(ensenada.len() < 9_000, "{}", ensenada.len());
        assert!(ensenada.ends_with('x'), "{ensenada}");
    }

    /// La salida tiene que traer el bloque de la unidad esperada:
    /// salir con cero sin generarla no valida nada.
    #[test]
    fn se_exige_el_bloque_de_la_unidad_esperada() {
        let salida = b"---web.service---\n[Service]\n";
        assert!(genero_la_unidad(salida, "web.container", "[Container]\n"));
        assert!(!genero_la_unidad(b"", "web.container", "[Container]\n"));
        assert!(!genero_la_unidad(
            b"---otra.service---\n",
            "web.container",
            "[Container]\n"
        ));
        // Con ServiceName= manda el nombre declarado.
        let contenido = "[Container]\nImage=nginx\n\n[Install]\nServiceName=web-publica\n";
        assert!(genero_la_unidad(
            b"---web-publica.service---\n",
            "web.container",
            contenido
        ));
        // Y el sufijo por tipo para recursos.
        assert!(genero_la_unidad(
            b"---datos-volume.service---\n",
            "datos.volume",
            "[Volume]\n"
        ));
    }

    /// Una salida corta se enseña entera, errores primero.
    #[test]
    fn la_salida_corta_se_ensena_entera() {
        assert_eq!(
            salida_ensenada(b"fallo\n", b"unidad generada\n"),
            "fallo\nunidad generada"
        );
    }
}

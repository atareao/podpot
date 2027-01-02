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
//! funcionando y guardar se bloquea con el motivo y el montaje
//! exacto. El generador es el del anfitrión montado, nunca uno
//! empaquetado: al arrancar se le pide la versión sin efectos y
//! se enseña, porque un generador de otra versión juzgando claves
//! que el servidor no conoce —o al revés— se dice, no se disimula.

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

/// Cuánto se captura de la sonda de versión. La validación
/// no captura así: drena en flujo, porque con la raíz entera
/// en contexto la salida pasa de largo cualquier prefijo.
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
    /// Quién manda la ruta: `declared`, `detected` o `none`.
    pub source: String,
    /// La versión leída en la sonda de arranque, si se leyó.
    /// Sin ella es desconocida dicha, no compatibilidad supuesta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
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
    /// El desenlace de la sonda de versión de arranque.
    sonda: std::sync::RwLock<Sonda>,
}

/// Lo que la sonda de versión aprendió al arrancar.
#[derive(Debug, Default)]
struct Sonda {
    /// La versión leída, si la salida traía una legible.
    version: Option<String>,
    /// Por qué no corre dentro, si no corre: guardar se
    /// bloquea con este motivo y el montaje exacto.
    error: Option<String>,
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
            sonda: std::sync::RwLock::new(Sonda::default()),
        }
    }

    /// La sonda de arranque: pedir la versión sin efectos.
    ///
    /// Salida sin versión legible es desconocida dicha y el
    /// generador sigue disponible —un generador viejo puede
    /// rechazar la bandera y juzgar bien en `--dryrun`—. Si
    /// no se puede ejecutar o el cargador dinámico lo tumba
    /// por librerías, no está alcanzable: el montado no corre
    /// dentro y guardar se bloquea con el error.
    pub async fn detectar(&self) {
        let Some(ruta) = &self.ruta else {
            return;
        };
        let desenlace = sondear_version(ruta).await;
        let mut sonda = self
            .sonda
            .write()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        match desenlace {
            Ok(version) => sonda.version = version,
            Err(motivo) => sonda.error = Some(motivo),
        }
    }

    /// El mensaje de sin generador con el montaje exacto.
    fn mensaje_sin_generador(&self) -> String {
        match &self.declarada {
            Some(ruta) => format!(
                "el generador Quadlet declarado en {} no existe dentro del contenedor: monta Volume={}:{}:ro en el Quadlet de podpot o corrige PODPOT_QUADLET_GENERATOR; la declarada manda y no se cae a otra ruta en silencio. Sin generador alcanzable el editor queda en solo lectura",
                ruta.display(),
                ruta.display(),
                ruta.display()
            ),
            None => format!(
                "el generador Quadlet no está alcanzable: monta el del anfitrión en solo lectura en la ruta que tu distribución tenga —{}— y declara PODPOT_QUADLET_GENERATOR con esa ruta si no es una conocida. Sin generador alcanzable el editor queda en solo lectura",
                RUTAS_CONOCIDAS
                    .iter()
                    .map(|ruta| format!("Volume={ruta}:{ruta}:ro"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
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
            return Err(self.no_alcanzable(self.mensaje_sin_generador()));
        };
        if let Some(error) = &self
            .sonda
            .read()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .error
        {
            return Err(self.no_alcanzable(error.clone()));
        }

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
            self.no_alcanzable(format!(
                "no se pudo ejecutar el generador Quadlet en {}: {causa}. Revisa el montaje Volume={}:{}:ro y que el binario corra dentro de la imagen",
                ruta.display(),
                ruta.display(),
                ruta.display()
            ))
        })?;

        // Drenaje en flujo de ambos flujos: el --dryrun imprime
        // la unidad de cada archivo de la raíz y el bloque del
        // candidato puede caer mucho más allá de cualquier
        // prefijo acotado. Dejar de leer además bloquearía al
        // generador en el tubo o lo mataría por tubo roto.
        let cabeceras: Vec<String> = candidatos
            .iter()
            .map(|(file_name, contenido)| {
                format!("---{}---", unidad_esperada(file_name, contenido))
            })
            .collect();
        let salida = hijo.stdout.take().map(|flujo| drenar(flujo, cabeceras));
        let errores = hijo.stderr.take().map(|flujo| drenar(flujo, Vec::new()));
        let salida = tokio::spawn(async move {
            match salida {
                Some(futuro) => futuro.await,
                None => SalidaFlujo::default(),
            }
        });
        let errores = tokio::spawn(async move {
            match errores {
                Some(futuro) => futuro.await,
                None => SalidaFlujo::default(),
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
        for (indice, (file_name, _)) in candidatos.iter().enumerate() {
            if !salida.encontradas.get(indice).copied().unwrap_or(false) {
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
        let sonda = self
            .sonda
            .read()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        let source = if self.declarada.is_some() {
            "declared"
        } else if self.ruta.is_some() {
            "detected"
        } else {
            "none"
        }
        .to_owned();
        match (&self.ruta, &sonda.error) {
            (Some(ruta), None) => EstadoGenerador {
                available: true,
                path: Some(ruta.display().to_string()),
                message: None,
                searched_paths: Vec::new(),
                source,
                version: sonda.version.clone(),
            },
            (Some(ruta), Some(error)) => EstadoGenerador {
                available: false,
                path: Some(ruta.display().to_string()),
                message: Some(error.clone()),
                searched_paths: vec![ruta.display().to_string()],
                source,
                version: None,
            },
            (None, _) => EstadoGenerador {
                available: false,
                path: self
                    .declarada
                    .as_ref()
                    .map(|ruta| ruta.display().to_string()),
                message: Some(self.mensaje_sin_generador()),
                searched_paths: self
                    .buscadas()
                    .iter()
                    .map(|ruta| ruta.display().to_string())
                    .collect(),
                source,
                version: None,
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

/// Pide la versión al generador sin efectos, con plazo corto.
///
/// `Ok(Some)` con la versión leída, `Ok(None)` si corre pero
/// su salida no trae una legible y `Err` con el motivo si no
/// corre dentro —ejecución imposible, plazo o cargador
/// dinámico sin librerías—.
async fn sondear_version(ruta: &Path) -> Result<Option<String>, String> {
    let mut comando = tokio::process::Command::new(ruta);
    comando
        .arg("-version")
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut hijo = comando.spawn().map_err(|causa| {
        format!(
            "el generador Quadlet montado en {} no corre dentro del contenedor: {causa}. Revisa el montaje Volume={}:{}:ro y casa la distribución del anfitrión con la imagen base; sin generador que corra el editor queda en solo lectura",
            ruta.display(),
            ruta.display(),
            ruta.display()
        )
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
    let estado = match tokio::time::timeout(Duration::from_secs(2), hijo.wait()).await {
        Ok(Ok(estado)) => estado,
        Ok(Err(causa)) => {
            salida.abort();
            errores.abort();
            return Err(format!(
                "el generador Quadlet montado en {} no terminó de forma usable al pedirle la versión: {causa}; el editor queda en solo lectura",
                ruta.display()
            ));
        }
        Err(_) => {
            let _ = hijo.kill().await;
            salida.abort();
            errores.abort();
            return Err(format!(
                "el generador Quadlet montado en {} no contestó a la sonda de versión en 2 segundos; el editor queda en solo lectura",
                ruta.display()
            ));
        }
    };
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&salida.await.unwrap_or_default()),
        String::from_utf8_lossy(&errores.await.unwrap_or_default())
    );
    if let Some(version) = crate::despliegue::version_de_texto(&texto) {
        return Ok(Some(version));
    }
    // Sin versión legible: si el cargador dinámico lo tumbó,
    // no corre dentro; si solo rechazó la bandera, juzgará
    // en --dryrun y la versión queda desconocida dicha.
    let cargador = [
        "error while loading shared libraries",
        "cannot open shared object",
        "GLIBC_",
        "version `GLIBC",
    ];
    if !estado.success() && cargador.iter().any(|marca| texto.contains(marca)) {
        return Err(format!(
            "el generador Quadlet montado en {} no corre dentro del contenedor por librerías: {}. Casa la distribución del anfitrión con la imagen base; sin generador que corra el editor queda en solo lectura",
            ruta.display(),
            texto.trim().lines().next().unwrap_or_default()
        ));
    }
    Ok(None)
}

/// Lo que el drenaje de un flujo conserva: la cola para
/// enseñar, si hubo recorte y qué cabeceras aparecieron.
#[derive(Debug, Default)]
struct SalidaFlujo {
    cola: Vec<u8>,
    recortada: bool,
    encontradas: Vec<bool>,
}

/// Drena un flujo entero sin guardarlo: busca las cabeceras
/// línea a línea y conserva solo la cola enseñable.
///
/// La línea parcial se acota: una cabecera es corta y una
/// línea desmesurada se descarta hasta el salto sin crecer.
async fn drenar(
    mut flujo: impl tokio::io::AsyncRead + Unpin,
    cabeceras: Vec<String>,
) -> SalidaFlujo {
    let mut salida = SalidaFlujo {
        cola: Vec::new(),
        recortada: false,
        encontradas: vec![false; cabeceras.len()],
    };
    let mut linea: Vec<u8> = Vec::new();
    let mut linea_larga = false;
    let mut trozo = [0_u8; 8192];
    loop {
        let leidos = match flujo.read(&mut trozo).await {
            Ok(0) | Err(_) => break,
            Ok(leidos) => leidos,
        };
        let datos = &trozo[..leidos];
        salida.cola.extend_from_slice(datos);
        if salida.cola.len() > SALIDA_ENSENADA {
            salida.recortada = true;
            let sobra = salida.cola.len() - SALIDA_ENSENADA;
            salida.cola.drain(..sobra);
        }
        if cabeceras.is_empty() {
            continue;
        }
        for &byte in datos {
            if byte == b'\n' {
                if !linea_larga {
                    let texto = String::from_utf8_lossy(&linea);
                    let texto = texto.trim();
                    for (indice, cabecera) in cabeceras.iter().enumerate() {
                        if texto == cabecera {
                            salida.encontradas[indice] = true;
                        }
                    }
                }
                linea.clear();
                linea_larga = false;
            } else if linea.len() < 1024 {
                linea.push(byte);
            } else {
                linea_larga = true;
            }
        }
    }
    salida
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
fn salida_ensenada(errores: &SalidaFlujo, salida: &SalidaFlujo) -> String {
    let mut texto = String::from_utf8_lossy(&errores.cola).into_owned();
    if !salida.cola.is_empty() {
        if !texto.is_empty() && !texto.ends_with('\n') {
            texto.push('\n');
        }
        texto.push_str(&String::from_utf8_lossy(&salida.cola));
    }
    let texto = texto.trim_end().to_owned();
    let recortada = errores.recortada || salida.recortada || texto.len() > SALIDA_ENSENADA;
    if !recortada {
        return texto;
    }
    let mut inicio = texto.len().saturating_sub(SALIDA_ENSENADA);
    while inicio < texto.len() && !texto.is_char_boundary(inicio) {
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
        /// Montado pero sin correr dentro por librerías.
        NoCorre,
    }

    /// Un generador en memoria que contesta lo que se le programó.
    #[derive(Debug)]
    pub struct FakeGenerador {
        modo: Modo,
        version: Option<String>,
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

        /// Un doble montado que no corre dentro por librerías.
        pub fn no_corre() -> Self {
            Self::con(Modo::NoCorre)
        }

        /// Un doble que valida y dice esta versión en la sonda.
        pub fn con_version(version: &str) -> Self {
            let mut doble = Self::con(Modo::Valida);
            doble.version = Some(version.to_owned());
            doble
        }

        fn con(modo: Modo) -> Self {
            Self {
                modo,
                version: None,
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
                    motivo: "el generador Quadlet no está alcanzable: monta Volume=/usr/lib/systemd/user-generators/podman-user-generator:/usr/lib/systemd/user-generators/podman-user-generator:ro".to_owned(),
                    ruta: None,
                    buscadas: vec!["/ruta/buscada/podman-user-generator".into()],
                }),
                Modo::NoCorre => Err(EditorError::GeneradorNoAlcanzable {
                    motivo: "el generador Quadlet montado no corre dentro del contenedor por librerías: casa la distribución del anfitrión con la imagen base".to_owned(),
                    ruta: Some("/ruta/de/prueba/podman-user-generator".into()),
                    buscadas: vec!["/ruta/de/prueba/podman-user-generator".into()],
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
                    message: Some("el generador Quadlet no está alcanzable: monta Volume=/usr/lib/systemd/user-generators/podman-user-generator:/usr/lib/systemd/user-generators/podman-user-generator:ro".to_owned()),
                    searched_paths: vec!["/ruta/buscada/podman-user-generator".to_owned()],
                    source: "none".to_owned(),
                    version: None,
                },
                Modo::NoCorre => EstadoGenerador {
                    available: false,
                    path: Some("/ruta/de/prueba/podman-user-generator".to_owned()),
                    message: Some("el generador Quadlet montado no corre dentro del contenedor por librerías: casa la distribución del anfitrión con la imagen base".to_owned()),
                    searched_paths: vec!["/ruta/de/prueba/podman-user-generator".to_owned()],
                    source: "declared".to_owned(),
                    version: None,
                },
                _ => EstadoGenerador {
                    available: true,
                    path: Some("/ruta/de/prueba/podman-user-generator".to_owned()),
                    message: None,
                    searched_paths: Vec::new(),
                    source: "detected".to_owned(),
                    version: self.version.clone(),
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
    use super::{
        GeneradorQuadlet, SalidaFlujo, ValidadorQuadlet, drenar, salida_ensenada, unidad_esperada,
    };

    fn flujo(texto: &[u8], recortada: bool) -> SalidaFlujo {
        SalidaFlujo {
            cola: texto.to_vec(),
            recortada,
            encontradas: Vec::new(),
        }
    }

    /// La salida enseñada es la cola recortada con su marca, y los
    /// errores van delante de la salida normal.
    #[test]
    fn la_salida_se_recorta_por_la_cola() {
        let errores = flujo(b"error del generador\n", false);
        let salida = flujo("x".repeat(20_000).as_bytes(), true);
        let ensenada = salida_ensenada(&errores, &salida);

        assert!(ensenada.starts_with("[salida recortada]"), "{ensenada}");
        assert!(ensenada.len() < 9_000, "{}", ensenada.len());
        assert!(ensenada.ends_with('x'), "{ensenada}");
    }

    /// La unidad esperada sale de ServiceName= si se declara y
    /// del sufijo por tipo si no.
    #[test]
    fn la_unidad_esperada_por_tipo_y_service_name() {
        assert_eq!(
            unidad_esperada("web.container", "[Container]\n"),
            "web.service"
        );
        assert_eq!(
            unidad_esperada("datos.volume", "[Volume]\n"),
            "datos-volume.service"
        );
        let contenido = "[Container]\nImage=nginx\n\n[Install]\nServiceName=web-publica\n";
        assert_eq!(
            unidad_esperada("web.container", contenido),
            "web-publica.service"
        );
    }

    /// El drenaje encuentra la cabecera aunque caiga mucho más
    /// allá de 64 KiB, como en la raíz real de la pasada, y la
    /// cola conservada sigue acotada.
    #[tokio::test]
    async fn el_drenaje_encuentra_la_cabecera_lejos() {
        let mut salida = "x".repeat(200_000);
        salida.push_str("\n---web.service---\n[Service]\n");
        let drenada = drenar(
            std::io::Cursor::new(salida.into_bytes()),
            vec![
                "---web.service---".to_owned(),
                "---otra.service---".to_owned(),
            ],
        )
        .await;
        assert_eq!(drenada.encontradas, vec![true, false]);
        assert!(drenada.recortada);
        assert!(drenada.cola.len() <= super::SALIDA_ENSENADA);
    }

    /// Una salida corta se enseña entera, errores primero.
    #[test]
    fn la_salida_corta_se_ensena_entera() {
        assert_eq!(
            salida_ensenada(
                &flujo(b"fallo\n", false),
                &flujo(b"unidad generada\n", false)
            ),
            "fallo\nunidad generada"
        );
    }

    /// Un generador de mentira ejecutable en un temporal.
    fn generador_de_mentira(cuerpo: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = dir.path().join("podman-user-generator");
        std::fs::write(&ruta, format!("#!/bin/sh\n{cuerpo}\n")).expect("script");
        std::fs::set_permissions(&ruta, std::fs::Permissions::from_mode(0o755))
            .expect("ejecutable");
        (dir, ruta)
    }

    /// La sonda lee la versión y el estado la enseña con su
    /// origen declarado.
    #[tokio::test]
    async fn la_sonda_lee_la_version() {
        let (_dir, ruta) = generador_de_mentira("echo 'podman version 5.4.2'");
        let generador = GeneradorQuadlet::new(Some(ruta), None, None);
        generador.detectar().await;
        let estado = generador.estado();
        assert!(estado.available, "{estado:?}");
        assert_eq!(estado.source, "declared");
        assert_eq!(estado.version.as_deref(), Some("5.4.2"));
    }

    /// Sin versión legible sigue disponible: desconocida
    /// dicha, no compatibilidad inventada.
    #[tokio::test]
    async fn sin_version_legible_sigue_disponible() {
        let (_dir, ruta) =
            generador_de_mentira("echo 'flag provided but not defined: -version' >&2; exit 2");
        let generador = GeneradorQuadlet::new(Some(ruta), None, None);
        generador.detectar().await;
        let estado = generador.estado();
        assert!(estado.available, "{estado:?}");
        assert_eq!(estado.version, None);
    }

    /// Montado sin correr por librerías: no alcanzable con
    /// el error y guardar bloqueado.
    #[tokio::test]
    async fn montado_sin_correr_bloquea_guardar() {
        let (dir, ruta) = generador_de_mentira(
            "echo 'error while loading shared libraries: libsystemd.so.0: cannot open shared object file' >&2; exit 127",
        );
        let generador = GeneradorQuadlet::new(Some(ruta), None, None);
        generador.detectar().await;
        let estado = generador.estado();
        assert!(!estado.available, "{estado:?}");
        assert!(
            estado
                .message
                .as_deref()
                .unwrap_or_default()
                .contains("librerías"),
            "{estado:?}"
        );
        let error = generador
            .validar(dir.path(), "web.container", "[Container]\nImage=nginx\n")
            .await
            .expect_err("guardar bloqueado");
        assert!(error.to_string().contains("librerías"), "{error}");
    }

    /// La declarada que falta manda: montaje exacto y sin
    /// caer a otra ruta en silencio.
    #[test]
    fn declarada_que_falta_dice_el_montaje_exacto() {
        let generador = GeneradorQuadlet::new(
            Some("/no-existe-podpot/podman-user-generator".into()),
            None,
            None,
        );
        let estado = generador.estado();
        assert!(!estado.available);
        assert_eq!(estado.source, "declared");
        let mensaje = estado.message.unwrap_or_default();
        assert!(
            mensaje.contains("Volume=/no-existe-podpot/podman-user-generator:/no-existe-podpot/podman-user-generator:ro"),
            "{mensaje}"
        );
        assert!(mensaje.contains("no se cae a otra ruta"), "{mensaje}");
    }

    /// Raíz grande de verdad: el generador imprime mucho más
    /// de 64 KiB de unidades vecinas antes del bloque del
    /// candidato y el candidato válido se acepta. Es la
    /// regresión de la pasada del 2027-01-02.
    #[tokio::test]
    async fn raiz_grande_no_rechaza_al_candidato() {
        let (dir, ruta) = generador_de_mentira(
            "head -c 200000 /dev/zero | tr '\\0' x; echo; echo '---web.service---'; echo '[Service]'",
        );
        let generador = GeneradorQuadlet::new(Some(ruta), None, None);
        generador
            .validar(dir.path(), "web.container", "[Container]\nImage=nginx\n")
            .await
            .expect("el bloque lejos valida");
    }

    /// Sin el bloque, aunque la salida sea larga, se rechaza
    /// nombrando el archivo y con la salida enseñada acotada.
    #[tokio::test]
    async fn sin_bloque_se_rechaza_con_salida_acotada() {
        let (dir, ruta) = generador_de_mentira(
            "head -c 200000 /dev/zero | tr '\\0' x; echo; echo '---otra.service---'",
        );
        let generador = GeneradorQuadlet::new(Some(ruta), None, None);
        let error = generador
            .validar(dir.path(), "web.container", "[Container]\nImage=nginx\n")
            .await
            .expect_err("sin bloque no valida");
        match error {
            crate::editor::EditorError::NoValida { salida, file_name } => {
                assert_eq!(file_name.as_deref(), Some("web.container"));
                assert!(salida.contains("web.container"), "{salida}");
                assert!(salida.len() < 10_000, "{}", salida.len());
            }
            otro => panic!("se esperaba rechazo del generador: {otro:?}"),
        }
    }
}

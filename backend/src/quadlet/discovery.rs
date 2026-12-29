//! El descubrimiento de Quadlets en la raíz: la capa de intención.
//!
//! Podpot escanea solo el primer nivel de la raíz resuelta por la
//! configuración, sin recursión y sin drop-ins. Lo que hay en
//! subdirectorios no se lee; lo que no se puede leer no desaparece: un
//! archivo ilegible, no UTF-8, inválido o con nombre inadmisible
//! aparece con su error, y los tipos excluidos se enseñan como no
//! soportados o excluidos en vez de fingir que no existen.
//!
//! Descubrir no modifica nada: ni contenido, ni tamaño, ni fecha. La
//! instantánea lleva la huella de cada archivo —tamaño y `mtime`— para
//! detectar cambios entre lecturas sin releer a ciegas.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::parse::{ResultadoParseo, TipoDescubierto, parsear};
use super::stem_valido;

/// La huella de un archivo en el momento de descubrirlo.
///
/// Ruta, tamaño y `mtime`: lo justo para saber si cambió entre dos
/// instantáneas y para la caché por huella si la medición la pidiera.
/// No es un resumen del contenido y no pretende serlo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuellaArchivo {
    /// Tamaño en bytes al descubrirlo.
    pub tamano: u64,
    /// Fecha de modificación al descubrirlo, si el sistema la da.
    pub modificado: Option<SystemTime>,
}

/// Por qué un archivo descubierto no se pudo leer o no vale.
///
/// Como en el parseo, el motivo es enseñable y no publica contenido:
/// la causa del sistema de ficheros se resume sin rutas de más.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorArchivo {
    /// El archivo no se pudo leer: permiso, enlace roto o carrera con
    /// quien lo estaba escribiendo.
    Ilegible {
        /// El motivo tal como lo informó el sistema de ficheros.
        causa: String,
    },
    /// El contenido no es UTF-8: no hay texto que parsear.
    NoUtf8,
    /// El nombre de archivo no es admisible como identidad: convertirlo
    /// en ruta o en unidad sería inventar.
    NombreInvalido,
    /// La entrada tiene nombre de Quadlet pero no es un archivo
    /// regular: un directorio, un enlace a directorio o algo parecido.
    /// Su contenido no se lee.
    NoEsArchivoRegular,
}

impl fmt::Display for ErrorArchivo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ilegible { causa } => write!(f, "no se pudo leer el archivo: {causa}"),
            Self::NoUtf8 => f.write_str("el archivo no es texto UTF-8"),
            Self::NombreInvalido => f.write_str("el nombre de archivo no es válido"),
            Self::NoEsArchivoRegular => f.write_str("no es un archivo regular"),
        }
    }
}

/// Un archivo gobernado descubierto en la raíz.
///
/// Con errores de lectura o de nombre, `parseo` es `None`: no hay datos
/// que inventar. Con errores de parseo, el parseo viene con ellos y
/// con lo que se pudo leer sin inventar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivoDescubierto {
    /// Nombre de archivo (`web.container`): la identidad estable.
    pub file_name: String,
    /// Ruta absoluta o resuelta contra la raíz escaneada.
    pub ruta: PathBuf,
    /// El stem, sin la extensión.
    pub stem: String,
    /// El tipo gobernado.
    pub tipo: TipoDescubierto,
    /// La huella al descubrirlo, si se pudo medir.
    pub huella: Option<HuellaArchivo>,
    /// El parseo conservador, si el archivo se pudo leer como texto.
    pub parseo: Option<ResultadoParseo>,
    /// Errores de descubrimiento, en orden.
    pub errores: Vec<ErrorArchivo>,
}

impl ArchivoDescubierto {
    /// ¿Se descubrió y parseó sin ningún error?
    pub fn es_valido(&self) -> bool {
        self.errores.is_empty()
            && self
                .parseo
                .as_ref()
                .is_some_and(|parseo| parseo.es_valido())
    }
}

/// Un archivo presente en la raíz que podpot no gobierna.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivoNoGobernado {
    /// Nombre de archivo tal como está en la raíz.
    pub file_name: String,
    /// Ruta resuelta contra la raíz escaneada.
    pub ruta: PathBuf,
    /// Por qué no se gobierna.
    pub motivo: MotivoNoGobernado,
}

/// Por qué un archivo de la raíz no se gobierna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoNoGobernado {
    /// Tipo excluido de la especificación: `.pod`, `.kube` o
    /// `.artifact`. Se enseña como no soportado, sin acciones.
    TipoNoSoportado,
    /// Plantilla o instancia (nombre con `@`): podpot solo entiende
    /// unidades concretas, una por archivo.
    PlantillaOInstancia,
}

impl fmt::Display for MotivoNoGobernado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TipoNoSoportado => f.write_str("tipo de Quadlet no soportado"),
            Self::PlantillaOInstancia => f.write_str("las plantillas e instancias están excluidas"),
        }
    }
}

/// Por qué la raíz entera no se pudo escanear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorRaiz {
    /// La raíz no existe. Con directorio por defecto es un usuario sin
    /// Quadlets todavía, no un error de despliegue; se enseña igual.
    DirectorioAusente,
    /// La raíz existe pero no se puede listar.
    Ilegible {
        /// El motivo tal como lo informó el sistema de ficheros.
        causa: String,
    },
}

impl fmt::Display for ErrorRaiz {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectorioAusente => f.write_str("el directorio de Quadlets no existe"),
            Self::Ilegible { causa } => {
                write!(f, "no se pudo leer el directorio de Quadlets: {causa}")
            }
        }
    }
}

/// La instantánea de descubrimiento de una raíz.
///
/// Todo ordenado por nombre de archivo: dos escaneos de la misma raíz
/// dan la misma instantánea, y el panel no reordena bajo el dedo del
/// usuario entre refrescos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descubrimiento {
    /// La raíz escaneada.
    pub raiz: PathBuf,
    /// Archivos gobernados, con sus errores si los hay.
    pub archivos: Vec<ArchivoDescubierto>,
    /// Archivos presentes que no se gobiernan, con su motivo.
    pub no_gobernados: Vec<ArchivoNoGobernado>,
    /// El error de raíz, si no se pudo escanear. Con error, las listas
    /// van vacías: vacío por no poder mirar no es lo mismo que vacío
    /// por no haber nada, y la instantánea lo distingue.
    pub error_raiz: Option<ErrorRaiz>,
}

/// Escanea la raíz y construye la instantánea de intención.
///
/// Solo primer nivel: los subdirectorios no se abren y los drop-ins no
/// se leen. Los enlaces a archivo regular se leen como el archivo al
/// que apuntan; un enlace a directorio con nombre de Quadlet es error
/// visible, no una puerta a la recursión.
pub fn descubrir(raiz: &Path) -> Descubrimiento {
    let mut descubrimiento = Descubrimiento {
        raiz: raiz.to_owned(),
        archivos: Vec::new(),
        no_gobernados: Vec::new(),
        error_raiz: None,
    };

    let entradas = match fs::read_dir(raiz) {
        Ok(entradas) => entradas,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            descubrimiento.error_raiz = Some(ErrorRaiz::DirectorioAusente);
            return descubrimiento;
        }
        Err(error) => {
            descubrimiento.error_raiz = Some(ErrorRaiz::Ilegible {
                causa: error.to_string(),
            });
            return descubrimiento;
        }
    };

    let mut nombres: Vec<(String, PathBuf, bool)> = Vec::new();

    for entrada in entradas {
        match entrada {
            Ok(entrada) => {
                let nombre_os = entrada.file_name();
                let es_utf8 = nombre_os.to_str().is_some();
                nombres.push((
                    nombre_os.to_string_lossy().into_owned(),
                    entrada.path(),
                    es_utf8,
                ));
            }
            Err(error) => {
                // Una entrada que ni se puede nombrar no es un archivo
                // que enseñar; la raíz entera queda marcada como
                // ilegible en vez de enseñar una foto parcial como si
                // fuera completa.
                descubrimiento.error_raiz = Some(ErrorRaiz::Ilegible {
                    causa: error.to_string(),
                });
            }
        }
    }

    nombres.sort_by(|a, b| a.0.cmp(&b.0));

    for (file_name, ruta, es_utf8) in nombres {
        clasificar(&mut descubrimiento, file_name, ruta, es_utf8);
    }

    descubrimiento
}

/// Clasifica una entrada de la raíz y la mete donde le toca.
fn clasificar(
    descubrimiento: &mut Descubrimiento,
    file_name: String,
    ruta: PathBuf,
    es_utf8: bool,
) {
    let Some((stem, extension)) = file_name.rsplit_once('.') else {
        return;
    };

    let tipo = TipoDescubierto::desde_extension(extension);
    let excluido = matches!(extension, "pod" | "kube" | "artifact");

    if tipo.is_none() && !excluido {
        // Archivo ajeno —`groups.toml`, notas, lo que sea—: se ignora.
        // En este PR `groups.toml` todavía manda para el panel viejo;
        // su retirada es el PR 6 de la fase.
        return;
    }

    if stem.contains('@') {
        descubrimiento.no_gobernados.push(ArchivoNoGobernado {
            file_name,
            ruta,
            motivo: MotivoNoGobernado::PlantillaOInstancia,
        });
        return;
    }

    let Some(tipo) = tipo else {
        descubrimiento.no_gobernados.push(ArchivoNoGobernado {
            file_name,
            ruta,
            motivo: MotivoNoGobernado::TipoNoSoportado,
        });
        return;
    };

    let stem = stem.to_owned();
    descubrimiento
        .archivos
        .push(leer_archivo(file_name, ruta, &stem, tipo, es_utf8));
}

/// Lee un archivo gobernado y lo parsea, con sus errores como dato.
fn leer_archivo(
    file_name: String,
    ruta: PathBuf,
    stem: &str,
    tipo: TipoDescubierto,
    es_utf8: bool,
) -> ArchivoDescubierto {
    let mut archivo = ArchivoDescubierto {
        file_name,
        ruta: ruta.clone(),
        stem: stem.to_owned(),
        tipo,
        huella: None,
        parseo: None,
        errores: Vec::new(),
    };

    if !es_utf8 || !stem_valido(stem) {
        archivo.errores.push(ErrorArchivo::NombreInvalido);
        return archivo;
    }

    // `metadata` sigue enlaces: un enlace a archivo regular se lee como
    // el archivo, y uno a directorio se anota sin abrirlo. Un enlace
    // roto cae en ilegible, que es lo que es.
    let metadatos = match fs::metadata(&ruta) {
        Ok(metadatos) => metadatos,
        Err(error) => {
            archivo.errores.push(ErrorArchivo::Ilegible {
                causa: error.to_string(),
            });
            return archivo;
        }
    };

    if !metadatos.is_file() {
        archivo.errores.push(ErrorArchivo::NoEsArchivoRegular);
        return archivo;
    }

    archivo.huella = Some(HuellaArchivo {
        tamano: metadatos.len(),
        modificado: metadatos.modified().ok(),
    });

    let contenido = match fs::read(&ruta) {
        Ok(contenido) => contenido,
        Err(error) => {
            archivo.errores.push(ErrorArchivo::Ilegible {
                causa: error.to_string(),
            });
            return archivo;
        }
    };

    match String::from_utf8(contenido) {
        Ok(texto) => archivo.parseo = Some(parsear(tipo, &texto)),
        Err(_) => archivo.errores.push(ErrorArchivo::NoUtf8),
    }

    archivo
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::{ErrorArchivo, ErrorRaiz, MotivoNoGobernado, descubrir};
    use crate::quadlet::parse::TipoDescubierto;

    /// Escribe un archivo de fixture en la raíz.
    fn escribir(raiz: &Path, nombre: &str, contenido: &str) {
        fs::write(raiz.join(nombre), contenido).expect("el fixture se escribe");
    }

    /// Raíz con los cinco tipos: los cinco se gobiernan, ordenados y
    /// con huella, y la etiqueta se lee del contenedor.
    #[test]
    fn la_raiz_con_los_cinco_tipos_se_descubre_entera() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        escribir(
            dir.path(),
            "web.container",
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n",
        );
        escribir(dir.path(), "datos.volume", "[Volume]\nVolumeName=datos\n");
        escribir(dir.path(), "app.network", "[Network]\nNetworkName=app\n");
        escribir(dir.path(), "base.image", "[Image]\nImage=nginx:latest\n");
        escribir(
            dir.path(),
            "web.build",
            "[Build]\nFile=Containerfile\nImageTag=localhost/web:latest\n",
        );

        let descubrimiento = descubrir(dir.path());

        assert_eq!(descubrimiento.error_raiz, None);
        assert!(descubrimiento.no_gobernados.is_empty());
        assert_eq!(
            descubrimiento
                .archivos
                .iter()
                .map(|archivo| (archivo.file_name.as_str(), archivo.tipo))
                .collect::<Vec<_>>(),
            [
                ("app.network", TipoDescubierto::Network),
                ("base.image", TipoDescubierto::Image),
                ("datos.volume", TipoDescubierto::Volume),
                ("web.build", TipoDescubierto::Build),
                ("web.container", TipoDescubierto::Container),
            ]
        );
        assert!(
            descubrimiento
                .archivos
                .iter()
                .all(|archivo| archivo.es_valido() && archivo.huella.is_some()),
            "{:?}",
            descubrimiento.archivos
        );

        let web = descubrimiento
            .archivos
            .iter()
            .find(|archivo| archivo.file_name == "web.container")
            .expect("el contenedor está");
        assert_eq!(
            web.parseo
                .as_ref()
                .and_then(|parseo| parseo.datos.stack.as_deref()),
            Some("atareao")
        );
    }

    /// Sin recursión ni drop-ins: lo de dentro de un subdirectorio no
    /// existe para el descubrimiento, y un directorio con nombre de
    /// Quadlet es error visible sin leer su contenido.
    #[test]
    fn no_hay_recursion_ni_drop_ins() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let sub = dir.path().join("sub");
        fs::create_dir(&sub).expect("subdirectorio");
        escribir(&sub, "oculto.container", "[Container]\nImage=nginx\n");

        let dropins = dir.path().join("web.container.d");
        fs::create_dir(&dropins).expect("directorio de drop-ins");
        escribir(
            &dropins,
            "10-extra.conf",
            "[Container]\nLabel=podpot.stack=x\n",
        );

        let disfrazado = dir.path().join("disfrazado.container");
        fs::create_dir(&disfrazado).expect("directorio con nombre de Quadlet");
        escribir(
            &disfrazado,
            "dentro.container",
            "[Container]\nImage=nginx\n",
        );

        escribir(dir.path(), "web.container", "[Container]\nImage=nginx\n");

        let descubrimiento = descubrir(dir.path());

        assert_eq!(
            descubrimiento
                .archivos
                .iter()
                .map(|archivo| archivo.file_name.as_str())
                .collect::<Vec<_>>(),
            ["disfrazado.container", "web.container"]
        );
        assert_eq!(
            descubrimiento.archivos[0].errores,
            [ErrorArchivo::NoEsArchivoRegular]
        );
        assert!(descubrimiento.archivos[1].es_valido());
    }

    /// Excluidos visibles y ajenos ignorados: `.pod`, `.kube` y
    /// `.artifact` como no soportados, plantilla e instancia como
    /// excluidas, y `groups.toml` ignorado sin gobernar nada.
    #[test]
    fn los_excluidos_se_ensenan_y_los_ajenos_se_ignoran() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        escribir(dir.path(), "app.pod", "[Pod]\n");
        escribir(dir.path(), "app.kube", "[Kube]\nYaml=app.yaml\n");
        escribir(dir.path(), "cosa.artifact", "[Artifact]\n");
        escribir(dir.path(), "foo@.container", "[Container]\nImage=nginx\n");
        escribir(
            dir.path(),
            "foo@bar.container",
            "[Container]\nImage=nginx\n",
        );
        escribir(dir.path(), "groups.toml", "[groups]\n");
        escribir(dir.path(), "notas.txt", "hola\n");
        escribir(
            dir.path(),
            "web.service",
            "[Service]\nExecStart=/bin/true\n",
        );

        let descubrimiento = descubrir(dir.path());

        assert!(descubrimiento.archivos.is_empty());
        assert_eq!(
            descubrimiento
                .no_gobernados
                .iter()
                .map(|archivo| (archivo.file_name.as_str(), archivo.motivo))
                .collect::<Vec<_>>(),
            [
                ("app.kube", MotivoNoGobernado::TipoNoSoportado),
                ("app.pod", MotivoNoGobernado::TipoNoSoportado),
                ("cosa.artifact", MotivoNoGobernado::TipoNoSoportado),
                ("foo@.container", MotivoNoGobernado::PlantillaOInstancia),
                ("foo@bar.container", MotivoNoGobernado::PlantillaOInstancia),
            ]
        );
    }

    /// Inválidos con error visible: no UTF-8, nombre inválido, enlace
    /// roto y parseo con errores aparecen sin datos inventados.
    #[test]
    fn los_invalidos_aparecen_con_su_error() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        fs::write(dir.path().join("binario.container"), [0xff, 0xfe, 0x00])
            .expect("fixture binario");
        escribir(
            dir.path(),
            "con espacio.container",
            "[Container]\nImage=nginx\n",
        );
        escribir(dir.path(), "roto.container", "[Container]\nesto no vale\n");

        #[cfg(unix)]
        std::os::unix::fs::symlink(
            dir.path().join("no-existe.container"),
            dir.path().join("enlace.container"),
        )
        .expect("enlace roto de fixture");

        let descubrimiento = descubrir(dir.path());

        let buscar = |nombre: &str| {
            descubrimiento
                .archivos
                .iter()
                .find(|archivo| archivo.file_name == nombre)
                .unwrap_or_else(|| panic!("{nombre} tiene que aparecer"))
        };

        assert_eq!(buscar("binario.container").errores, [ErrorArchivo::NoUtf8]);
        assert_eq!(buscar("binario.container").parseo, None);
        assert_eq!(
            buscar("con espacio.container").errores,
            [ErrorArchivo::NombreInvalido]
        );

        let roto = buscar("roto.container");
        assert!(roto.errores.is_empty());
        assert!(
            roto.parseo
                .as_ref()
                .is_some_and(|parseo| !parseo.es_valido()),
            "el error de parseo viaja con el archivo"
        );

        #[cfg(unix)]
        assert!(
            matches!(
                buscar("enlace.container").errores.as_slice(),
                [ErrorArchivo::Ilegible { .. }]
            ),
            "{:?}",
            buscar("enlace.container").errores
        );
    }

    /// Un enlace a archivo regular se lee como el archivo.
    #[cfg(unix)]
    #[test]
    fn un_enlace_a_archivo_regular_se_lee() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        escribir(dir.path(), "real.txt", "[Container]\nImage=nginx\n");
        std::os::unix::fs::symlink(
            dir.path().join("real.txt"),
            dir.path().join("web.container"),
        )
        .expect("enlace de fixture");

        let descubrimiento = descubrir(dir.path());

        assert_eq!(descubrimiento.archivos.len(), 1);
        assert!(descubrimiento.archivos[0].es_valido());
    }

    /// Raíz ausente: instantánea vacía con error visible, no excepción
    /// ni foto vacía fingida.
    #[test]
    fn la_raiz_ausente_es_error_visible() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let ausente = dir.path().join("no-existe");

        let descubrimiento = descubrir(&ausente);

        assert_eq!(
            descubrimiento.error_raiz,
            Some(ErrorRaiz::DirectorioAusente)
        );
        assert!(descubrimiento.archivos.is_empty());
        assert!(descubrimiento.no_gobernados.is_empty());
    }

    /// Descubrir no modifica los archivos: contenido y huella iguales
    /// antes y después.
    #[test]
    fn descubrir_no_modifica_nada() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        escribir(dir.path(), "web.container", "[Container]\nImage=nginx\n");
        let antes = fs::metadata(dir.path().join("web.container")).expect("metadatos");

        let descubrimiento = descubrir(dir.path());

        let despues = fs::metadata(dir.path().join("web.container")).expect("metadatos");
        assert_eq!(antes.len(), despues.len());
        assert_eq!(
            antes.modified().ok(),
            despues.modified().ok(),
            "la fecha no se toca al descubrir"
        );
        assert_eq!(
            descubrimiento.archivos[0]
                .huella
                .as_ref()
                .map(|huella| huella.tamano),
            Some(antes.len())
        );
    }
}

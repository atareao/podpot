//! Las copias previas restaurables.
//!
//! Antes de cada guardado que cambia el contenido, la versión
//! anterior se copia fuera del directorio descubierto con su
//! manifiesto: ruta original, fecha, huella y quién guardó. Una copia
//! de un secreto es un secreto, así que el directorio es `0700`, cada
//! archivo `0600` y la retención acota cuántas viven: las últimas 20
//! por archivo y ninguna de más de 90 días.
//!
//! El identificador de una copia es opaco y sin rutas del cliente:
//! restaurar lo resuelve contra el manifiesto, que tiene que casar
//! con el archivo pedido.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::{EditorError, Huella, LIMITE_EDICION, resumen};

/// Cuántas copias se conservan por archivo.
pub const COPIAS_POR_ARCHIVO: usize = 20;

/// Cuántos días vive una copia como mucho.
pub const DIAS_DE_RETENCION: u64 = 90;

/// Una copia previa tal como la enseña la ficha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopiaInfo {
    /// Identificador opaco para restaurar.
    pub id: String,
    /// Cuándo se hizo, en segundos desde la época.
    pub created_at: u64,
    /// Quién guardó la versión que la sustituyó (`sub` o sin sesión).
    pub actor: String,
    /// La huella del contenido copiado.
    pub fingerprint: Huella,
}

/// El manifiesto hermano de cada copia.
///
/// Sin contenido: la ruta original, la fecha, la huella y quién
/// guardó. Es lo que permite listar las copias de un archivo y
/// comprobar al restaurar que la copia es de ese archivo.
#[derive(Debug, Serialize, Deserialize)]
struct Manifiesto {
    version: u32,
    original_path: String,
    file_name: String,
    created_at: u64,
    fingerprint: Huella,
    actor: String,
}

/// Una copia con las rutas de sus dos archivos, para podar.
struct CopiaEnDisco {
    info: CopiaInfo,
    contenido: PathBuf,
    manifiesto: PathBuf,
}

/// Crea la copia previa de un contenido que va a ser sustituido.
///
/// El directorio se crea si falta y se cierra a `0700`; si no se
/// puede crear o escribir, el error es copia imposible y quien llama
/// bloquea el guardado sin tocar el archivo.
pub async fn crear(
    dir: &Path,
    original: &Path,
    file_name: &str,
    contenido: &str,
    huella: &Huella,
    actor: &str,
) -> Result<CopiaInfo, EditorError> {
    crear_bytes(
        dir,
        original,
        file_name,
        contenido.as_bytes(),
        huella,
        actor,
    )
    .await
}

/// Crea la copia previa de unos bytes que van a desaparecer.
///
/// La del borrado por capas: el archivo puede no ser UTF-8 o pasar
/// del límite de edición y aun así tiene que poder retirarse con su
/// copia. Los bytes se copian tal cual; restaurar por el editor
/// seguirá exigiendo texto, y la copia queda para la vuelta manual.
pub async fn crear_bytes(
    dir: &Path,
    original: &Path,
    file_name: &str,
    contenido: &[u8],
    huella: &Huella,
    actor: &str,
) -> Result<CopiaInfo, EditorError> {
    asegurar_directorio(dir).await?;

    static CONTADOR: AtomicU64 = AtomicU64::new(0);
    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let id = format!(
        "{}-{}-{:09}-{}",
        &resumen(original.display().to_string().as_bytes())[..16],
        ahora.as_secs(),
        ahora.subsec_nanos(),
        CONTADOR.fetch_add(1, Ordering::SeqCst)
    );

    let manifiesto = Manifiesto {
        version: 1,
        original_path: original.display().to_string(),
        file_name: file_name.to_owned(),
        created_at: ahora.as_secs(),
        fingerprint: huella.clone(),
        actor: actor.to_owned(),
    };
    let manifiesto_json =
        serde_json::to_vec(&manifiesto).map_err(|causa| EditorError::CopiaImposible {
            motivo: format!("no se pudo componer el manifiesto de la copia: {causa}"),
        })?;

    let ruta_contenido = dir.join(format!("{id}.bak"));
    escribir_cerrado(&ruta_contenido, contenido).await?;
    if let Err(error) = escribir_cerrado(&dir.join(format!("{id}.json")), &manifiesto_json).await {
        // Una copia sin manifiesto no se puede listar ni restaurar:
        // no se deja huérfana ocupando sitio con un secreto dentro.
        let _ = tokio::fs::remove_file(&ruta_contenido).await;
        return Err(error);
    }

    Ok(CopiaInfo {
        id,
        created_at: manifiesto.created_at,
        actor: manifiesto.actor,
        fingerprint: manifiesto.fingerprint,
    })
}

/// Lista las copias de un archivo, la más nueva primero.
///
/// Un directorio que no existe todavía es una lista vacía, no un
/// error: nadie ha guardado aún. Un manifiesto ilegible se salta con
/// aviso en el registro sin esconder las copias buenas.
pub async fn listar(dir: &Path, original: &Path) -> Result<Vec<CopiaInfo>, EditorError> {
    Ok(listar_en_disco(dir, original)
        .await?
        .into_iter()
        .map(|copia| copia.info)
        .collect())
}

/// Lee el contenido de una copia por su identificador.
///
/// El manifiesto tiene que casar con el archivo pedido: un
/// identificador de otro archivo es copia no encontrada, no una
/// puerta a restaurar contenido ajeno sobre este.
pub async fn leer(
    dir: &Path,
    id: &str,
    original: &Path,
) -> Result<(String, CopiaInfo), EditorError> {
    if !id_valido(id) {
        return Err(EditorError::CopiaNoEncontrada);
    }

    let manifiesto = leer_manifiesto(&dir.join(format!("{id}.json")))
        .await
        .ok_or(EditorError::CopiaNoEncontrada)?;
    if manifiesto.original_path != original.display().to_string() {
        return Err(EditorError::CopiaNoEncontrada);
    }

    let ruta = dir.join(format!("{id}.bak"));
    let metadatos = tokio::fs::symlink_metadata(&ruta)
        .await
        .map_err(|_| EditorError::CopiaNoEncontrada)?;
    if !metadatos.is_file() {
        return Err(EditorError::CopiaNoEncontrada);
    }
    if metadatos.len() > LIMITE_EDICION {
        return Err(EditorError::ContenidoDemasiadoGrande {
            tamano: metadatos.len(),
            limite: LIMITE_EDICION,
        });
    }
    let bytes = tokio::fs::read(&ruta)
        .await
        .map_err(|_| EditorError::CopiaNoEncontrada)?;
    let contenido = String::from_utf8(bytes).map_err(|_| EditorError::CopiaInvalida {
        motivo: "la copia previa no es texto UTF-8".to_owned(),
    })?;

    Ok((
        contenido,
        CopiaInfo {
            id: id.to_owned(),
            created_at: manifiesto.created_at,
            actor: manifiesto.actor,
            fingerprint: manifiesto.fingerprint,
        },
    ))
}

/// Poda las copias de un archivo a la retención fijada.
///
/// Conserva las últimas [`COPIAS_POR_ARCHIVO`] dentro de
/// [`DIAS_DE_RETENCION`] días y nunca borra la que se le diga, que es
/// la recién hecha.
pub async fn podar(dir: &Path, original: &Path, conservar: &str) -> Result<(), EditorError> {
    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_secs())
        .unwrap_or_default();
    let limite_edad = DIAS_DE_RETENCION * 24 * 60 * 60;

    for (indice, copia) in listar_en_disco(dir, original)
        .await?
        .into_iter()
        .enumerate()
    {
        let vieja = ahora.saturating_sub(copia.info.created_at) > limite_edad;
        if copia.info.id == conservar || (indice < COPIAS_POR_ARCHIVO && !vieja) {
            continue;
        }
        let _ = tokio::fs::remove_file(&copia.contenido).await;
        let _ = tokio::fs::remove_file(&copia.manifiesto).await;
    }

    Ok(())
}

/// Las copias de un archivo con sus rutas, la más nueva primero.
async fn listar_en_disco(dir: &Path, original: &Path) -> Result<Vec<CopiaEnDisco>, EditorError> {
    let mut entradas = match tokio::fs::read_dir(dir).await {
        Ok(entradas) => entradas,
        Err(causa) if causa.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(causa) => {
            return Err(EditorError::CopiaImposible {
                motivo: format!("no se pudo leer el directorio de copias: {causa}"),
            });
        }
    };

    let mut copias: Vec<CopiaEnDisco> = Vec::new();
    while let Some(entrada) =
        entradas
            .next_entry()
            .await
            .map_err(|causa| EditorError::CopiaImposible {
                motivo: format!("no se pudo leer el directorio de copias: {causa}"),
            })?
    {
        let nombre = entrada.file_name();
        let Some(nombre) = nombre.to_str() else {
            continue;
        };
        let Some(id) = nombre.strip_suffix(".json") else {
            continue;
        };
        if !id_valido(id) {
            continue;
        }
        let Some(manifiesto) = leer_manifiesto(&entrada.path()).await else {
            tracing::warn!(
                copia = id,
                "manifiesto de copia previa ilegible: se salta en el listado"
            );
            continue;
        };
        if manifiesto.original_path != original.display().to_string() {
            continue;
        }
        copias.push(CopiaEnDisco {
            info: CopiaInfo {
                id: id.to_owned(),
                created_at: manifiesto.created_at,
                actor: manifiesto.actor,
                fingerprint: manifiesto.fingerprint,
            },
            contenido: dir.join(format!("{id}.bak")),
            manifiesto: entrada.path(),
        });
    }

    copias.sort_by(|a, b| {
        b.info
            .created_at
            .cmp(&a.info.created_at)
            .then_with(|| b.info.id.cmp(&a.info.id))
    });
    Ok(copias)
}

/// Lee un manifiesto si existe y parsea; si no, `None`.
async fn leer_manifiesto(ruta: &Path) -> Option<Manifiesto> {
    let bytes = tokio::fs::read(ruta).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Crea el directorio de copias si falta y lo cierra a `0700`.
async fn asegurar_directorio(dir: &Path) -> Result<(), EditorError> {
    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|causa| EditorError::CopiaImposible {
            motivo: format!("no se pudo crear el directorio de copias: {causa}"),
        })?;

    let metadatos =
        tokio::fs::symlink_metadata(dir)
            .await
            .map_err(|causa| EditorError::CopiaImposible {
                motivo: format!("no se pudo comprobar el directorio de copias: {causa}"),
            })?;
    if !metadatos.is_dir() {
        return Err(EditorError::CopiaImposible {
            motivo: "el directorio de copias no es un directorio".to_owned(),
        });
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tokio::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
            .await
            .map_err(|causa| EditorError::CopiaImposible {
                motivo: format!("no se pudo cerrar el directorio de copias: {causa}"),
            })?;
    }

    Ok(())
}

/// Escribe un archivo de copia naciendo `0600` y vaciado al disco.
async fn escribir_cerrado(destino: &Path, bytes: &[u8]) -> Result<(), EditorError> {
    let mut opciones = tokio::fs::OpenOptions::new();
    opciones.write(true).create_new(true);
    #[cfg(unix)]
    opciones.mode(0o600);

    let mut fichero =
        opciones
            .open(destino)
            .await
            .map_err(|causa| EditorError::CopiaImposible {
                motivo: format!("no se pudo escribir la copia previa: {causa}"),
            })?;
    tokio::io::AsyncWriteExt::write_all(&mut fichero, bytes)
        .await
        .map_err(|causa| EditorError::CopiaImposible {
            motivo: format!("no se pudo escribir la copia previa: {causa}"),
        })?;
    fichero
        .sync_all()
        .await
        .map_err(|causa| EditorError::CopiaImposible {
            motivo: format!("no se pudo vaciar la copia previa al disco: {causa}"),
        })
}

/// Un identificador de copia solo lleva minúsculas, dígitos y guiones:
/// nada que pueda convertirse en una ruta.
fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.chars().all(|caracter| {
            caracter.is_ascii_lowercase() || caracter.is_ascii_digit() || caracter == '-'
        })
}

#[cfg(test)]
mod tests {
    use super::{COPIAS_POR_ARCHIVO, crear, listar, podar};
    use crate::editor::Huella;

    /// Cada copia deja contenido y manifiesto con permisos cerrados y
    /// se lista por su archivo, no por el de al lado.
    #[tokio::test]
    async fn copia_y_lista_por_archivo() {
        let dir = tempfile::tempdir().expect("temporal");
        let copias = dir.path().join("copias");
        let original = dir.path().join("web.container");
        let otro = dir.path().join("db.container");

        let info = crear(
            &copias,
            &original,
            "web.container",
            "[Container]\nImage=nginx\n",
            &Huella::de("[Container]\nImage=nginx\n", None),
            "usuario-1",
        )
        .await
        .expect("la copia se crea");

        let listadas = listar(&copias, &original).await.expect("listar");
        assert_eq!(listadas.len(), 1);
        assert_eq!(listadas[0].id, info.id);
        assert_eq!(listadas[0].actor, "usuario-1");
        assert!(listar(&copias, &otro).await.expect("listar").is_empty());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo_dir = std::fs::metadata(&copias)
                .expect("directorio")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(modo_dir, 0o700);
            let modo_copia = std::fs::metadata(copias.join(format!("{}.bak", info.id)))
                .expect("copia")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(modo_copia, 0o600);
        }
    }

    /// La retención deja las últimas 20 y no borra la recién hecha.
    #[tokio::test]
    async fn la_retencion_poda_a_veinte() {
        let dir = tempfile::tempdir().expect("temporal");
        let copias = dir.path().join("copias");
        let original = dir.path().join("web.container");

        let mut ultima = String::new();
        for indice in 0..(COPIAS_POR_ARCHIVO + 5) {
            let contenido = format!("[Container]\nImage=nginx:{indice}\n");
            let info = crear(
                &copias,
                &original,
                "web.container",
                &contenido,
                &Huella::de(&contenido, None),
                "usuario-1",
            )
            .await
            .expect("la copia se crea");
            ultima = info.id;
        }

        podar(&copias, &original, &ultima).await.expect("podar");

        let listadas = listar(&copias, &original).await.expect("listar");
        assert_eq!(listadas.len(), COPIAS_POR_ARCHIVO);
        assert!(listadas.iter().any(|copia| copia.id == ultima));
    }
}

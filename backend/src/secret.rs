//! Secretos que no se filtran al formatearse ni al registro.
//!
//! El secreto de firma de la sesión (`PODPOT_SECRET`) y el `client_secret` del
//! proveedor OIDC viajan envueltos en [`SecretString`]: un tipo que **redacta**
//! su contenido en `Debug` y en `Display`, lo expone únicamente por
//! [`SecretString::expose`] y borra la memoria que ocupaba al caer (`zeroize`).
//!
//! No es cosmético: el volcado de arranque (`Config::describe`) y cualquier
//! `?campo` en un `tracing!` imprimen el valor si el tipo no se defiende, y un
//! secreto que aparece en el registro deja de ser un secreto.
//!
//! Fuera de loopback los secretos no viajan por el entorno: se montan como
//! archivos —un secreto de Podman, por ejemplo— y se leen con
//! [`leer_de_archivo`], acotado y sin publicar ruta ni contenido en el error.

use std::fmt;
use std::io::Read;
use std::path::Path;

use zeroize::Zeroizing;

/// Tamaño máximo, en bytes, de un archivo de secreto.
///
/// Un secreto de cliente o de firma son decenas de bytes; 16 KiB es holgura de
/// sobra y acota lo que un archivo equivocado —un binario, un volcado— puede
/// meter en memoria y en la clave.
pub const MAX_SECRET_FILE_LEN: u64 = 16 * 1024;

/// Marca que sustituye al valor en cualquier formato.
pub const REDACTED: &str = "<redactado>";

/// Cadena que guarda una credencial y no la deja salir por accidente.
#[derive(Clone)]
pub struct SecretString {
    /// El valor, puesto a cero al caer por `zeroize`.
    inner: Zeroizing<String>,
}

impl SecretString {
    /// Envuelve `value` para que no pueda filtrarse al formatearse.
    pub fn new(value: String) -> Self {
        Self {
            inner: Zeroizing::new(value),
        }
    }

    /// Devuelve el valor de la credencial.
    ///
    /// Es el único camino por el que el contenido sale del tipo: que sea un
    /// método con nombre es lo que hace visible cada sitio que lo usa.
    pub fn expose(&self) -> &str {
        self.inner.as_str()
    }
}

/// Por qué un archivo de secreto no se puede usar.
///
/// Ninguna variante lleva la ruta ni el contenido: quien llama nombra la
/// variable `_FILE` y el motivo basta para ir a arreglar el montaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretFileError {
    /// No existe, no se puede leer o no es un archivo regular.
    Ilegible,
    /// Supera [`MAX_SECRET_FILE_LEN`].
    DemasiadoGrande,
    /// Está vacío una vez recortado el blanco final.
    Vacio,
    /// No es UTF-8: un secreto de texto no puede llevar bytes arbitrarios.
    NoEsUtf8,
}

impl fmt::Display for SecretFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ilegible => "el archivo de secreto no existe, no es regular o no se puede leer",
            Self::DemasiadoGrande => "el archivo de secreto supera el tamaño máximo permitido",
            Self::Vacio => "el archivo de secreto está vacío",
            Self::NoEsUtf8 => "el archivo de secreto no es texto UTF-8",
        })
    }
}

/// Lee un secreto de un archivo montado, acotado y sin filtrar nada.
///
/// El archivo tiene que existir, ser regular —un enlace a un archivo regular
/// vale: así montan algunos secretos—, no superar [`MAX_SECRET_FILE_LEN`] y
/// no quedar vacío tras recortar **solo** el blanco final, que es el salto de
/// línea que todo editor y todo `echo` dejan. El blanco inicial se conserva:
/// recortarlo cambiaría la clave en silencio.
pub fn leer_de_archivo(ruta: &Path) -> Result<SecretString, SecretFileError> {
    let metadatos = std::fs::metadata(ruta).map_err(|_| SecretFileError::Ilegible)?;

    if !metadatos.is_file() {
        return Err(SecretFileError::Ilegible);
    }

    if metadatos.len() > MAX_SECRET_FILE_LEN {
        return Err(SecretFileError::DemasiadoGrande);
    }

    // Se lee con tope aunque los metadatos ya acotaran: entre el `metadata` y
    // la lectura el archivo podría crecer, y el tope es el que manda.
    let mut contenido = Vec::new();
    std::fs::File::open(ruta)
        .and_then(|archivo| {
            archivo
                .take(MAX_SECRET_FILE_LEN + 1)
                .read_to_end(&mut contenido)
        })
        .map_err(|_| SecretFileError::Ilegible)?;

    if contenido.len() as u64 > MAX_SECRET_FILE_LEN {
        return Err(SecretFileError::DemasiadoGrande);
    }

    let texto = String::from_utf8(contenido).map_err(|_| SecretFileError::NoEsUtf8)?;
    let valor = texto.trim_end();

    if valor.is_empty() {
        return Err(SecretFileError::Vacio);
    }

    Ok(SecretString::new(valor.to_owned()))
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("SecretString").field(&REDACTED).finish()
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED)
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_SECRET_FILE_LEN, REDACTED, SecretFileError, SecretString, leer_de_archivo};

    /// El valor de una credencial no aparece ni en `Debug` ni en `Display`, y sí
    /// sale por el único camino que existe para leerlo.
    #[test]
    fn un_secreto_no_se_publica_al_formatearse() {
        const VALOR: &str = "credencial-distinguible-000000000000000000000000000000";
        let secreto = SecretString::new(VALOR.to_owned());

        for formateado in [format!("{secreto:?}"), format!("{secreto}")] {
            assert!(
                !formateado.contains(VALOR),
                "el secreto no puede aparecer formateado: {formateado}"
            );
            assert!(
                formateado.contains(REDACTED),
                "el secreto tiene que salir redactado: {formateado}"
            );
        }

        assert_eq!(
            secreto.expose(),
            VALOR,
            "el valor tiene que salir íntegro por `expose`"
        );
    }

    /// Escribe un archivo de secreto de prueba y devuelve su directorio y ruta.
    fn archivo(contenido: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let ruta = dir.path().join("secreto");
        std::fs::write(&ruta, contenido).expect("el archivo de secreto se escribe");

        (dir, ruta)
    }

    /// El salto de línea final se recorta; el valor llega íntegro.
    #[test]
    fn un_secreto_de_archivo_se_lee_recortando_el_blanco_final() {
        let (_dir, ruta) = archivo(b"secreto-de-archivo-distinguible\r\n");

        let secreto = leer_de_archivo(&ruta).expect("un archivo de secreto válido se lee");

        assert_eq!(secreto.expose(), "secreto-de-archivo-distinguible");
    }

    /// Ausente, directorio, vacío, enorme y no UTF-8: cada uno con su motivo y
    /// sin publicar ruta ni contenido.
    #[test]
    fn un_archivo_de_secreto_invalido_falla_con_su_motivo() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");

        assert_eq!(
            leer_de_archivo(&dir.path().join("no-existe")).err(),
            Some(SecretFileError::Ilegible)
        );
        assert_eq!(
            leer_de_archivo(dir.path()).err(),
            Some(SecretFileError::Ilegible),
            "un directorio no es un archivo de secreto"
        );

        let (_dir, ruta) = archivo(b"  \n");
        assert_eq!(
            leer_de_archivo(&ruta).err(),
            Some(SecretFileError::Vacio),
            "solo blanco es un secreto vacío"
        );

        let (_dir, ruta) = archivo(&vec![b'a'; MAX_SECRET_FILE_LEN as usize + 1]);
        assert_eq!(
            leer_de_archivo(&ruta).err(),
            Some(SecretFileError::DemasiadoGrande)
        );

        let (_dir, ruta) = archivo(&[0xff, 0xfe, 0x00]);
        assert_eq!(
            leer_de_archivo(&ruta).err(),
            Some(SecretFileError::NoEsUtf8)
        );
    }
}

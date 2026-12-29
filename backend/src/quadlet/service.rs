//! Leer la definición de una quadlet.
//!
//! Crear, editar y borrar ya no viven aquí: son texto entero y
//! borrado por capas por el pipeline seguro del editor. Queda la
//! lectura tipada para la ficha de inspección.

use std::path::Path;

use super::{DefinicionLeida, Quadlet, QuadletError, store};

/// Lee una quadlet existente: devuelve su tipo y sus campos.
///
/// Es la operación más simple de las tres y la única que **no** toca systemd:
/// leer no cambia nada, así que no hay recarga. La
/// identidad se resuelve como en la edición ([`Quadlet::from_file_name`]) —con su
/// misma validación de nombre y tipo—, el fichero se lee del directorio canónico y
/// el contenido se parsea de vuelta al struct tipado
/// ([`DefinicionLeida::parse`]). Que el fichero exista lo decide la lectura: si no
/// está, es [`QuadletError::NotFound`].
pub async fn leer(dir: &Path, recurso: &str) -> Result<DefinicionLeida, QuadletError> {
    let objetivo = Quadlet::from_file_name(recurso)?;
    let contenido = store::leer(dir, &objetivo.file_name).await?;

    Ok(DefinicionLeida::parse(&objetivo, &contenido))
}

#[cfg(test)]
mod tests {
    use crate::quadlet::QuadletError;

    use super::leer;

    /// Un fichero de quadlet ya escrito, con el contenido que se le dé.
    fn fichero(dir: &std::path::Path, nombre: &str, contenido: &str) {
        std::fs::write(dir.join(nombre), contenido).expect("el fichero de prueba se escribe");
    }

    /// Escenario «Lectura correcta»: una quadlet existente devuelve su tipo y sus
    /// campos, sin tocar el fichero. La lectura no necesita systemd: por eso no
    /// lo recibe.
    #[tokio::test]
    async fn leer_una_quadlet_devuelve_sus_campos() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let contenido = "[Container]\nImage=nginx\nContainerName=web\nPublishPort=8080:80\n";
        fichero(dir.path(), "web.container", contenido);

        let draft = leer(dir.path(), "web.container")
            .await
            .expect("la lectura tiene que salir bien");

        assert_eq!(draft.name, "web");
        assert_eq!(draft.kind, "container");
        assert_eq!(draft.image.as_deref(), Some("nginx"));
        assert_eq!(draft.container_name.as_deref(), Some("web"));
        assert_eq!(draft.publish_ports, ["8080:80"]);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("web.container"))
                .expect("el fichero sigue ahí"),
            contenido,
            "leer no puede tocar el fichero"
        );
    }

    /// Escenario «Quadlet inexistente»: `NotFound`.
    #[tokio::test]
    async fn leer_algo_que_no_existe_es_not_found() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");

        let error = leer(dir.path(), "web.container")
            .await
            .expect_err("no se puede leer una quadlet que no existe");

        assert!(
            matches!(error, QuadletError::NotFound { .. }),
            "se esperaba «no existe»: {error}"
        );
    }

    /// Y el nombre se resuelve con la misma validación que la edición: un nombre
    /// no admisible o un tipo no creable no llegan a mirar el disco.
    #[tokio::test]
    async fn leer_un_nombre_no_admisible_es_invalid_name() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");

        let error = leer(dir.path(), "web")
            .await
            .expect_err("un nombre sin extensión no es una quadlet");

        assert!(
            matches!(error, QuadletError::InvalidName { .. }),
            "se esperaba un nombre inválido: {error}"
        );
    }
}

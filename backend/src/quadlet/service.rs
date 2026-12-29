//! Leer la definición y borrar el fichero de una quadlet.
//!
//! Crear y editar ya no viven aquí: son texto entero por el
//! pipeline seguro del editor. Quedan la lectura tipada para la
//! ficha de inspección y el borrado de archivo, que el PR 5 de la
//! fase 2 convierte en borrado por capas.

use std::path::Path;

use crate::systemd::SystemdClient;

use super::{Quadlet, QuadletDraft, QuadletError, store};

/// Lee una quadlet existente: devuelve su tipo y sus campos.
///
/// Es la operación más simple de las tres y la única que **no** toca systemd:
/// leer no cambia nada, así que no hay recarga. La
/// identidad se resuelve como en la edición ([`Quadlet::from_file_name`]) —con su
/// misma validación de nombre y tipo—, el fichero se lee del directorio canónico y
/// el contenido se parsea de vuelta al struct tipado
/// ([`QuadletDraft::parse`]). Que el fichero exista lo decide la lectura: si no
/// está, es [`QuadletError::NotFound`].
pub async fn leer(dir: &Path, recurso: &str) -> Result<QuadletDraft, QuadletError> {
    let objetivo = Quadlet::from_file_name(recurso)?;
    let contenido = store::leer(dir, &objetivo.file_name).await?;

    Ok(QuadletDraft::parse(&objetivo, &contenido))
}

/// Borra una quadlet existente: elimina su fichero y recarga systemd.
///
/// La identidad es el nombre de fichero `recurso`. El borrado del fichero es lo
/// que decide si había algo: si no existía, [`store::borrar`] devuelve
/// [`QuadletError::NotFound`] y **no** se recarga. Si existía, se elimina y se
/// pide `daemon-reload` para que el gestor olvide la unidad generada.
///
/// No se para la unidad antes de borrarla: eso es una acción de control sobre la
/// unidad ([`crate::systemd::UnitAction`]) y es responsabilidad de quien la pide;
/// el borrado del fichero se limita a lo que el fichero representa.
pub async fn borrar(
    dir: &Path,
    systemd: &dyn SystemdClient,
    recurso: &str,
) -> Result<Quadlet, QuadletError> {
    let objetivo = Quadlet::from_file_name(recurso)?;

    store::borrar(dir, &objetivo.file_name).await?;

    if let Err(causa) = systemd.reload().await {
        tracing::warn!(
            fichero = %objetivo.file_name,
            error = %causa,
            "la quadlet se borró pero systemd no recargó: hay que recargar a mano"
        );

        return Err(QuadletError::Systemd(causa));
    }

    Ok(objetivo)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::quadlet::QuadletError;
    use crate::systemd::SystemdError;
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::DobleQueFalla;

    use super::{borrar, leer};

    /// Un fichero de quadlet ya escrito, con el contenido que se le dé.
    fn fichero(dir: &std::path::Path, nombre: &str, contenido: &str) {
        std::fs::write(dir.join(nombre), contenido).expect("el fichero de prueba se escribe");
    }

    /// Escenario «Borrado correcto»: el fichero desaparece y systemd recarga.
    #[tokio::test]
    async fn borra_el_fichero_y_recarga_systemd() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        fichero(dir.path(), "web.container", "[Container]\nImage=nginx\n");
        let systemd = Arc::new(FakeSystemd::new());

        let quadlet = borrar(dir.path(), systemd.as_ref(), "web.container")
            .await
            .expect("el borrado tiene que salir bien");

        assert_eq!(quadlet.file_name, "web.container");
        assert_eq!(quadlet.unit_name.as_str(), "web.service");
        assert!(
            !dir.path().join("web.container").exists(),
            "el fichero tenía que desaparecer"
        );
        assert_eq!(systemd.recargas(), 1, "systemd tiene que recargar una vez");
    }

    /// Escenario «Borrado de algo inexistente»: `NotFound` sin recargar y sin
    /// efectos.
    #[tokio::test]
    async fn borrar_algo_que_no_existe_es_not_found_y_no_recarga() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());

        let error = borrar(dir.path(), systemd.as_ref(), "web.container")
            .await
            .expect_err("no se puede borrar lo que no existe");

        assert!(
            matches!(error, QuadletError::NotFound { .. }),
            "se esperaba «no existe»: {error}"
        );
        assert_eq!(systemd.recargas(), 0, "no se recarga si no se borró nada");
    }

    /// Un fallo de transporte durante la recarga tras borrar se propaga tipado.
    #[tokio::test]
    async fn un_fallo_de_transporte_al_borrar_se_propaga() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        fichero(dir.path(), "web.container", "[Container]\nImage=nginx\n");
        let systemd = DobleQueFalla::con(|| SystemdError::Transport {
            causa: Box::new(std::io::Error::other("no hay bus")),
        });

        let error = borrar(dir.path(), &systemd, "web.container")
            .await
            .expect_err("un bus que no contesta no puede dar el borrado por bueno");

        assert!(
            matches!(error, QuadletError::Systemd(SystemdError::Transport { .. })),
            "se esperaba un fallo de transporte: {error}"
        );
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

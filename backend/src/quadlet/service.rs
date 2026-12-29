//! La orquestación de las operaciones sobre quadlets: leer, crear, editar y borrar.
//!
//! Es el único sitio donde los pasos de la creación se ponen en fila, y el orden
//! no es negociable:
//!
//! 1. **validar** el nombre y el tipo (sin tocar el disco),
//! 2. comprobar la **unicidad** del nombre en el directorio,
//! 3. **escribir** el fichero (sin pisar),
//! 4. **recargar** systemd por D-Bus, que es lo que hace visible la quadlet.
//!
//! El éxito depende del fichero y de la recarga, no de una tabla: sin base de
//! datos no hay registro posterior que pueda fallar después del hecho. El
//! registro de la operación es un evento estructurado de tracing que emite la
//! capa API, con el actor de la sesión si la hay.
//!
//! Si systemd contesta que no —o no contesta— después de que el fichero esté
//! escrito, la creación se da por fallida, pero el fichero se queda en disco:
//! borrarlo sería deshacer una escritura que sí ocurrió, y un `daemon-reload`
//! posterior lo haría visible igualmente. El fallo se registra en el log para
//! que quede la traza.

use std::path::Path;

use crate::systemd::SystemdClient;

use super::{Quadlet, QuadletDraft, QuadletError, store};

/// Crea una quadlet y la deja visible para systemd.
///
/// `dir` es el directorio canónico ([`crate::config::Config::quadlet_dir`]) y
/// `systemd` el cliente del bus de usuario: las dos dependencias entran por
/// parámetro —y no se leen de dentro— para que las pruebas las fijen sin bus y
/// sin tocar el home del usuario.
pub async fn crear(
    dir: &Path,
    systemd: &dyn SystemdClient,
    draft: QuadletDraft,
) -> Result<Quadlet, QuadletError> {
    // 1. Validar sin tocar el disco: nombre, tipo y unidad que le toca.
    let quadlet = draft.quadlet()?;
    // 2. Derivar el contenido de los campos tipados, nunca de un cuerpo.
    let contenido = draft.render()?;
    // 3. Unicidad antes de escribir: el destino no se toca si el nombre está en uso.
    if store::existe(dir, &quadlet.file_name).await? {
        return Err(QuadletError::Duplicate {
            file_name: quadlet.file_name,
        });
    }
    // 4. Escribir sin pisar. La vuelta a comprobar la da `create_new`.
    store::escribir(dir, &quadlet.file_name, &contenido).await?;
    // 5. Hacerla visible: sin recarga, la unidad de esta quadlet no existe. Si la
    //    recarga falla, el fichero se queda en disco y se deja la traza.
    if let Err(causa) = systemd.reload().await {
        tracing::warn!(
            fichero = %quadlet.file_name,
            error = %causa,
            "la quadlet quedó escrita pero systemd no recargó"
        );

        return Err(QuadletError::Systemd(causa));
    }
    Ok(quadlet)
}

/// Edita una quadlet existente: reescribe su fichero y recarga systemd.
///
/// El orden sigue el de la creación —validar, escribir, recargar— con dos
/// diferencias que son la esencia de la edición:
///
/// 1. **La identidad la fija el recurso**, no el cuerpo: se resuelve del nombre
///    de fichero `recurso` ([`Quadlet::from_file_name`]) y el borrador tiene que
///    describir exactamente ese recurso ([`QuadletDraft::describe_a`]); editar
///    nunca renombra.
/// 2. **La existencia se comprueba antes de renderizar**: editar una quadlet que
///    no existe es un [`QuadletError::NotFound`] y el disco no se toca.
/// 3. **El fichero actual tiene que ser canónico**: si difiere del render
///    de sus campos modelados —comentarios, claves desconocidas, secciones
///    ajenas, formato no canónico—, la edición se bloquea con
///    [`QuadletError::UnmodelledContent`] y el fichero queda intacto, en
///    vez de perder ese contenido en silencio al reescribir.
///
/// Entre esa comprobación y el `rename` de [`store::reescribir`] cabe un borrado
/// concurrente —la carrera se acepta y está razonada allí—: si ocurre, el fichero
/// vuelve a estar, con el contenido nuevo, y la edición se da por buena. Es un
/// solape de dos peticiones sobre el mismo nombre, no una edición sobre algo que
/// no existe: la petición que llega aquí sí lo encontró.
///
/// La reescritura es atómica ([`store::reescribir`]) y el contenido sale siempre
/// del struct tipado ([`QuadletDraft::render`]), nunca de un cuerpo: un valor con
/// estructura se rechaza con [`QuadletError::InvalidValue`] **antes** de escribir
/// nada, así que el fichero original queda intacto.
pub async fn editar(
    dir: &Path,
    systemd: &dyn SystemdClient,
    recurso: &str,
    draft: QuadletDraft,
) -> Result<Quadlet, QuadletError> {
    // 1. La identidad la fija el recurso: su nombre de fichero resuelve tipo y
    //    unidad. Un nombre que no vale se rechaza antes de tocar el disco.
    let objetivo = Quadlet::from_file_name(recurso)?;
    // 2. El borrador tiene que ser del tipo creable y describir **este** recurso:
    //    un intento de renombrar (o de cambiar el tipo) es `InvalidName`.
    draft.validate()?;
    draft.describe_a(&objetivo.file_name)?;
    // 3. La quadlet tiene que existir; si no, `NotFound` y el disco intacto.
    //    Se lee el contenido actual porque la guarda canónica lo necesita:
    //    la lectura ya distingue «no existe» de «no se puede leer».
    let actual = store::leer(dir, &objetivo.file_name).await?;
    // 4. Derivar el contenido de los campos tipados. La sanitización ocurre aquí,
    //    así que un valor con estructura no llega a tocar el fichero. Va antes
    //    de la guarda canónica: un borrador inválido es `InvalidValue` aunque
    //    el fichero tampoco sea canónico.
    let contenido = draft.render()?;
    // 5. Guarda sin pérdida: el fichero actual tiene que ser exactamente el
    //    render canónico de sus campos modelados. Si lleva comentarios,
    //    claves desconocidas, secciones ajenas o formato no canónico —o ni
    //    siquiera renderiza, como un contenedor sin `Image=`—, reescribir
    //    desde el struct tipado perdería contenido en silencio y la edición
    //    se bloquea con el fichero intacto.
    let canonico = QuadletDraft::parse(&objetivo, &actual).render();
    if !matches!(&canonico, Ok(render) if render == &actual) {
        return Err(QuadletError::UnmodelledContent {
            file_name: objetivo.file_name,
        });
    }
    // 6. Reescribir de forma atómica: el original sólo cambia cuando el temporal
    //    está entero.
    store::reescribir(dir, &objetivo.file_name, &contenido).await?;
    // 7. Hacer visible el cambio. Si la recarga falla, el fichero queda reescrito
    //    —deshacerlo sería deshacer una escritura que sí ocurrió— y se deja la
    //    traza para que el operador sepa que hay que recargar a mano.
    if let Err(causa) = systemd.reload().await {
        tracing::warn!(
            fichero = %objetivo.file_name,
            error = %causa,
            "la quadlet quedó reescrita pero systemd no recargó: hay que recargar a mano"
        );

        return Err(QuadletError::Systemd(causa));
    }
    Ok(objetivo)
}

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

    use crate::quadlet::{QuadletDraft, QuadletError};
    use crate::systemd::SystemdError;
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::DobleQueFalla;

    use super::{borrar, crear, editar, leer};

    /// Un contenedor con lo mínimo.
    fn contenedor(name: &str) -> QuadletDraft {
        QuadletDraft {
            name: name.to_owned(),
            kind: "container".to_owned(),
            image: Some("docker.io/library/nginx:latest".to_owned()),
            ..QuadletDraft::default()
        }
    }

    /// Escenario «Escritura correcta» + «Recarga tras crear»: el fichero queda
    /// escrito y systemd recarga, sin base de datos de por medio.
    #[tokio::test]
    async fn crea_el_fichero_y_recarga_systemd() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());

        let quadlet = crear(dir.path(), systemd.as_ref(), contenedor("web"))
            .await
            .expect("la creación tiene que salir bien");

        assert_eq!(quadlet.file_name, "web.container");
        assert_eq!(quadlet.unit_name.as_str(), "web.service");

        let contenido = std::fs::read_to_string(dir.path().join("web.container"))
            .expect("el fichero tiene que estar escrito");
        assert!(
            contenido.contains("Image=docker.io/library/nginx:latest"),
            "el fichero no lleva la imagen: {contenido}"
        );

        assert_eq!(systemd.recargas(), 1, "systemd tiene que recargar una vez");
    }

    /// Escenario «Nombre ya en uso»: la validación de unicidad va **antes** de
    /// escribir, así que el destino queda intacto y no se recarga.
    #[tokio::test]
    async fn un_nombre_que_ya_esta_no_escribe_ni_recarga() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let destino = dir.path().join("web.container");
        std::fs::write(&destino, "lo de antes").expect("el fichero previo se escribe");

        let systemd = Arc::new(FakeSystemd::new());

        let error = crear(dir.path(), systemd.as_ref(), contenedor("web"))
            .await
            .expect_err("un nombre ya en uso no puede crear nada");

        assert!(
            matches!(error, QuadletError::Duplicate { .. }),
            "se esperaba un duplicado: {error}"
        );
        assert_eq!(
            std::fs::read_to_string(&destino).expect("el original sigue ahí"),
            "lo de antes",
            "se pisó el fichero que ya existía"
        );
        assert_eq!(
            systemd.recargas(),
            0,
            "no se recarga si no se escribió nada"
        );
    }

    /// Un nombre inválido se rechaza antes de tocar el disco.
    #[tokio::test]
    async fn un_nombre_invalido_no_escribe_nada() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());

        let error = crear(dir.path(), systemd.as_ref(), contenedor("web malo"))
            .await
            .expect_err("un nombre inválido no puede crear nada");

        assert!(
            matches!(error, QuadletError::InvalidName { .. }),
            "se esperaba un nombre inválido: {error}"
        );
        assert_eq!(
            std::fs::read_dir(dir.path())
                .expect("el directorio se puede leer")
                .count(),
            0,
            "el directorio tiene que quedar vacío"
        );
    }

    /// Una recarga que falla deja la creación incompleta y se da por fallida.
    #[tokio::test]
    async fn una_recarga_que_falla_da_la_creacion_por_fallida() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let systemd = DobleQueFalla::con(|| SystemdError::ReloadFailed {
            causa: Box::new(std::io::Error::other("el gestor dijo que no")),
        });

        let error = crear(dir.path(), &systemd, contenedor("web"))
            .await
            .expect_err("una recarga fallida no puede dar la creación por buena");

        assert!(
            matches!(
                error,
                QuadletError::Systemd(SystemdError::ReloadFailed { .. })
            ),
            "se esperaba un fallo de recarga: {error}"
        );
    }

    /// Un fichero de quadlet ya escrito, con el contenido que se le dé.
    fn fichero(dir: &std::path::Path, nombre: &str, contenido: &str) {
        std::fs::write(dir.join(nombre), contenido).expect("el fichero de prueba se escribe");
    }

    /// Escenario «Edición correcta»: el fichero se reescribe desde el struct
    /// tipado —reemplazando lo que hubiera— y systemd recarga.
    #[tokio::test]
    async fn edita_el_fichero_y_recarga_systemd() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        fichero(dir.path(), "web.container", "[Container]\nImage=vieja\n");
        let systemd = Arc::new(FakeSystemd::new());

        let quadlet = editar(
            dir.path(),
            systemd.as_ref(),
            "web.container",
            contenedor("web"),
        )
        .await
        .expect("la edición tiene que salir bien");

        assert_eq!(quadlet.file_name, "web.container");
        assert_eq!(quadlet.unit_name.as_str(), "web.service");

        assert_eq!(
            std::fs::read_to_string(dir.path().join("web.container"))
                .expect("el fichero tiene que estar"),
            "[Container]\nImage=docker.io/library/nginx:latest\n",
            "el contenido tiene que salir del struct tipado, reemplazando el de antes"
        );
        assert_eq!(systemd.recargas(), 1, "systemd tiene que recargar una vez");
    }

    /// Escenario «Quadlet inexistente»: `NotFound`, el directorio queda intacto y
    /// **no** se recarga.
    #[tokio::test]
    async fn editar_algo_que_no_existe_es_not_found_y_no_recarga() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());

        let error = editar(
            dir.path(),
            systemd.as_ref(),
            "web.container",
            contenedor("web"),
        )
        .await
        .expect_err("no se puede editar una quadlet que no existe");

        assert!(
            matches!(error, QuadletError::NotFound { .. }),
            "se esperaba «no existe»: {error}"
        );
        assert_eq!(
            std::fs::read_dir(dir.path())
                .expect("el directorio se puede leer")
                .count(),
            0,
            "el directorio tiene que quedar intacto"
        );
        assert_eq!(
            systemd.recargas(),
            0,
            "no se recarga si no se escribió nada"
        );
    }

    /// Escenario «Intento de renombrado»: editar nunca renombra. `InvalidName`, el
    /// fichero original intacto y sin recargar.
    #[tokio::test]
    async fn editar_con_otro_nombre_es_invalid_name_y_no_toca_nada() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        fichero(dir.path(), "web.container", "lo de antes");
        let systemd = Arc::new(FakeSystemd::new());

        // El recurso es `web.container`, pero el borrador pretente otro stem.
        let error = editar(
            dir.path(),
            systemd.as_ref(),
            "web.container",
            contenedor("otro"),
        )
        .await
        .expect_err("renombrar no está permitido");

        assert!(
            matches!(error, QuadletError::InvalidName { .. }),
            "se esperaba un nombre inválido: {error}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("web.container"))
                .expect("el original sigue ahí"),
            "lo de antes",
            "un intento de renombrado no puede tocar el fichero"
        );
        assert_eq!(systemd.recargas(), 0);
    }

    /// Escenario «Valor con caracteres prohibidos»: `InvalidValue` y el fichero
    /// original **intacto** —la validación va antes de tocar el disco—.
    #[tokio::test]
    async fn editar_con_un_valor_invalido_es_invalid_value_y_no_toca_el_fichero() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        fichero(dir.path(), "web.container", "lo de antes");
        let systemd = Arc::new(FakeSystemd::new());

        let inyectado = QuadletDraft {
            image: Some("nginx\nUser=root".to_owned()),
            ..contenedor("web")
        };

        let error = editar(dir.path(), systemd.as_ref(), "web.container", inyectado)
            .await
            .expect_err("un valor con salto de línea no puede colarse");

        assert!(
            matches!(error, QuadletError::InvalidValue { field: "image" }),
            "se esperaba un valor inválido: {error}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("web.container"))
                .expect("el original sigue ahí"),
            "lo de antes",
            "un valor inválido no puede modificar el fichero"
        );
        assert_eq!(systemd.recargas(), 0);
    }

    /// Escenario «Error de recarga»: la edición completa pero `daemon-reload`
    /// falla, así que la operación se da por fallida, con el fichero ya
    /// reescrito.
    #[tokio::test]
    async fn una_recarga_que_falla_da_la_edicion_por_fallida() {
        let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
        fichero(dir.path(), "web.container", "[Container]\nImage=vieja\n");
        let systemd = DobleQueFalla::con(|| SystemdError::ReloadFailed {
            causa: Box::new(std::io::Error::other("el gestor dijo que no")),
        });

        let error = editar(dir.path(), &systemd, "web.container", contenedor("web"))
            .await
            .expect_err("una recarga fallida no puede dar la edición por buena");

        assert!(
            matches!(
                error,
                QuadletError::Systemd(SystemdError::ReloadFailed { .. })
            ),
            "se esperaba un fallo de recarga: {error}"
        );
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

    /// Escenario «Edición sin pérdida»: un fichero con clave no modelada,
    /// comentario, sección ajena o formato no canónico no se reescribe.
    #[tokio::test]
    async fn editar_contenido_no_modelado_se_bloquea_sin_tocar_el_fichero() {
        for contenido in [
            "[Container]\nImage=vieja\nUser=1000\n",
            "# un comentario\n[Container]\nImage=vieja\n",
            "[Container]\nImage=vieja\n[Service]\nRestart=always\n",
            "[Container]\nImage = vieja\n",
            "[Container]\nContainerName=web\n",
        ] {
            let dir = tempfile::tempdir().expect("se tiene que poder crear un directorio temporal");
            fichero(dir.path(), "web.container", contenido);
            let systemd = Arc::new(FakeSystemd::new());

            let error = editar(
                dir.path(),
                systemd.as_ref(),
                "web.container",
                contenedor("web"),
            )
            .await
            .expect_err("editar contenido no modelado tiene que bloquearse");

            assert!(
                matches!(error, QuadletError::UnmodelledContent { .. }),
                "se esperaba contenido no modelado para {contenido:?}: {error}"
            );
            assert_eq!(
                std::fs::read_to_string(dir.path().join("web.container"))
                    .expect("el fichero sigue ahí"),
                contenido,
                "el fichero tiene que quedar intacto"
            );
            assert_eq!(systemd.recargas(), 0, "sin edición no hay recarga");
        }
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

    /// Los tres caminos de creación: tarjeta nueva y servicio en tarjeta
    /// nacen con etiqueta, el recurso sin ella, y nada se arranca.
    #[tokio::test]
    async fn los_tres_caminos_crean_sin_arrancar_nada() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());

        // Tarjeta nueva: primer servicio con la etiqueta puesta.
        let mut primero = contenedor("web");
        primero.stack = Some("atareao".to_owned());
        crear(dir.path(), systemd.as_ref(), primero)
            .await
            .expect("la tarjeta nueva se crea");
        // Servicio en tarjeta existente: misma etiqueta.
        let mut segundo = contenedor("db");
        segundo.stack = Some("atareao".to_owned());
        segundo.networks = vec!["web-net.network".to_owned()];
        crear(dir.path(), systemd.as_ref(), segundo)
            .await
            .expect("el servicio en tarjeta se crea");
        // Recurso: sin etiqueta.
        crear(
            dir.path(),
            systemd.as_ref(),
            QuadletDraft {
                name: "web-net".to_owned(),
                kind: "network".to_owned(),
                ..QuadletDraft::default()
            },
        )
        .await
        .expect("el recurso se crea");

        let web = std::fs::read_to_string(dir.path().join("web.container")).expect("web existe");
        assert!(web.contains("Label=podpot.stack=atareao"), "{web}");
        let db = std::fs::read_to_string(dir.path().join("db.container")).expect("db existe");
        assert!(db.contains("Label=podpot.stack=atareao"), "{db}");
        assert!(db.contains("Network=web-net.network"), "{db}");
        let red = std::fs::read_to_string(dir.path().join("web-net.network")).expect("red existe");
        assert!(!red.contains("podpot.stack"), "{red}");
        assert_eq!(systemd.acciones(), 0, "crear no arranca nada");
        assert_eq!(systemd.recargas(), 3);
    }

    /// Crear `.pod` se rechaza; crear `.image` y `.build` funciona.
    #[tokio::test]
    async fn pod_fuera_image_y_build_dentro() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());

        let error = crear(
            dir.path(),
            systemd.as_ref(),
            QuadletDraft {
                name: "web".to_owned(),
                kind: "pod".to_owned(),
                ..QuadletDraft::default()
            },
        )
        .await
        .expect_err("un pod no se puede crear");
        assert!(matches!(error, QuadletError::InvalidKind { .. }), "{error}");
        assert!(!dir.path().join("web.pod").exists());

        crear(
            dir.path(),
            systemd.as_ref(),
            QuadletDraft {
                name: "web".to_owned(),
                kind: "image".to_owned(),
                image: Some("docker.io/library/nginx:latest".to_owned()),
                ..QuadletDraft::default()
            },
        )
        .await
        .expect("la imagen se crea");
        crear(
            dir.path(),
            systemd.as_ref(),
            QuadletDraft {
                name: "app".to_owned(),
                kind: "build".to_owned(),
                image_tag: Some("localhost/app:latest".to_owned()),
                file: Some("Containerfile".to_owned()),
                ..QuadletDraft::default()
            },
        )
        .await
        .expect("la construcción se crea");
        assert_eq!(systemd.acciones(), 0, "crear no arranca nada");
    }

    /// Editar un servicio etiquetado conserva etiqueta y referencias; un
    /// `.pod` existente no se edita.
    #[tokio::test]
    async fn editar_etiquetado_conserva_etiqueta_y_referencias() {
        let dir = tempfile::tempdir().expect("directorio temporal");
        let systemd = Arc::new(FakeSystemd::new());
        let mut draft = contenedor("web");
        draft.stack = Some("atareao".to_owned());
        draft.networks = vec!["web-net.network".to_owned()];
        draft.volumes = vec!["datos.volume:/data".to_owned()];
        crear(dir.path(), systemd.as_ref(), draft.clone())
            .await
            .expect("se crea");

        draft.image = Some("docker.io/library/nginx:1.27".to_owned());
        editar(dir.path(), systemd.as_ref(), "web.container", draft)
            .await
            .expect("la edición etiquetada sale bien");
        let contenido =
            std::fs::read_to_string(dir.path().join("web.container")).expect("sigue ahí");
        assert!(
            contenido.contains("Image=docker.io/library/nginx:1.27"),
            "{contenido}"
        );
        assert!(
            contenido.contains("Label=podpot.stack=atareao"),
            "{contenido}"
        );
        assert!(contenido.contains("Network=web-net.network"), "{contenido}");
        assert!(
            contenido.contains("Volume=datos.volume:/data"),
            "{contenido}"
        );

        fichero(dir.path(), "viejo.pod", "[Pod]\nPodName=viejo\n");
        let error = editar(
            dir.path(),
            systemd.as_ref(),
            "viejo.pod",
            QuadletDraft {
                name: "viejo".to_owned(),
                kind: "pod".to_owned(),
                ..QuadletDraft::default()
            },
        )
        .await
        .expect_err("un pod no se edita");
        assert!(matches!(error, QuadletError::InvalidKind { .. }), "{error}");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("viejo.pod")).expect("intacto"),
            "[Pod]\nPodName=viejo\n"
        );
    }
}

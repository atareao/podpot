//! El vocabulario de las quadlets: tipos gobernados, identidad por
//! nombre de fichero y la definición leída para la ficha.
//!
//! Una quadlet **es** un fichero de Podman del que el generador de
//! systemd deriva una unidad. Crear y editar son texto entero por el
//! pipeline seguro del editor; aquí viven la identidad
//! ([`Quadlet::from_file_name`]), el descubrimiento, el parseo
//! conservador del modelo y la lectura tipada de la definición
//! ([`QuadletDraft::parse`]) para la ficha de inspección.
//!
//! El tipo es un enumerado cerrado y no la extensión en crudo porque
//! los que se gobiernan son cinco: `.pod`, `.kube` y `.artifact` se
//! enseñan no soportados y `.desktop` sale del mismo generador sin
//! ser una quadlet. La extensión que llega se lee con
//! [`QuadletKind::from_extension`], que es la única puerta a un
//! [`QuadletKind`].

pub mod discovery;
pub mod parse;
pub mod service;
pub mod store;

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::systemd::{SystemdError, UnitName};

/// La longitud máxima del **stem** de una quadlet.
///
/// Acota el nombre del fichero sin su extensión, para no crear un nombre que
/// ningún sistema de ficheros quiera guardar.
const MAX_STEM: usize = 200;

/// Los tipos de quadlet que podpot gobierna: crear y editar.
///
/// No es la lista de los que sabe **leer** ([`crate::systemd::QUADLET_EXTENSIONS`]
/// los conoce todos): `.pod`, `.kube` y `.artifact` se enseñan no soportados,
/// pero no se crean ni se editan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum QuadletKind {
    /// Un contenedor: genera `<stem>.service`.
    Container,
    /// Un volumen: genera `<stem>-volume.service`.
    Volume,
    /// Una red: genera `<stem>-network.service`.
    Network,
    /// Una imagen descargada: genera `<stem>-image.service`.
    Image,
    /// Una imagen construida: genera `<stem>-build.service`.
    Build,
}

impl QuadletKind {
    /// Todos los tipos que se pueden crear.
    pub const TODAS: [Self; 5] = [
        Self::Container,
        Self::Volume,
        Self::Network,
        Self::Image,
        Self::Build,
    ];

    /// Lee el tipo a partir de la extensión del fichero, sin el punto.
    ///
    /// Cualquier cosa que no sea una de las cinco extensiones gobernadas es un
    /// [`QuadletError::InvalidKind`] y **no** un valor por defecto: aceptar una
    /// extensión desconocida y escribirla sería escribir un fichero que el
    /// generador no sabe leer.
    pub fn from_extension(extension: &str) -> Result<Self, QuadletError> {
        match extension {
            "container" => Ok(Self::Container),
            "volume" => Ok(Self::Volume),
            "network" => Ok(Self::Network),
            "image" => Ok(Self::Image),
            "build" => Ok(Self::Build),
            otra => Err(QuadletError::InvalidKind {
                kind: otra.to_owned(),
            }),
        }
    }

    /// La extensión del fichero, sin el punto.
    pub const fn extension(&self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Volume => "volume",
            Self::Network => "network",
            Self::Image => "image",
            Self::Build => "build",
        }
    }

    /// La cabecera de la sección principal del fichero, sin los corchetes.
    ///
    /// Es la sección de las claves del tipo y, por tanto, la única que la
    /// lectura considera:
    /// una clave modelada escrita en otra sección no es un campo de esta quadlet.
    pub const fn seccion(&self) -> &'static str {
        match self {
            Self::Container => "Container",
            Self::Volume => "Volume",
            Self::Network => "Network",
            Self::Image => "Image",
            Self::Build => "Build",
        }
    }

    /// El nombre de unidad que systemd genera para `<stem>.<ext>`.
    ///
    /// El mapeo no es el mismo para todos: un `.container` da `<stem>.service`
    /// —el generador no añade sufijo— y los tipos con sufijo (`.volume`,
    /// `.network`, `.image`, `.build`) dan `<stem>-<ext>.service`. El nombre no se construye
    /// con `format!` y se suelta: pasa por [`UnitName::parse`], que es lo que
    /// garantiza que lo que se devuelve es un nombre de unidad de verdad.
    pub fn unit_name(&self, stem: &str) -> Result<UnitName, QuadletError> {
        let nombre = match self {
            Self::Container => format!("{stem}.service"),
            Self::Volume => format!("{stem}-volume.service"),
            Self::Network => format!("{stem}-network.service"),
            Self::Image => format!("{stem}-image.service"),
            Self::Build => format!("{stem}-build.service"),
        };

        // El nombre se construye aquí pero se **valida** al envolverlo: si el
        // `format!` hubiera producido algo que systemd no acepta, lo dice
        // `UnitName::parse` y no lo descubre luego una ruta de D-Bus.
        UnitName::parse(&nombre).map_err(QuadletError::from)
    }
}

impl fmt::Display for QuadletKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

/// Por qué no se pudo crear una quadlet.
///
/// Cada variante distingue un desenlace que no se traduce igual a HTTP: una
/// colisión es un `409`, un nombre o un tipo inválidos son un `400`, un fallo de
/// escritura es un `500` y los fallos de systemd se dejan tal y como los clasifica
/// [`crate::systemd::SystemdError`] —un `502` para la recarga o la unidad
/// rechazada, un `503` para un bus que no contesta—.
#[derive(Debug, Error)]
pub enum QuadletError {
    /// Ya existe una quadlet con ese nombre en el directorio de quadlets.
    ///
    /// El fichero destino **no se toca**: la unicidad se comprueba antes de
    /// escribir, y la escritura vuelve a negarse si algo se cuela entre medias.
    #[error("ya existe una quadlet con el fichero `{file_name}` en el directorio de quadlets")]
    Duplicate {
        /// El nombre de fichero que ya estaba en uso.
        file_name: String,
    },

    /// No existe ninguna quadlet con ese nombre en el directorio de quadlets.
    ///
    /// La identidad es el nombre de fichero `<stem>.<kind>`: si no hay fichero
    /// con ese nombre, no hay nada que editar ni que borrar. El directorio queda
    /// intacto —no se escribe ni se borra nada—.
    #[error("no existe una quadlet con el fichero `{file_name}` en el directorio de quadlets")]
    NotFound {
        /// El nombre de fichero que no se encontró.
        file_name: String,
    },

    /// El stem no es un nombre de fichero admisible.
    #[error("`{stem}` no es un nombre de quadlet válido")]
    InvalidName {
        /// El stem tal y como llegó.
        stem: String,
    },

    /// La extensión no es la de un tipo de quadlet que se pueda crear.
    #[error("`{kind}` no es un tipo de quadlet que se pueda crear")]
    InvalidKind {
        /// La extensión tal y como llegó.
        kind: String,
    },

    /// El fichero no se pudo escribir.
    ///
    /// El mensaje **no** publica la ruta: el fichero vive en el home del usuario
    /// y la traducción a HTTP responde con un mensaje genérico.
    #[error("no se pudo escribir la quadlet `{file_name}`: {causa}")]
    WriteFailed {
        /// El nombre de fichero destino.
        file_name: String,
        /// El motivo, tal y como lo informó el sistema de ficheros.
        #[source]
        causa: std::io::Error,
    },

    /// El fichero no se pudo leer.
    ///
    /// Es el hermano de [`QuadletError::WriteFailed`] para la lectura: un fallo
    /// del sistema de ficheros que **no** es «no existe» —un permiso, un
    /// directorio donde se esperaba un fichero, un contenido que no es UTF-8—. Se
    /// traduce a un `500` genérico y, como en la escritura, el mensaje **no**
    /// publica la ruta.
    #[error("no se pudo leer la quadlet `{file_name}`: {causa}")]
    ReadFailed {
        /// El nombre de fichero que no se pudo leer.
        file_name: String,
        /// El motivo, tal y como lo informó el sistema de ficheros.
        #[source]
        causa: std::io::Error,
    },

    /// El paso por systemd falló.
    ///
    /// Se reutiliza tal cual —`UnitRejected` y `Transport` incluidos— porque la
    /// traducción a HTTP de cada variante ya está decidida en un solo sitio.
    #[error(transparent)]
    Systemd(#[from] SystemdError),
}

/// La definición leída de una quadlet para la ficha de inspección.
///
/// Es un struct con campos y no un cuerpo de fichero: la lectura
/// publica solo las claves modeladas y el contenido entero vive en
/// la API del editor. Los campos por tipo van todos en el mismo
/// struct porque la respuesta es un solo objeto JSON; los que no
/// aplican a ese tipo quedan ausentes. Los opcionales ausentes **no**
/// se serializan —ni `null` ni inventados—.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QuadletDraft {
    /// El stem del fichero, sin la extensión.
    pub name: String,
    /// La extensión, sin el punto (`container`, `volume`, `network`, `image`, `build`).
    pub kind: String,
    /// La imagen del contenedor o de la descarga (`.container` y `.image`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// El `ContainerName=` del contenedor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_name: Option<String>,
    /// Los `PublishPort=` del contenedor, en orden.
    #[serde(default)]
    pub publish_ports: Vec<String>,
    /// Los `Volume=` del contenedor, en orden.
    #[serde(default)]
    pub volumes: Vec<String>,
    /// Los `Environment=` del contenedor, en orden.
    #[serde(default)]
    pub environments: Vec<String>,
    /// El `VolumeName=` del volumen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_name: Option<String>,
    /// El `NetworkName=` de la red.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_name: Option<String>,
    /// El `Subnet=` de la red.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subnet: Option<String>,
    /// La tarjeta del servicio: `Label=podpot.stack=<nombre>` (solo `.container`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
    /// Los `Network=` del contenedor, en orden: referencias por archivo o nombre.
    #[serde(default)]
    pub networks: Vec<String>,
    /// El `ImageTag=` de la construcción (`.build`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_tag: Option<String>,
    /// El `File=` de la construcción (`.build`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

impl QuadletDraft {
    /// El stem, ya sin la extensión aunque el nombre la traiga puesta.
    fn stem(&self) -> &str {
        let sufijo = format!(".{}", self.kind);
        self.name.strip_suffix(&sufijo).unwrap_or(&self.name)
    }

    /// El nombre de fichero que se va a escribir: `<stem>.<ext>`.
    pub fn file_name(&self) -> String {
        format!("{}.{}", self.stem(), self.kind)
    }

    /// El tipo, leído de la extensión.
    pub fn kind(&self) -> Result<QuadletKind, QuadletError> {
        QuadletKind::from_extension(&self.kind)
    }

    /// Parsea el **contenido de un fichero** a los campos tipados de su
    /// tipo para la ficha de inspección.
    ///
    /// La identidad —el stem y el tipo— sale de la quadlet ya resuelta
    /// ([`Quadlet::from_file_name`]), no del contenido: el fichero sólo aporta los
    /// campos. Sólo se consideran las claves **modeladas** y dentro de la sección
    /// del tipo ([`QuadletKind::seccion`]); las directivas que podpot no modela
    /// (`User=`, `Network=`…), los comentarios y las demás secciones (`[Unit]`,
    /// `[Service]`…) se ignoran. El contenido libre **no** viaja: la lectura es un
    /// struct tipado, nunca un volcado del fichero.
    ///
    /// Un campo que no esté en el fichero se queda con el valor por defecto:
    /// `None` para los opcionales y vacío para los vectores. La lectura
    /// **no** exige campos —un `.container` sin `Image=` se lee con
    /// `image: None`—: quien lee informa
    /// de lo que el fichero tiene, y es la escritura la que vuelve a exigirlos.
    ///
    /// No es falible: el contenido de un fichero que existe se lee tal cual, y las
    /// líneas que no encajan en el contrato se ignoran en vez de rechazar la
    /// lectura entera.
    pub fn parse(quadlet: &Quadlet, contenido: &str) -> Self {
        let mut draft = Self {
            name: quadlet.stem().to_owned(),
            kind: quadlet.kind.extension().to_owned(),
            ..Self::default()
        };

        // Sólo cuenta lo que está en la sección del tipo: las claves de otras
        // secciones son de otras cosas (la unidad, el servicio) y no de esta
        // quadlet.
        let mut en_objetivo = false;

        for linea in contenido.lines() {
            let linea = linea.trim();

            // Una cabecera `[Sección]` cambia de sección; nada más se interpreta.
            if let Some(nombre) = linea
                .strip_prefix('[')
                .and_then(|resto| resto.strip_suffix(']'))
            {
                en_objetivo = nombre.trim() == quadlet.kind.seccion();
                continue;
            }

            if !en_objetivo || linea.is_empty() || linea.starts_with('#') || linea.starts_with(';')
            {
                continue;
            }

            // Una línea que no sea `Clave=valor` no es un campo: se ignora.
            let Some((clave, valor)) = linea.split_once('=') else {
                continue;
            };

            let clave = clave.trim();
            let valor = valor.trim().to_owned();

            match quadlet.kind {
                QuadletKind::Container => match clave {
                    "Image" => draft.image = Some(valor),
                    "Label" => {
                        if let Some(stack) = valor.strip_prefix("podpot.stack=") {
                            draft.stack = Some(stack.to_owned());
                        }
                    }
                    "ContainerName" => draft.container_name = Some(valor),
                    "PublishPort" => draft.publish_ports.push(valor),
                    "Network" => draft.networks.push(valor),
                    "Volume" => draft.volumes.push(valor),
                    "Environment" => draft.environments.push(valor),
                    _ => {}
                },
                QuadletKind::Volume => {
                    if clave == "VolumeName" {
                        draft.volume_name = Some(valor);
                    }
                }
                QuadletKind::Network => match clave {
                    "NetworkName" => draft.network_name = Some(valor),
                    "Subnet" => draft.subnet = Some(valor),
                    _ => {}
                },
                QuadletKind::Image => {
                    if clave == "Image" {
                        draft.image = Some(valor);
                    }
                }
                QuadletKind::Build => match clave {
                    "ImageTag" => draft.image_tag = Some(valor),
                    "File" => draft.file = Some(valor),
                    _ => {}
                },
            }
        }

        draft
    }

    /// Resuelve el nombre de fichero y el de unidad generado.
    pub fn quadlet(&self) -> Result<Quadlet, QuadletError> {
        let kind = self.kind()?;
        let stem = self.stem();

        Ok(Quadlet {
            file_name: self.file_name(),
            unit_name: kind.unit_name(stem)?,
            kind,
        })
    }
}

/// El resultado de crear una quadlet.
///
/// Lleva lo que la API puede publicar y nada más: **nunca** la ruta del fichero,
/// que es un detalle del sistema de ficheros del usuario y no se publica —igual
/// que [`crate::systemd::UnitOrigin`] no se publica en el listado—.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quadlet {
    /// El nombre del fichero escrito (`web.container`).
    pub file_name: String,
    /// El nombre de la unidad que genera systemd (`web.service`).
    pub unit_name: UnitName,
    /// El tipo de quadlet creada.
    pub kind: QuadletKind,
}

impl Quadlet {
    /// Resuelve la identidad de una quadlet existente a partir de su **nombre de
    /// fichero** `<stem>.<kind>`.
    ///
    /// Es la clave de las rutas de edición y borrado: el nombre de fichero —y no
    /// el de la unidad— es lo que identifica el recurso, porque no depende del
    /// mapeo de nombres ni de ambigüedades entre tipos.
    ///
    /// El tipo se lee de la extensión —la última, para que un stem con punto
    /// (`voicebox.prod.container`) no se confunda— y el stem pasa por la misma
    /// validación que la creación: un nombre que pudiera convertirse en una ruta
    /// o que systemd no supiera leer es `InvalidName`, y una extensión que no sea
    /// de un tipo creable es `InvalidKind`. Aquí **no** se toca el disco: que el
    /// fichero exista lo comprueba quien llama.
    pub fn from_file_name(file_name: &str) -> Result<Self, QuadletError> {
        // La extensión es lo que va tras el **último** punto: un stem puede
        // llevar puntos (`voicebox.prod`), así que no vale partir por el primero.
        let (stem, extension) =
            file_name
                .rsplit_once('.')
                .ok_or_else(|| QuadletError::InvalidName {
                    stem: file_name.to_owned(),
                })?;

        if !stem_valido(stem) {
            return Err(QuadletError::InvalidName {
                stem: stem.to_owned(),
            });
        }

        let kind = QuadletKind::from_extension(extension)?;

        Ok(Self {
            file_name: file_name.to_owned(),
            unit_name: kind.unit_name(stem)?,
            kind,
        })
    }

    /// El **stem** del fichero, sin la extensión.
    ///
    /// Sale del nombre de fichero partiendo por el último punto, que es el mismo
    /// criterio con el que [`Quadlet::from_file_name`] separó el tipo: un stem con
    /// punto (`voicebox.prod.container`) conserva sus puntos.
    pub fn stem(&self) -> &str {
        self.file_name
            .rsplit_once('.')
            .map_or(self.file_name.as_str(), |(stem, _)| stem)
    }
}

/// ¿El stem puede ser el nombre de un fichero de quadlet?
///
/// No es una lista blanca de lo que systemd admite, sino de lo que podpot está
/// dispuesto a **crear**: un nombre que empiece por letra o dígito y siga con
/// letras, dígitos, `-`, `_` o `.`. Eso deja fuera lo que convertiría el nombre
/// en una ruta (`/`, `..`), lo que systemd no sabría leer (espacios, controles) y
/// los ficheros ocultos (un stem que empieza por `.`). No se admiten acentos: el
/// nombre de fichero viaja a una ruta de unidad de systemd y ahí no pinta bien
/// nada que no sea ASCII.
pub(crate) fn stem_valido(stem: &str) -> bool {
    if stem.is_empty() || stem.len() > MAX_STEM {
        return false;
    }

    let mut caracteres = stem.chars();

    let Some(primero) = caracteres.next() else {
        return false;
    };

    if !primero.is_ascii_alphanumeric() {
        return false;
    }

    caracteres
        .all(|caracter| caracter.is_ascii_alphanumeric() || matches!(caracter, '-' | '_' | '.'))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::systemd::UnitName;

    use super::{Quadlet, QuadletDraft, QuadletError, QuadletKind};

    /// Un borrador con sólo el nombre y el tipo.
    fn borrador(name: &str, kind: &str) -> QuadletDraft {
        QuadletDraft {
            name: name.to_owned(),
            kind: kind.to_owned(),
            ..QuadletDraft::default()
        }
    }

    /// Un contenedor con lo mínimo que exige su tipo.
    fn contenedor(name: &str) -> QuadletDraft {
        QuadletDraft {
            image: Some("docker.io/library/nginx:latest".to_owned()),
            ..borrador(name, "container")
        }
    }

    /// Escenario «Contenido derivado del tipo»: el tipo se lee de la extensión.
    #[test]
    fn el_tipo_se_lee_de_la_extension() {
        assert_eq!(
            QuadletKind::from_extension("container").expect("es un tipo creable"),
            QuadletKind::Container
        );
        assert_eq!(
            QuadletKind::from_extension("volume").expect("es un tipo creable"),
            QuadletKind::Volume
        );
        assert_eq!(
            QuadletKind::from_extension("network").expect("es un tipo creable"),
            QuadletKind::Network
        );
        assert_eq!(
            QuadletKind::from_extension("image").expect("es un tipo creable"),
            QuadletKind::Image
        );
        assert_eq!(
            QuadletKind::from_extension("build").expect("es un tipo creable"),
            QuadletKind::Build
        );

        for tipo in QuadletKind::TODAS {
            assert_eq!(
                QuadletKind::from_extension(tipo.extension()).expect("ida y vuelta"),
                tipo
            );
        }
    }

    /// Escenario «Extensión no permitida» y «`.desktop` excluida»: lo que no sea
    /// una extensión creable es `InvalidKind`, también una que podpot sepa leer.
    #[test]
    fn una_extension_no_creable_es_invalid_kind() {
        for extension in [
            "desktop",
            "kube",
            "pod",
            "artifact",
            "service",
            "socket",
            "container ",
            "",
        ] {
            let error =
                QuadletKind::from_extension(extension).expect_err("no puede ser un tipo creable");

            assert!(
                matches!(error, QuadletError::InvalidKind { .. }),
                "se esperaba un tipo inválido para {extension:?}: {error}"
            );
        }
    }

    /// Escenario «Nombre de unidad de contenedor»: sin sufijo de tipo.
    #[test]
    fn un_contenedor_genera_la_unidad_sin_sufijo() {
        assert_eq!(
            QuadletKind::Container
                .unit_name("web")
                .expect("es un nombre de unidad válido")
                .as_str(),
            "web.service"
        );
    }

    /// Escenario «Nombre de unidad de recurso»: `<stem>-<ext>.service`, y un
    /// stem con punto no se confunde con una extensión.
    #[test]
    fn un_recurso_genera_la_unidad_con_su_extension() {
        assert_eq!(
            QuadletKind::Volume
                .unit_name("web-data")
                .expect("válido")
                .as_str(),
            "web-data-volume.service"
        );
        assert_eq!(
            QuadletKind::Network
                .unit_name("web")
                .expect("válido")
                .as_str(),
            "web-network.service"
        );
        assert_eq!(
            QuadletKind::Image
                .unit_name("web")
                .expect("válido")
                .as_str(),
            "web-image.service"
        );
        assert_eq!(
            QuadletKind::Build
                .unit_name("web")
                .expect("válido")
                .as_str(),
            "web-build.service"
        );
        assert_eq!(
            QuadletKind::Container
                .unit_name("voicebox.prod")
                .expect("válido")
                .as_str(),
            "voicebox.prod.service"
        );
    }

    /// Escenario «Nombre libre»: un stem con letras, dígitos y separadores vale.
    #[test]
    fn los_stems_admisibles_pasan_la_validacion() {
        for bueno in ["web", "voicebox.prod", "ata-CT2000_1", "a1", "web2"] {
            Quadlet::from_file_name(&format!("{bueno}.container"))
                .unwrap_or_else(|error| panic!("{bueno:?} tendría que valer: {error}"));
        }
    }

    /// Escenario «Caracteres no válidos en el stem»: lo que convertiría el nombre
    /// en una ruta o en un nombre que systemd no lee es `InvalidName`.
    #[test]
    fn un_stem_con_caracteres_no_admisibles_es_invalid_name() {
        for malo in [
            "",
            "with space",
            "foo/bar",
            "..",
            ".hidden",
            "-foo",
            "web;rm",
            "weñ",
            "web\n",
            "web\t.container",
        ] {
            let error = Quadlet::from_file_name(&format!("{malo}.container"))
                .expect_err("no puede colarse como nombre de quadlet");

            assert!(
                matches!(error, QuadletError::InvalidName { .. }),
                "se esperaba un nombre inválido para {malo:?}: {error}"
            );
        }
    }

    /// Escenario «Contenido libre rechazado»: un campo `content` (o cualquier
    /// otro que no esté declarado) no encaja en el contrato, así que la petición
    /// se rechaza antes de llegar a tocar nada.
    #[test]
    fn el_contrato_no_admite_un_cuerpo_de_fichero_arbitrario() {
        let cuerpo = json!({
            "name": "web",
            "kind": "container",
            "content": "[Container]\nImage=lo-que-sea\n",
        });

        let error = serde_json::from_value::<QuadletDraft>(cuerpo)
            .expect_err("un cuerpo de fichero libre no puede colarse en el contrato");

        assert!(
            error.to_string().contains("content"),
            "el rechazo tiene que nombrar el campo que no encaja: {error}"
        );
    }

    /// Documenta el comportamiento actual de una colisión de stem entre tipos
    /// distintos: la unicidad es por `file_name` completo y no por stem, así que
    /// `web.container` y `web.volume` conviven —es el ajuste del spec a la
    /// decisión real de directorio canónico único—.
    #[test]
    fn dos_tipos_con_el_mismo_stem_conviven() {
        let contenedor = contenedor("web").quadlet().expect("un contenedor válido");
        let volumen = borrador("web", "volume")
            .quadlet()
            .expect("un volumen válido");

        assert_eq!(contenedor.file_name, "web.container");
        assert_eq!(volumen.file_name, "web.volume");
        assert_ne!(
            contenedor.unit_name, volumen.unit_name,
            "cada tipo genera su propia unidad"
        );
    }

    /// El borrador resuelve el fichero y la unidad que le toca.
    #[test]
    fn el_borrador_resuelve_fichero_y_unidad() {
        let quadlet = contenedor("web").quadlet().expect("un contenedor válido");

        assert_eq!(quadlet.file_name, "web.container");
        assert_eq!(
            quadlet.unit_name,
            UnitName::parse("web.service").expect("es un nombre válido")
        );
        assert_eq!(quadlet.kind, QuadletKind::Container);
    }

    /// Un nombre que ya trae la extensión se recorta: no se acaba con
    /// `web.container.container`.
    #[test]
    fn un_nombre_que_ya_trae_la_extension_no_la_duplica() {
        let draft = QuadletDraft {
            image: Some("nginx".to_owned()),
            ..borrador("web.container", "container")
        };

        assert_eq!(draft.file_name(), "web.container");
        assert_eq!(
            draft.quadlet().expect("se resuelve").file_name,
            "web.container"
        );
    }

    /// Un recurso resuelve su nombre de unidad con su sufijo.
    #[test]
    fn un_recurso_resuelve_la_unidad_con_su_sufijo() {
        let quadlet = borrador("web-data", "volume")
            .quadlet()
            .expect("un volumen válido");

        assert_eq!(quadlet.file_name, "web-data.volume");
        assert_eq!(quadlet.unit_name.as_str(), "web-data-volume.service");
        assert_eq!(quadlet.kind, QuadletKind::Volume);
    }

    /// Escenario «Edición correcta» (identidad): el nombre de fichero
    /// `<stem>.<kind>` es la clave y se resuelve a la quadlet que le toca.
    #[test]
    fn el_nombre_de_fichero_resuelve_la_identidad() {
        let quadlet = Quadlet::from_file_name("web.container").expect("es una quadlet válida");

        assert_eq!(quadlet.file_name, "web.container");
        assert_eq!(quadlet.kind, QuadletKind::Container);
        assert_eq!(quadlet.unit_name.as_str(), "web.service");
    }

    /// Cada extensión creable resuelve su tipo y el nombre de unidad que genera
    /// systemd, y el nombre de fichero se conserva tal cual.
    #[test]
    fn cada_extension_resuelve_su_tipo_y_su_unidad() {
        let casos = [
            ("web.container", QuadletKind::Container, "web.service"),
            (
                "web-data.volume",
                QuadletKind::Volume,
                "web-data-volume.service",
            ),
            (
                "web-net.network",
                QuadletKind::Network,
                "web-net-network.service",
            ),
            ("web.image", QuadletKind::Image, "web-image.service"),
            ("web.build", QuadletKind::Build, "web-build.service"),
        ];

        for (nombre, tipo, unidad) in casos {
            let quadlet = Quadlet::from_file_name(nombre)
                .unwrap_or_else(|error| panic!("{nombre:?} tendría que resolver: {error}"));

            assert_eq!(quadlet.file_name, nombre);
            assert_eq!(quadlet.kind, tipo);
            assert_eq!(quadlet.unit_name.as_str(), unidad);
        }
    }

    /// Un nombre sin extensión, con un stem no admisible o con una ruta dentro es
    /// `InvalidName`: nunca puede convertirse en una ruta de escritura.
    #[test]
    fn un_nombre_de_fichero_no_admisible_es_invalid_name() {
        for malo in [
            "",
            "web",
            "web malo.container",
            "/etc/web.container",
            "../web.container",
            ".container",
        ] {
            let error =
                Quadlet::from_file_name(malo).expect_err("no puede colarse como nombre de quadlet");

            assert!(
                matches!(error, QuadletError::InvalidName { .. }),
                "se esperaba un nombre inválido para {malo:?}: {error}"
            );
        }
    }

    /// Y una extensión que no sea de un tipo creable es `InvalidKind`.
    #[test]
    fn una_extension_no_creable_es_invalid_kind_al_resolver() {
        for malo in ["web.desktop", "web.kube", "web.", "web.service"] {
            let error =
                Quadlet::from_file_name(malo).expect_err("no puede colarse como nombre de quadlet");

            assert!(
                matches!(error, QuadletError::InvalidKind { .. }),
                "se esperaba un tipo inválido para {malo:?}: {error}"
            );
        }
    }

    /// Un contenedor con todos sus campos opcionales rellenos, para el ida y
    /// vuelta del parseo.
    fn contenedor_completo(name: &str) -> QuadletDraft {
        QuadletDraft {
            image: Some("docker.io/library/nginx:latest".to_owned()),
            container_name: Some("web".to_owned()),
            publish_ports: vec!["8080:80".to_owned(), "8443:443".to_owned()],
            volumes: vec!["web-data:/data:Z".to_owned()],
            environments: vec!["TZ=Europe/Madrid".to_owned()],
            ..borrador(name, "container")
        }
    }

    /// Escenario «Lectura de una quadlet»: el contenido de cada tipo
    /// gobernado se parsea a sus campos para la ficha de inspección.
    #[test]
    fn el_contenido_se_parsea_a_los_campos() {
        let casos = [
            (
                "web.container",
                "[Container]\nImage=docker.io/library/nginx:latest\nContainerName=web\nPublishPort=8080:80\nPublishPort=8443:443\nVolume=web-data:/data:Z\nEnvironment=TZ=Europe/Madrid\n",
                contenedor_completo("web"),
            ),
            (
                "web-data.volume",
                "[Volume]\nVolumeName=web-data\n",
                QuadletDraft {
                    volume_name: Some("web-data".to_owned()),
                    ..borrador("web-data", "volume")
                },
            ),
            (
                "web-net.network",
                "[Network]\nNetworkName=web-net\nSubnet=10.88.0.0/24\n",
                QuadletDraft {
                    network_name: Some("web-net".to_owned()),
                    subnet: Some("10.88.0.0/24".to_owned()),
                    ..borrador("web-net", "network")
                },
            ),
            (
                "web.image",
                "[Image]\nImage=docker.io/library/nginx:latest\n",
                QuadletDraft {
                    image: Some("docker.io/library/nginx:latest".to_owned()),
                    ..borrador("web", "image")
                },
            ),
            (
                "web.build",
                "[Build]\nImageTag=localhost/web:latest\nFile=Containerfile\n",
                QuadletDraft {
                    image_tag: Some("localhost/web:latest".to_owned()),
                    file: Some("Containerfile".to_owned()),
                    ..borrador("web", "build")
                },
            ),
        ];

        for (file_name, contenido, esperado) in casos {
            let quadlet = Quadlet::from_file_name(file_name).expect("es una quadlet válida");

            assert_eq!(
                QuadletDraft::parse(&quadlet, contenido),
                esperado,
                "el parseo de {file_name:?} no devolvió los campos esperados"
            );
        }
    }

    /// Escenario «Campo ausente»: lo que no está en el fichero se queda con el
    /// valor por defecto —`None` para los opcionales y
    /// vacío para los vectores—, sin inventar valores.
    #[test]
    fn un_campo_ausente_queda_ausente() {
        let quadlet = Quadlet::from_file_name("web.container").expect("es una quadlet válida");

        let leido = QuadletDraft::parse(&quadlet, "[Container]\n");

        assert_eq!(leido, borrador("web", "container"));
        assert_eq!(
            leido.image, None,
            "un contenedor sin imagen leída no la inventa"
        );
        assert!(leido.publish_ports.is_empty());
    }

    /// Y el orden de los vectores se conserva: el parseo acumula en el orden en
    /// que aparecen las líneas en el fichero.
    #[test]
    fn el_orden_de_los_vectores_se_conserva_al_parsear() {
        let quadlet = Quadlet::from_file_name("web.container").expect("es una quadlet válida");
        let contenido = "[Container]\nImage=nginx\n\
                         PublishPort=8080:80\nPublishPort=8443:443\n\
                         Volume=web-data:/data\nVolume=otra:/otra\n\
                         Environment=TZ=Europe/Madrid\nEnvironment=LANG=es_ES.UTF-8\n";

        let leido = QuadletDraft::parse(&quadlet, contenido);

        assert_eq!(leido.publish_ports, ["8080:80", "8443:443"]);
        assert_eq!(leido.volumes, ["web-data:/data", "otra:/otra"]);
        assert_eq!(leido.environments, ["TZ=Europe/Madrid", "LANG=es_ES.UTF-8"]);
    }

    /// Escenario «Contenido libre»: el parseo sólo reconoce las claves que el
    /// contrato modela **y dentro de la sección de su tipo**. Las directivas que
    /// podpot no modela, los comentarios y las otras secciones (`[Unit]`,
    /// `[Service]`) se ignoran y no se devuelven: la lectura no es un volcado del
    /// fichero.
    #[test]
    fn el_parseo_ignora_lo_que_no_modela() {
        let quadlet = Quadlet::from_file_name("web.container").expect("es una quadlet válida");
        let contenido = "\
# un comentario\n\
[Unit]\n\
Description=lo que sea\n\
[Container]\n\
Image=nginx\n\
User=root\n\
Network=host\n\
[Service]\n\
ExecStart=/usr/bin/algo\n";

        let leido = QuadletDraft::parse(&quadlet, contenido);

        assert_eq!(
            leido.image.as_deref(),
            Some("nginx"),
            "lee la clave modelada"
        );
        assert_eq!(leido.container_name, None, "no inventa campos que no están");

        // Una clave **modelada** fuera de su sección tampoco cuenta: `VolumeName=`
        // en `[Volume]` no es un campo del contenedor que se está leyendo.
        let clave_en_otra_seccion = "[Volume]\nVolumeName=otra\n[Container]\nImage=nginx\n";

        assert_eq!(
            QuadletDraft::parse(&quadlet, clave_en_otra_seccion).volume_name,
            None,
            "una clave de otro tipo no puede colarse en la lectura"
        );
    }
}

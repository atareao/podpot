//! El parseo conservador de un archivo Quadlet: la capa de intención.
//!
//! Podpot parsea las claves que el modelo necesita —etiqueta, imagen,
//! nombres personalizados, referencias declaradas, `AutoUpdate=`,
//! `LogDriver=` y dependencias de `[Unit]`— y conserva el resto sin
//! interpretarlo. Una clave desconocida **no** es error: la juzgará el
//! generador del servidor cuando exista validación (fase 2), y un parser
//! propio ambicioso sería una segunda verdad que se desincroniza cuando
//! Podman evolucione.
//!
//! Un archivo es inválido para el modelo solo si una línea no encaja en
//! la gramática INI básica, falta la sección principal de su tipo o la
//! etiqueta de tarjeta se repite con valores distintos. Los errores son
//! dato del modelo, no excepción: el archivo aparece con su error y sin
//! datos inventados, y nada de lo parseado se reescribe en disco.

use std::fmt;

use super::podman_args::{AvisoLimpieza, MotivoRiesgoLimpieza, RiesgoLimpieza, juzgar_podman_args};

/// Los tipos de Quadlet que el modelo gobierna.
///
/// No es la lista de los que se pueden **crear** hoy
/// ([`super::QuadletKind`], los cinco tipos gobernados, sin `.pod`): es
/// la de la especificación. La creación se alinea en el PR 5 de la
/// fase 1; el descubrimiento ya gobierna los cinco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoDescubierto {
    /// Un contenedor: servicio dentro de una tarjeta.
    Container,
    /// Un volumen: recurso con ficha propia.
    Volume,
    /// Una red: recurso con ficha propia.
    Network,
    /// Una imagen descargada: recurso con ficha propia.
    Image,
    /// Una imagen construida: recurso con ficha propia.
    Build,
}

impl TipoDescubierto {
    /// Los cinco tipos gobernados.
    pub const TODOS: [Self; 5] = [
        Self::Container,
        Self::Volume,
        Self::Network,
        Self::Image,
        Self::Build,
    ];

    /// Lee el tipo de la extensión del archivo, sin el punto.
    ///
    /// `None` para todo lo demás, incluidos los tipos excluidos: quien
    /// clasifica decide si es no soportado, excluido o ajeno.
    pub fn desde_extension(extension: &str) -> Option<Self> {
        match extension {
            "container" => Some(Self::Container),
            "volume" => Some(Self::Volume),
            "network" => Some(Self::Network),
            "image" => Some(Self::Image),
            "build" => Some(Self::Build),
            _ => None,
        }
    }

    /// La extensión del archivo, sin el punto.
    pub const fn extension(&self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Volume => "volume",
            Self::Network => "network",
            Self::Image => "image",
            Self::Build => "build",
        }
    }

    /// La sección principal del archivo, sin los corchetes.
    ///
    /// Es donde viven las claves del tipo: una clave modelada escrita en
    /// otra sección no es un campo de este archivo, salvo las que el
    /// propio Quadlet define fuera (`ServiceName=` en `[Install]`,
    /// dependencias en `[Unit]`).
    pub const fn seccion(&self) -> &'static str {
        match self {
            Self::Container => "Container",
            Self::Volume => "Volume",
            Self::Network => "Network",
            Self::Image => "Image",
            Self::Build => "Build",
        }
    }

    /// ¿Es un servicio (`.container`) o un recurso?
    pub const fn es_servicio(&self) -> bool {
        matches!(self, Self::Container)
    }
}

impl fmt::Display for TipoDescubierto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

/// Una referencia tal como el archivo la declara, sin resolver.
///
/// Resolverla contra recursos, nombres reales y externos es el modelo
/// del PR 2; aquí se captura la clave y el valor en crudo para no
/// fingir una resolución que todavía no existe. Incluye `Pod=` y las
/// rutas de archivos referenciados: se enseñan, no se esconden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciaDeclarada {
    /// La clave que la declara (`Network`, `Volume`, `Pod`, `File`…).
    pub clave: String,
    /// El valor tal como está escrito, recortado.
    pub valor: String,
}

/// Una dependencia declarada en `[Unit]`, sin resolver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependenciaDeclarada {
    /// La clave que la declara (`Requires`, `After`, `Wants`…).
    pub clave: String,
    /// El valor tal como está escrito, recortado. Puede llevar varias
    /// unidades separadas por espacios, como admite systemd.
    pub valor: String,
}

/// Lo que el modelo lee de un archivo Quadlet.
///
/// Todo opcional o vacío por defecto: lo que el archivo no declara no
/// se inventa. El contenido no modelado no viaja aquí; se queda en el
/// archivo, intacto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatosParseados {
    /// Valor de `Label=podpot.stack=<nombre>` en `[Container]`, si lo
    /// hay y no se repite con valores distintos. Solo agrupa
    /// contenedores; en un recurso siempre es `None`.
    pub stack: Option<String>,
    /// Todas las etiquetas `Label=` de la sección principal, en orden,
    /// como pares clave y valor (`None` si la etiqueta no lleva valor).
    pub etiquetas: Vec<(String, Option<String>)>,
    /// Imagen declarada: `Image=` en contenedor, volumen e imagen, y
    /// la imagen resultante `ImageTag=` en build.
    pub imagen: Option<String>,
    /// `ContainerName=` declarado.
    pub container_name: Option<String>,
    /// `VolumeName=` declarado.
    pub volume_name: Option<String>,
    /// `NetworkName=` declarado.
    pub network_name: Option<String>,
    /// `ServiceName=` declarado en `[Install]`.
    pub service_name: Option<String>,
    /// Política `AutoUpdate=` declarada, en crudo. El modelo la
    /// normaliza y el interruptor la gobierna sin reinventar el
    /// auto-update nativo.
    pub auto_update: Option<String>,
    /// `LogDriver=` declarado, en crudo. Si no es journald, el journal
    /// no contendrá la salida de la aplicación: discrepancia visible.
    pub log_driver: Option<String>,
    /// Referencias declaradas en la sección principal, en orden.
    pub referencias: Vec<ReferenciaDeclarada>,
    /// Dependencias declaradas en `[Unit]`, en orden.
    pub dependencias: Vec<DependenciaDeclarada>,
    /// Riesgos que pueden referenciar objetos de Podman
    /// sin que el modelo lo vea. Solo los lee el juicio de
    /// limpieza: su presencia bloquea el plan dicho,
    /// porque ante la duda se protege. `PodmanArgs=` en un
    /// contenedor solo entra si un argumento sale de la
    /// lista cerrada de permitidos sin referencia.
    pub riesgos_limpieza: Vec<RiesgoLimpieza>,
    /// Avisos de limpieza que se enseñan sin bloquear,
    /// como `--cap-add=SYS_ADMIN` en `PodmanArgs=`.
    pub avisos_limpieza: Vec<AvisoLimpieza>,
}

/// Por qué un archivo no parsea limpio para el modelo.
///
/// Cada variante es un motivo enseñable en lenguaje llano y ninguna
/// publica el contenido del archivo: línea y clase, no el texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorParseo {
    /// Una línea no encaja en la gramática INI básica.
    Gramatica {
        /// Línea física donde empieza la línea lógica, desde 1.
        linea: usize,
    },
    /// Falta la sección principal del tipo.
    SeccionPrincipalAusente {
        /// La sección que falta, sin corchetes.
        seccion: &'static str,
    },
    /// `podpot.stack` se repite con valores distintos: no hay tarjeta
    /// que inventar, así que no se elige ninguna en silencio.
    EtiquetaRepetida,
    /// `podpot.stack` está declarada sin valor: una tarjeta sin nombre
    /// no es una tarjeta.
    EtiquetaSinValor,
}

impl fmt::Display for ErrorParseo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gramatica { linea } => {
                write!(f, "la línea {linea} no encaja en la gramática del archivo")
            }
            Self::SeccionPrincipalAusente { seccion } => {
                write!(f, "falta la sección principal [{seccion}]")
            }
            Self::EtiquetaRepetida => {
                f.write_str("la etiqueta podpot.stack se repite con valores distintos")
            }
            Self::EtiquetaSinValor => f.write_str("la etiqueta podpot.stack no lleva valor"),
        }
    }
}

/// El resultado de parsear un archivo: datos y errores, sin excepción.
///
/// Con errores, los datos son solo lo que se pudo leer sin inventar; el
/// modelo marca el archivo y no actúa sobre datos no fiables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoParseo {
    /// Lo leído del archivo.
    pub datos: DatosParseados,
    /// Los errores encontrados, en orden de aparición.
    pub errores: Vec<ErrorParseo>,
}

impl ResultadoParseo {
    /// ¿Parseó sin errores?
    pub fn es_valido(&self) -> bool {
        self.errores.is_empty()
    }
}

/// Las claves de referencia que el modelo captura en la sección
/// principal, tal como se declaran.
///
/// `Image=` no está: es la imagen declarada y tiene campo propio.
/// `Pod=` sí: una referencia no soportada se enseña, no se esconde.
const CLAVES_DE_REFERENCIA: [&str; 8] = [
    "Network",
    "Volume",
    "Pod",
    "EnvironmentFile",
    "AuthFile",
    "Secret",
    "Mount",
    "File",
];

/// Las claves de dependencia de `[Unit]` que el modelo captura.
///
/// `Description=` y demás claves de unidad no son dependencias y no se
/// interpretan aquí.
const CLAVES_DE_DEPENDENCIA: [&str; 10] = [
    "After",
    "Before",
    "Requires",
    "Wants",
    "BindsTo",
    "PartOf",
    "Conflicts",
    "Requisite",
    "OnFailure",
    "PropagatesStopTo",
];

/// Parsea el contenido de un archivo de tipo conocido.
///
/// Gramática INI básica, la de systemd: comentarios con `#` o `;`,
/// cabeceras `[Sección]`, líneas `Clave=valor` y continuación con `\`
/// al final de línea. Las secciones repetidas se funden, como hace
/// systemd. Una clave desconocida se tolera sin interpretarla; una
/// línea que no encaja es error de gramática y se sigue parseando el
/// resto para no esconder los demás datos ni los demás errores.
pub fn parsear(tipo: TipoDescubierto, contenido: &str) -> ResultadoParseo {
    let mut datos = DatosParseados::default();
    let mut errores = Vec::new();
    let mut seccion: Option<String> = None;
    let mut vio_principal = false;
    let mut valores_stack: Vec<String> = Vec::new();
    let mut stack_sin_valor = false;

    for (linea, texto) in lineas_logicas(contenido) {
        let texto = texto.trim();

        if texto.is_empty() || texto.starts_with('#') || texto.starts_with(';') {
            continue;
        }

        if let Some(nombre) = cabecera_de_seccion(texto) {
            match nombre {
                Some(nombre) => {
                    vio_principal |= nombre == tipo.seccion();
                    seccion = Some(nombre.to_owned());
                }
                None => errores.push(ErrorParseo::Gramatica { linea }),
            }
            continue;
        }

        let Some((clave, valor)) = texto.split_once('=') else {
            errores.push(ErrorParseo::Gramatica { linea });
            continue;
        };

        let clave = clave.trim();
        let valor = valor.trim();

        if !clave_valida(clave) || seccion.is_none() {
            errores.push(ErrorParseo::Gramatica { linea });
            continue;
        }

        let seccion_actual = seccion.as_deref().unwrap_or_default();

        if seccion_actual == "Unit" {
            if CLAVES_DE_DEPENDENCIA.contains(&clave) {
                aplicar_dependencia(&mut datos, clave, valor);
            }
            continue;
        }

        if seccion_actual == "Install" && clave == "ServiceName" {
            datos.service_name = valor_unico(valor);
            continue;
        }

        if seccion_actual != tipo.seccion() {
            // Otra sección conocida o desconocida: su contenido no es
            // del modelo y se conserva en el archivo sin interpretarlo.
            continue;
        }

        match clave {
            "Label" => {
                aplicar_etiqueta(&mut datos, valor, &mut valores_stack, &mut stack_sin_valor);
            }
            "Image" if tipo != TipoDescubierto::Build => {
                datos.imagen = valor_unico(valor);
            }
            "ImageTag" if tipo == TipoDescubierto::Build => {
                datos.imagen = valor_unico(valor);
            }
            "ContainerName" => datos.container_name = valor_unico(valor),
            "VolumeName" => datos.volume_name = valor_unico(valor),
            "NetworkName" => datos.network_name = valor_unico(valor),
            "AutoUpdate" => datos.auto_update = valor_unico(valor),
            "LogDriver" => datos.log_driver = valor_unico(valor),
            clave if CLAVES_DE_REFERENCIA.contains(&clave) => {
                aplicar_referencia(&mut datos, clave, valor);
            }
            "PodmanArgs" if tipo == TipoDescubierto::Container && !valor.is_empty() => {
                aplicar_podman_args(&mut datos, valor);
            }
            "PodmanArgs" | "GlobalArgs" | "Rootfs" | "VolumesFrom" if !valor.is_empty() => {
                aplicar_riesgo(
                    &mut datos,
                    RiesgoLimpieza {
                        clave: clave.to_owned(),
                        argumento: None,
                        motivo: MotivoRiesgoLimpieza::ClaveNoModelada,
                    },
                );
            }
            // Clave desconocida o de otro tipo: tolerada, sin
            // interpretar. La juzgará el generador, no este parser.
            _ => {}
        }
    }

    if !vio_principal {
        errores.push(ErrorParseo::SeccionPrincipalAusente {
            seccion: tipo.seccion(),
        });
    }

    if tipo.es_servicio() {
        if stack_sin_valor {
            errores.push(ErrorParseo::EtiquetaSinValor);
        }

        match valores_stack.as_slice() {
            [] => {}
            [unico] => datos.stack = Some(unico.clone()),
            _ => errores.push(ErrorParseo::EtiquetaRepetida),
        }
    }

    ResultadoParseo { datos, errores }
}

/// Las líneas lógicas del archivo: continuación con `\` fundida.
///
/// Devuelve la línea física donde empieza cada línea lógica, desde 1,
/// para que un error de gramática señale donde el usuario tiene que
/// mirar.
fn lineas_logicas(contenido: &str) -> Vec<(usize, String)> {
    let mut lineas = Vec::new();
    let mut actual: Option<(usize, String)> = None;

    for (indice, fisica) in contenido.lines().enumerate() {
        let numero = indice + 1;
        let (inicio, mut texto) = actual.take().unwrap_or((numero, String::new()));

        match fisica.strip_suffix('\\') {
            Some(sin_barra) => {
                texto.push_str(sin_barra);
                texto.push(' ');
                actual = Some((inicio, texto));
            }
            None => {
                texto.push_str(fisica);
                lineas.push((inicio, texto));
            }
        }
    }

    if let Some(pendiente) = actual {
        lineas.push(pendiente);
    }

    lineas
}

/// Si la línea pretende ser cabecera de sección, su nombre o el error.
///
/// `None` fuera: no empieza por `[` y no es cabecera. `Some(None)`:
/// empieza por `[` pero no encaja —sin cierre, nombre vacío o basura
/// tras el cierre— y es error de gramática, no una clave rara.
fn cabecera_de_seccion(texto: &str) -> Option<Option<&str>> {
    let resto = texto.strip_prefix('[')?;

    let nombre = resto.strip_suffix(']').map(str::trim).filter(|nombre| {
        !nombre.is_empty()
            && nombre
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    });

    Some(nombre)
}

/// Una clave INI admisible: letras, dígitos y poco más, sin espacios.
fn clave_valida(clave: &str) -> bool {
    !clave.is_empty()
        && clave
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// Un valor de clave única: vacío es ausencia, como en systemd, donde
/// asignar vacío reinicia lo acumulado.
fn valor_unico(valor: &str) -> Option<String> {
    if valor.is_empty() {
        None
    } else {
        Some(valor.to_owned())
    }
}

/// Juzga un `PodmanArgs=` de contenedor contra la lista
/// cerrada y acumula riesgos y avisos sin repetirlos. Un
/// valor vacío no llega aquí y no borra lo declarado antes:
/// ante la duda se protege.
fn aplicar_podman_args(datos: &mut DatosParseados, valor: &str) {
    let juicio = juzgar_podman_args(valor);
    for riesgo in juicio.riesgos {
        aplicar_riesgo(datos, riesgo);
    }
    for aviso in juicio.avisos {
        if !datos.avisos_limpieza.contains(&aviso) {
            datos.avisos_limpieza.push(aviso);
        }
    }
}

/// Acumula un riesgo de limpieza sin repetirlo idéntico.
fn aplicar_riesgo(datos: &mut DatosParseados, riesgo: RiesgoLimpieza) {
    if !datos.riesgos_limpieza.contains(&riesgo) {
        datos.riesgos_limpieza.push(riesgo);
    }
}

/// Aplica un `Label=` a las etiquetas y a la de tarjeta.
///
/// Valor vacío reinicia las etiquetas acumuladas, como hace systemd
/// con las listas. La etiqueta de tarjeta solo cuenta en contenedores;
/// en un recurso se captura como etiqueta ordinaria y no agrupa nada,
/// que de eso se encarga quien lee `stack`.
fn aplicar_etiqueta(
    datos: &mut DatosParseados,
    valor: &str,
    valores_stack: &mut Vec<String>,
    stack_sin_valor: &mut bool,
) {
    if valor.is_empty() {
        datos.etiquetas.clear();
        valores_stack.clear();
        *stack_sin_valor = false;
        return;
    }

    let (clave, valor_etiqueta) = match valor.split_once('=') {
        Some((clave, valor)) => (clave.trim(), Some(descomillar(valor.trim()))),
        None => (valor.trim(), None),
    };

    if clave == "podpot.stack" {
        match &valor_etiqueta {
            Some(nombre) if !nombre.is_empty() => {
                if !valores_stack.iter().any(|previo| previo == nombre) {
                    valores_stack.push((*nombre).to_owned());
                }
            }
            _ => *stack_sin_valor = true,
        }
    }

    datos
        .etiquetas
        .push((clave.to_owned(), valor_etiqueta.map(str::to_owned)));
}

/// Quita las comillas que envuelven un valor de etiqueta, si las hay.
///
/// Podman admite `Label=clave="valor con espacios"`; las comillas son
/// envoltura, no parte del valor.
fn descomillar(valor: &str) -> &str {
    valor
        .strip_prefix('"')
        .and_then(|resto| resto.strip_suffix('"'))
        .unwrap_or(valor)
}

/// Aplica una referencia declarada; vacío reinicia las de su clave.
fn aplicar_referencia(datos: &mut DatosParseados, clave: &str, valor: &str) {
    if valor.is_empty() {
        datos
            .referencias
            .retain(|referencia| referencia.clave != clave);
        return;
    }

    datos.referencias.push(ReferenciaDeclarada {
        clave: clave.to_owned(),
        valor: valor.to_owned(),
    });
}

/// Aplica una dependencia de `[Unit]`; vacío reinicia las de su clave.
fn aplicar_dependencia(datos: &mut DatosParseados, clave: &str, valor: &str) {
    if valor.is_empty() {
        datos
            .dependencias
            .retain(|dependencia| dependencia.clave != clave);
        return;
    }

    datos.dependencias.push(DependenciaDeclarada {
        clave: clave.to_owned(),
        valor: valor.to_owned(),
    });
}

#[cfg(test)]
mod tests {
    use super::super::podman_args::MotivoRiesgoLimpieza;
    use super::{ErrorParseo, TipoDescubierto, parsear};

    /// Un contenedor completo: etiqueta, imagen, nombres, referencias,
    /// política y dependencias salen del parseo tal como se declararon.
    #[test]
    fn un_contenedor_completo_se_parsea_entero() {
        let contenido = "\
[Unit]
Description=Web de la casa
After=network-online.target
Requires=datos-volume.service

[Container]
Image=docker.io/library/nginx:latest
ContainerName=web
Label=podpot.stack=atareao
Label=otra=cosa
Network=app.network
Volume=datos.volume:/data:Z
EnvironmentFile=%h/.config/web.env
AutoUpdate=registry
LogDriver=journald

[Install]
WantedBy=default.target
ServiceName=web-publica.service
";

        let resultado = parsear(TipoDescubierto::Container, contenido);

        assert!(resultado.es_valido(), "{:?}", resultado.errores);
        assert_eq!(resultado.datos.stack.as_deref(), Some("atareao"));
        assert_eq!(
            resultado.datos.imagen.as_deref(),
            Some("docker.io/library/nginx:latest")
        );
        assert_eq!(resultado.datos.container_name.as_deref(), Some("web"));
        assert_eq!(
            resultado.datos.service_name.as_deref(),
            Some("web-publica.service")
        );
        assert_eq!(resultado.datos.auto_update.as_deref(), Some("registry"));
        assert_eq!(resultado.datos.log_driver.as_deref(), Some("journald"));
        assert_eq!(
            resultado
                .datos
                .referencias
                .iter()
                .map(|referencia| (referencia.clave.as_str(), referencia.valor.as_str()))
                .collect::<Vec<_>>(),
            [
                ("Network", "app.network"),
                ("Volume", "datos.volume:/data:Z"),
                ("EnvironmentFile", "%h/.config/web.env"),
            ]
        );
        assert_eq!(
            resultado
                .datos
                .dependencias
                .iter()
                .map(|dependencia| dependencia.clave.as_str())
                .collect::<Vec<_>>(),
            ["After", "Requires"]
        );
    }

    /// Los cinco tipos parsean su sección principal y sus nombres.
    #[test]
    fn los_cinco_tipos_parsean_su_seccion() {
        let casos = [
            (
                TipoDescubierto::Volume,
                "[Volume]\nVolumeName=datos\n",
                Some("datos"),
            ),
            (
                TipoDescubierto::Network,
                "[Network]\nNetworkName=app\nSubnet=10.88.0.0/24\n",
                Some("app"),
            ),
            (
                TipoDescubierto::Image,
                "[Image]\nImage=docker.io/library/nginx:latest\n",
                None,
            ),
            (
                TipoDescubierto::Build,
                "[Build]\nFile=Containerfile\nImageTag=localhost/web:latest\n",
                None,
            ),
        ];

        for (tipo, contenido, nombre) in casos {
            let resultado = parsear(tipo, contenido);

            assert!(resultado.es_valido(), "{tipo}: {:?}", resultado.errores);
            assert_eq!(
                resultado
                    .datos
                    .volume_name
                    .as_deref()
                    .or(resultado.datos.network_name.as_deref()),
                nombre,
                "{tipo}"
            );
            assert_eq!(resultado.datos.stack, None, "{tipo} no agrupa");
        }

        let imagen = parsear(
            TipoDescubierto::Image,
            "[Image]\nImage=docker.io/library/nginx:latest\n",
        );
        assert_eq!(
            imagen.datos.imagen.as_deref(),
            Some("docker.io/library/nginx:latest")
        );

        let build = parsear(
            TipoDescubierto::Build,
            "[Build]\nFile=Containerfile\nImageTag=localhost/web:latest\n",
        );
        assert_eq!(build.datos.imagen.as_deref(), Some("localhost/web:latest"));
        assert_eq!(build.datos.referencias.len(), 1);
        assert_eq!(build.datos.referencias[0].clave, "File");
    }

    /// Clave desconocida, sección desconocida y comentarios: tolerados
    /// sin interpretar. El generador juzga, este parser no.
    #[test]
    fn lo_desconocido_se_tolera_sin_interpretar() {
        let contenido = "\
# un comentario
; otro comentario
[Container]
Image=nginx
ClaveDelFuturo=lo-que-sea
User=root

[SeccionInventada]
LoQueSea=1
";

        let resultado = parsear(TipoDescubierto::Container, contenido);

        assert!(resultado.es_valido(), "{:?}", resultado.errores);
        assert_eq!(resultado.datos.imagen.as_deref(), Some("nginx"));
    }

    /// La etiqueta solo agrupa en `[Container]` y con la clave exacta:
    /// en otra sección, con otra clave o en un recurso, no agrupa.
    #[test]
    fn la_etiqueta_solo_cuenta_en_su_sitio() {
        let en_otra_seccion = parsear(
            TipoDescubierto::Container,
            "[Unit]\nLabel=podpot.stack=atareao\n[Container]\nImage=nginx\n",
        );
        assert_eq!(en_otra_seccion.datos.stack, None);

        let otra_clave = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nLabel=podpot.grupo=atareao\n",
        );
        assert_eq!(otra_clave.datos.stack, None);

        let en_recurso = parsear(
            TipoDescubierto::Volume,
            "[Volume]\nLabel=podpot.stack=atareao\n",
        );
        assert_eq!(en_recurso.datos.stack, None);
        assert_eq!(en_recurso.datos.etiquetas.len(), 1);
    }

    /// Repetida con el mismo valor vale; con valores distintos es error
    /// y no se elige tarjeta en silencio. Sin valor, también error.
    #[test]
    fn la_etiqueta_repetida_distinta_es_error() {
        let misma = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nLabel=podpot.stack=atareao\n",
        );
        assert!(misma.es_valido(), "{:?}", misma.errores);
        assert_eq!(misma.datos.stack.as_deref(), Some("atareao"));

        let distinta = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nLabel=podpot.stack=atareao\nLabel=podpot.stack=otra\n",
        );
        assert_eq!(distinta.errores, [ErrorParseo::EtiquetaRepetida]);
        assert_eq!(distinta.datos.stack, None);

        let sin_valor = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nLabel=podpot.stack\n",
        );
        assert_eq!(sin_valor.errores, [ErrorParseo::EtiquetaSinValor]);
        assert_eq!(sin_valor.datos.stack, None);
    }

    /// Gramática rota y sección ausente son errores con línea y motivo,
    /// y el resto se sigue parseando sin inventar lo que falta.
    #[test]
    fn la_gramatica_rota_y_la_seccion_ausente_son_errores() {
        let rota = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nesto no es una clave\n[SeccionSinCerrar\n",
        );
        assert_eq!(
            rota.errores,
            [
                ErrorParseo::Gramatica { linea: 3 },
                ErrorParseo::Gramatica { linea: 4 },
            ]
        );
        assert_eq!(rota.datos.imagen.as_deref(), Some("nginx"));

        let sin_seccion = parsear(TipoDescubierto::Volume, "[Unit]\nDescription=x\n");
        assert_eq!(
            sin_seccion.errores,
            [ErrorParseo::SeccionPrincipalAusente { seccion: "Volume" }]
        );

        let clave_suelta = parsear(TipoDescubierto::Container, "Image=nginx\n");
        assert!(
            clave_suelta
                .errores
                .contains(&ErrorParseo::Gramatica { linea: 1 })
        );
        assert_eq!(clave_suelta.datos.imagen, None);
    }

    /// Claves repetidas: las de lista acumulan, las únicas se quedan con
    /// la última y un valor vacío reinicia, como hace systemd.
    #[test]
    fn las_repetidas_acumulan_y_el_vacio_reinicia() {
        let contenido = "\
[Container]
Image=nginx:1
Image=nginx:2
Network=una.network
Network=otra.network
Volume=datos.volume:/data
Volume=
Label=podpot.stack=atareao
Label=
Label=podpot.stack=sereno
";

        let resultado = parsear(TipoDescubierto::Container, contenido);

        assert!(resultado.es_valido(), "{:?}", resultado.errores);
        assert_eq!(resultado.datos.imagen.as_deref(), Some("nginx:2"));
        assert_eq!(resultado.datos.stack.as_deref(), Some("sereno"));
        assert_eq!(
            resultado
                .datos
                .referencias
                .iter()
                .map(|referencia| referencia.valor.as_str())
                .collect::<Vec<_>>(),
            ["una.network", "otra.network"]
        );
    }

    /// `Pod=` se captura como referencia declarada: no soportada, pero
    /// enseñada, nunca escondida.
    #[test]
    fn la_referencia_a_pod_se_captura() {
        let resultado = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nPod=app.pod\n",
        );

        assert!(resultado.es_valido(), "{:?}", resultado.errores);
        assert_eq!(resultado.datos.referencias.len(), 1);
        assert_eq!(resultado.datos.referencias[0].clave, "Pod");
        assert_eq!(resultado.datos.referencias[0].valor, "app.pod");
    }

    /// `PodmanArgs=` seguro en contenedor no es riesgo;
    /// peligroso sí, sin invalidar el archivo, y fuera de
    /// contenedor la clave entera sigue bloqueando.
    #[test]
    fn podman_args_se_juzga_solo_para_limpieza() {
        let seguro = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nPodmanArgs=--init --cpus=2\n",
        );
        assert!(seguro.es_valido(), "{:?}", seguro.errores);
        assert!(seguro.datos.riesgos_limpieza.is_empty());
        assert!(seguro.datos.avisos_limpieza.is_empty());

        let peligroso = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nPodmanArgs=--volume=datos:/data\nPodmanArgs=\n",
        );
        assert!(peligroso.es_valido(), "{:?}", peligroso.errores);
        assert_eq!(peligroso.datos.riesgos_limpieza.len(), 1);
        assert_eq!(
            peligroso.datos.riesgos_limpieza[0].argumento.as_deref(),
            Some("--volume")
        );
        assert_eq!(
            peligroso.datos.riesgos_limpieza[0].motivo,
            MotivoRiesgoLimpieza::ArgumentoNoPermitido
        );

        let aviso = parsear(
            TipoDescubierto::Container,
            "[Container]\nImage=nginx\nPodmanArgs=--cap-add=SYS_ADMIN\n",
        );
        assert!(aviso.datos.riesgos_limpieza.is_empty());
        assert_eq!(aviso.datos.avisos_limpieza.len(), 1);

        for (tipo, contenido, clave) in [
            (
                TipoDescubierto::Volume,
                "[Volume]\nPodmanArgs=--init\n",
                "PodmanArgs",
            ),
            (
                TipoDescubierto::Container,
                "[Container]\nImage=nginx\nGlobalArgs=--log-level=debug\n",
                "GlobalArgs",
            ),
            (
                TipoDescubierto::Container,
                "[Container]\nImage=nginx\nRootfs=/srv/raiz\n",
                "Rootfs",
            ),
            (
                TipoDescubierto::Container,
                "[Container]\nImage=nginx\nVolumesFrom=otro\n",
                "VolumesFrom",
            ),
        ] {
            let resultado = parsear(tipo, contenido);
            assert_eq!(resultado.datos.riesgos_limpieza.len(), 1, "{contenido}");
            assert_eq!(resultado.datos.riesgos_limpieza[0].clave, clave);
            assert_eq!(
                resultado.datos.riesgos_limpieza[0].motivo,
                MotivoRiesgoLimpieza::ClaveNoModelada
            );
        }
    }

    /// Continuación de línea y secciones repetidas fundidas, como
    /// systemd.
    #[test]
    fn la_continuacion_y_las_secciones_repetidas_se_funden() {
        let contenido = "\
[Container]
Image=docker.io/library/\\
nginx:latest

[Container]
ContainerName=web
";

        let resultado = parsear(TipoDescubierto::Container, contenido);

        assert!(resultado.es_valido(), "{:?}", resultado.errores);
        assert_eq!(
            resultado.datos.imagen.as_deref(),
            Some("docker.io/library/ nginx:latest")
        );
        assert_eq!(resultado.datos.container_name.as_deref(), Some("web"));
    }
}

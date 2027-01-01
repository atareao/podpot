//! El despliegue gobernado: identidad propia resuelta y SELinux.
//!
//! La identidad propia ya no depende solo de declararla: el
//! contenedor propio se reconoce por su identificador cruzado
//! con el inventario de Podman y la etiqueta de unidad, y su
//! Quadlet se resuelve contra los archivos descubiertos. Lo
//! declarado sigue mandando si está; lo automático cubre su
//! ausencia. Si se contradicen o la detección es ambigua se
//! protege la unión de candidatas y el conflicto se enseña:
//! proteger de más un servicio es un inconveniente, proteger
//! de menos la propia es parar el panel desde el panel.

use serde::Serialize;

use crate::config::IdentidadPropia;
use crate::podman::Inventario;

/// Una candidata a unidad propia: unidad y Quadlet si se sabe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CandidataPropia {
    /// Nombre de la unidad (`podpot.service`).
    pub unit: String,
    /// Nombre del archivo Quadlet, si se resolvió.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quadlet: Option<String>,
}

impl CandidataPropia {
    /// Una candidata con unidad y archivo conocidos.
    pub fn new(unit: impl Into<String>, quadlet: impl Into<String>) -> Self {
        Self {
            unit: unit.into(),
            quadlet: Some(quadlet.into()),
        }
    }
}

/// La identidad propia resuelta contra una foto del modelo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IdentidadResuelta {
    /// `declared`, `detected`, `declared_and_detected`,
    /// `conflict`, `ambiguous` o `none`.
    pub status: String,
    /// Quién manda: `declared`, `detected`, `both`,
    /// `conflict` o `none`.
    pub source: String,
    /// La declarada en el despliegue, si está.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared: Option<CandidataPropia>,
    /// Las detectadas por contenedor propio e inventario.
    pub detected: Vec<CandidataPropia>,
    /// La unión protegida de verdad.
    pub protected: Vec<CandidataPropia>,
    /// El desenlace en lenguaje llano.
    pub message: String,
}

impl IdentidadResuelta {
    /// Solo lo declarado, sin foto que contraste: el nacimiento.
    pub fn solo_declarada(declarada: Option<&IdentidadPropia>) -> Self {
        resolver(declarada, Vec::new(), None)
    }

    /// Si esta unidad o este archivo están protegidos.
    pub fn es_protegido(&self, unidad: &str, archivo: &str) -> bool {
        self.protected.iter().any(|candidata| {
            candidata.unit == unidad
                || candidata
                    .quadlet
                    .as_deref()
                    .is_some_and(|quadlet| quadlet == archivo)
        })
    }

    /// Si este archivo es Quadlet propio protegido.
    pub fn es_quadlet_propia(&self, archivo: &str) -> bool {
        self.protected.iter().any(|candidata| {
            candidata
                .quadlet
                .as_deref()
                .is_some_and(|quadlet| quadlet == archivo)
        })
    }

    /// La unidad cuyo journal se lee en últimas acciones: la
    /// declarada si está, si no la detectada inequívoca. En
    /// conflicto sin declarada no se elige en silencio.
    pub fn unidad_para_journal(&self) -> Option<&str> {
        if let Some(declarada) = &self.declared {
            return Some(&declarada.unit);
        }
        match self.detected.as_slice() {
            [unica] => Some(&unica.unit),
            _ => None,
        }
    }
}

/// Resuelve declarada y detectadas fallando hacia proteger.
pub fn resolver(
    declarada: Option<&IdentidadPropia>,
    detectadas: Vec<CandidataPropia>,
    motivo_sin_deteccion: Option<String>,
) -> IdentidadResuelta {
    let declarada = declarada.map(|propia| CandidataPropia::new(&propia.unit, &propia.quadlet));
    let mut detectadas = detectadas;
    detectadas.sort_by(|a, b| (&a.unit, &a.quadlet).cmp(&(&b.unit, &b.quadlet)));
    detectadas.dedup();

    let mut protegidas: Vec<CandidataPropia> = Vec::new();
    if let Some(declarada) = &declarada {
        protegidas.push(declarada.clone());
    }
    for detectada in &detectadas {
        if !protegidas.contains(detectada) {
            protegidas.push(detectada.clone());
        }
    }

    let (status, source, message) = match (&declarada, detectadas.as_slice()) {
        (Some(declarada), [detectada]) if declarada == detectada => (
            "declared_and_detected",
            "both",
            format!(
                "la identidad propia declarada y la detectada coinciden en {} ({}): manda la declarada y la detección la confirma",
                declarada.unit,
                declarada.quadlet.as_deref().unwrap_or_default()
            ),
        ),
        (Some(declarada), []) => (
            "declared",
            "declared",
            match motivo_sin_deteccion {
                Some(motivo) => format!(
                    "manda la identidad propia declarada {} ({}); la detección automática no la confirmó: {motivo}",
                    declarada.unit,
                    declarada.quadlet.as_deref().unwrap_or_default()
                ),
                None => format!(
                    "manda la identidad propia declarada {} ({})",
                    declarada.unit,
                    declarada.quadlet.as_deref().unwrap_or_default()
                ),
            },
        ),
        (Some(declarada), detectadas) => (
            "conflict",
            "conflict",
            format!(
                "conflicto de identidad propia: la declarada es {} y la detección apunta a {}; se protege la unión de candidatas y manda la declarada para el journal hasta resolverlo",
                declarada.unit,
                detectadas
                    .iter()
                    .map(|candidata| candidata.unit.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ),
        (None, [detectada]) => (
            "detected",
            "detected",
            format!(
                "identidad propia detectada por el contenedor propio: {} ({}); no hay declaración y manda la detección",
                detectada.unit,
                detectada.quadlet.as_deref().unwrap_or("sin archivo resuelto")
            ),
        ),
        (None, detectadas @ [_, _, ..]) => (
            "ambiguous",
            "conflict",
            format!(
                "detección de identidad propia ambigua: casa con {}; se protege la unión de candidatas hasta resolverlo declarando PODPOT_SELF_UNIT y PODPOT_SELF_QUADLET",
                detectadas
                    .iter()
                    .map(|candidata| candidata.unit.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ),
        (None, []) => (
            "none",
            "none",
            match motivo_sin_deteccion {
                Some(motivo) => format!(
                    "la unidad propia no está identificada: {motivo}. Declara PODPOT_SELF_UNIT y PODPOT_SELF_QUADLET en el Quadlet de podpot para protegerla sin depender de la detección"
                ),
                None => "la unidad propia no está identificada: declara PODPOT_SELF_UNIT y PODPOT_SELF_QUADLET en el Quadlet de podpot para protegerla".to_owned(),
            },
        ),
    };

    IdentidadResuelta {
        status: status.to_owned(),
        source: source.to_owned(),
        declared: declarada,
        detected: detectadas,
        protected: protegidas,
        message,
    }
}

/// Detecta la propia contra el inventario de una foto.
///
/// `archivos` es la lista descubierta de archivo y unidad
/// esperada. Sin identificador propio, sin inventario, sin
/// contenedor que case o sin etiqueta de unidad no hay
/// detección y el motivo se devuelve para decirlo.
pub fn detectar(
    inventario: Option<&Inventario>,
    contenedor_propio_id: Option<&str>,
    archivos: &[(String, String)],
) -> (Vec<CandidataPropia>, Option<String>) {
    let Some(propio) = contenedor_propio_id.filter(|id| !id.is_empty()) else {
        return (
            Vec::new(),
            Some(
                "no se conoce el identificador del contenedor propio \
                 —ni /run/.containerenv ni el cgroup del proceso lo dan—"
                    .to_owned(),
            ),
        );
    };
    let Some(inventario) = inventario else {
        return (
            Vec::new(),
            Some("Podman no respondió y sin inventario no hay detección".to_owned()),
        );
    };

    let casan: Vec<_> = inventario
        .contenedores
        .iter()
        .filter(|contenedor| ids_casan(propio, &contenedor.id))
        .collect();
    if casan.is_empty() {
        return (
            Vec::new(),
            Some("el inventario de Podman no trae el contenedor propio".to_owned()),
        );
    }

    let mut candidatas: Vec<CandidataPropia> = Vec::new();
    let mut sin_etiqueta = false;
    for contenedor in casan {
        let Some(unidad) = contenedor
            .etiquetas
            .get("PODMAN_SYSTEMD_UNIT")
            .filter(|unidad| !unidad.is_empty())
        else {
            sin_etiqueta = true;
            continue;
        };
        let que_generan: Vec<&str> = archivos
            .iter()
            .filter(|(_, esperada)| esperada == unidad)
            .map(|(archivo, _)| archivo.as_str())
            .collect();
        if que_generan.is_empty() {
            candidatas.push(CandidataPropia {
                unit: unidad.clone(),
                quadlet: None,
            });
        } else {
            for archivo in que_generan {
                candidatas.push(CandidataPropia::new(unidad, archivo));
            }
        }
    }

    if candidatas.is_empty() && sin_etiqueta {
        return (
            Vec::new(),
            Some("el contenedor propio no lleva la etiqueta PODMAN_SYSTEMD_UNIT".to_owned()),
        );
    }
    (candidatas, None)
}

/// Si dos identificadores de contenedor casan: iguales o
/// prefijo inequívoco de al menos doce caracteres.
fn ids_casan(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a == b {
        return true;
    }
    let (corto, largo) = if a.len() < b.len() { (a, b) } else { (b, a) };
    corto.len() >= 12 && largo.starts_with(corto)
}

/// El identificador del contenedor propio, si el despliegue
/// lo deja ver: `/run/.containerenv` de Podman primero y el
/// cgroup del proceso después. Fuera de un contenedor no
/// hay ninguno y se dice con `None`, sin adivinar.
pub fn id_contenedor_propio() -> Option<String> {
    if let Ok(contenido) = std::fs::read_to_string("/run/.containerenv")
        && let Some(id) = id_de_containerenv(&contenido)
    {
        return Some(id);
    }
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    id_de_cgroup(&cgroup)
}

/// El `id=` de un `/run/.containerenv`, con o sin comillas.
fn id_de_containerenv(contenido: &str) -> Option<String> {
    contenido.lines().find_map(|linea| {
        let valor = linea.trim().strip_prefix("id=")?.trim().trim_matches('"');
        es_id_de_contenedor(valor).then(|| valor.to_owned())
    })
}

/// El id de un `libpod-<id>.scope` en el cgroup del proceso.
fn id_de_cgroup(contenido: &str) -> Option<String> {
    contenido.split("libpod-").skip(1).find_map(|resto| {
        let id: String = resto
            .chars()
            .take_while(|caracter| caracter.is_ascii_hexdigit())
            .collect();
        es_id_de_contenedor(&id).then_some(id)
    })
}

/// Un id de contenedor plausible: hexadecimal de 12 a 64.
fn es_id_de_contenedor(valor: &str) -> bool {
    (12..=64).contains(&valor.len()) && valor.chars().all(|caracter| caracter.is_ascii_hexdigit())
}

/// El modo SELinux leído y su diagnóstico en llano.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstadoSelinux {
    /// `enforcing`, `permissive`, `absent` o `unknown`.
    pub status: String,
    /// Qué significa y qué salida hay, sin desactivarlo.
    pub message: String,
}

/// Lee el modo SELinux de `/sys/fs/selinux/enforce`.
pub fn selinux() -> EstadoSelinux {
    selinux_desde(
        std::fs::read_to_string("/sys/fs/selinux/enforce")
            .ok()
            .as_deref(),
    )
}

/// El diagnóstico según el contenido leído, o su ausencia.
fn selinux_desde(contenido: Option<&str>) -> EstadoSelinux {
    match contenido.map(str::trim) {
        Some("1") => EstadoSelinux {
            status: "enforcing".to_owned(),
            message: "SELinux está en enforcing: si algo montado deniega el acceso con las rutas correctas —directorios que no se escriben, logs degradados, un bus que no responde—, mira primero la denegación real en el journal de auditoría de tu distribución; salidas en orden: un booleano de SELinux si existe para el caso, reetiquetar solo el directorio concreto que lo pida aceptando el cambio de contexto, o una política local mínima. Nunca reetiquetar HOME entero ni desactivar SELinux. Que el modo se lea no prueba que no haya denegaciones".to_owned(),
        },
        Some("0") => EstadoSelinux {
            status: "permissive".to_owned(),
            message: "SELinux está en permissive: las denegaciones se registran pero no bloquean. No es un paso de instalación de podpot ni hace falta para desplegarlo; si tu máquina vive así por otra razón, las denegaciones del journal de auditoría dicen qué fallaría en enforcing".to_owned(),
        },
        None => EstadoSelinux {
            status: "absent".to_owned(),
            message: "no se ve /sys/fs/selinux/enforce dentro del contenedor: SELinux no está presente o no se deja leer desde aquí, y no se afirma ninguna de las dos. El ejemplo no reetiqueta nada por defecto; en Fedora y derivados la guía de despliegue dice el síntoma y las salidas sin desactivar SELinux".to_owned(),
        },
        Some(_) => EstadoSelinux {
            status: "unknown".to_owned(),
            message: "el modo SELinux no se pudo leer de forma utilizable: se dice desconocido y no se inventa. El ejemplo no reetiqueta nada por defecto y ninguna salida pasa por desactivar SELinux".to_owned(),
        },
    }
}

/// La primera versión `mayor.menor[.patch]` de un texto.
pub fn version_de_texto(texto: &str) -> Option<String> {
    let bytes = texto.as_bytes();
    let mut inicio = 0;
    while inicio < bytes.len() {
        if bytes[inicio].is_ascii_digit() {
            let mut fin = inicio;
            while fin < bytes.len() && (bytes[fin].is_ascii_digit() || bytes[fin] == b'.') {
                fin += 1;
            }
            let candidato = texto[inicio..fin].trim_end_matches('.');
            if mayor_menor(candidato).is_some() {
                return Some(candidato.to_owned());
            }
            inicio = fin;
        } else {
            inicio += 1;
        }
    }
    None
}

/// Mayor y menor de una versión, si los trae.
fn mayor_menor(version: &str) -> Option<(u64, u64)> {
    let mut partes = version.trim().trim_start_matches('v').split('.');
    let mayor: u64 = partes.next()?.parse().ok()?;
    let menor: u64 = partes.next()?.parse().ok()?;
    Some((mayor, menor))
}

/// El aviso si generador y servidor difieren en mayor o
/// menor; patch distinto no avisa y sin alguna versión no
/// se inventa compatibilidad.
pub fn aviso_diferencia_versiones(generador: Option<&str>, podman: Option<&str>) -> Option<String> {
    let (generador, podman) = (generador?, podman?);
    let (g, p) = (mayor_menor(generador)?, mayor_menor(podman)?);
    if g == p {
        return None;
    }
    Some(format!(
        "el generador que juzga al guardar es {generador} y el Podman del servidor es {podman}: difieren en mayor o menor. Un generador más nuevo puede validar claves que la recarga real salta en silencio y la unidad desaparece; uno más viejo rechaza claves válidas y bloquea guardar. Monta el generador de la misma versión que el servidor"
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::podman::ContenedorReal;

    fn declarada() -> IdentidadPropia {
        IdentidadPropia {
            unit: "podpot.service".to_owned(),
            quadlet: "podpot.container".to_owned(),
        }
    }

    fn inventario_con(contenedores: Vec<ContenedorReal>) -> Inventario {
        Inventario {
            contenedores,
            ..Inventario::default()
        }
    }

    fn contenedor(id: &str, unidad: Option<&str>) -> ContenedorReal {
        ContenedorReal {
            id: id.to_owned(),
            nombre: "podpot".to_owned(),
            estado: "running".to_owned(),
            etiquetas: unidad
                .map(|unidad| {
                    BTreeMap::from([("PODMAN_SYSTEMD_UNIT".to_owned(), unidad.to_owned())])
                })
                .unwrap_or_default(),
            ..ContenedorReal::default()
        }
    }

    /// Solo detectada: protege y se dice detectada.
    #[test]
    fn solo_detectada_protege() {
        let inventario = inventario_con(vec![contenedor("abc123abc123", Some("podpot.service"))]);
        let archivos = vec![("podpot.container".to_owned(), "podpot.service".to_owned())];
        let (detectadas, motivo) = detectar(Some(&inventario), Some("abc123abc123"), &archivos);
        assert_eq!(motivo, None);
        let resuelta = resolver(None, detectadas, motivo);
        assert_eq!(resuelta.status, "detected");
        assert!(resuelta.es_protegido("podpot.service", "podpot.container"));
        assert!(!resuelta.es_protegido("web.service", "web.container"));
        assert_eq!(resuelta.unidad_para_journal(), Some("podpot.service"));
    }

    /// Coinciden: manda la declarada y la detección confirma.
    #[test]
    fn coincidente_manda_la_declarada() {
        let resuelta = resolver(
            Some(&declarada()),
            vec![CandidataPropia::new("podpot.service", "podpot.container")],
            None,
        );
        assert_eq!(resuelta.status, "declared_and_detected");
        assert_eq!(resuelta.protected.len(), 1);
    }

    /// Contradicción: unión protegida y conflicto enseñado.
    #[test]
    fn contradiccion_protege_la_union() {
        let resuelta = resolver(
            Some(&declarada()),
            vec![CandidataPropia::new("otro.service", "otro.container")],
            None,
        );
        assert_eq!(resuelta.status, "conflict");
        assert!(resuelta.es_protegido("podpot.service", "podpot.container"));
        assert!(resuelta.es_protegido("otro.service", "otro.container"));
        assert!(!resuelta.es_protegido("web.service", "web.container"));
        assert!(
            resuelta.message.contains("conflicto"),
            "{}",
            resuelta.message
        );
        assert_eq!(resuelta.unidad_para_journal(), Some("podpot.service"));
    }

    /// Ambigua sin declarada: unión y sin journal elegido.
    #[test]
    fn ambigua_protege_la_union_sin_elegir_journal() {
        let inventario = inventario_con(vec![contenedor("abc123abc123", Some("podpot.service"))]);
        let archivos = vec![
            ("podpot.container".to_owned(), "podpot.service".to_owned()),
            ("copia.container".to_owned(), "podpot.service".to_owned()),
        ];
        let (detectadas, motivo) = detectar(Some(&inventario), Some("abc123abc123"), &archivos);
        let resuelta = resolver(None, detectadas, motivo);
        assert_eq!(resuelta.status, "ambiguous");
        assert!(resuelta.es_quadlet_propia("podpot.container"));
        assert!(resuelta.es_quadlet_propia("copia.container"));
        assert_eq!(resuelta.unidad_para_journal(), None);
    }

    /// Sin señal no se adivina por nombre: ni el contenedor
    /// llamado podpot sin id propio protege nada.
    #[test]
    fn sin_senal_no_se_adivina() {
        let inventario = inventario_con(vec![contenedor("abc123abc123", Some("podpot.service"))]);
        let archivos = vec![("podpot.container".to_owned(), "podpot.service".to_owned())];
        let (detectadas, motivo) = detectar(Some(&inventario), None, &archivos);
        let resuelta = resolver(None, detectadas, motivo);
        assert_eq!(resuelta.status, "none");
        assert!(resuelta.protected.is_empty());
        assert!(
            resuelta.message.contains("PODPOT_SELF_UNIT"),
            "{}",
            resuelta.message
        );
    }

    /// Sin etiqueta o sin inventario: motivo dicho.
    #[test]
    fn sin_etiqueta_o_sin_inventario_se_dice() {
        let archivos = vec![("podpot.container".to_owned(), "podpot.service".to_owned())];
        let inventario = inventario_con(vec![contenedor("abc123abc123", None)]);
        let (detectadas, motivo) = detectar(Some(&inventario), Some("abc123abc123"), &archivos);
        assert!(detectadas.is_empty());
        assert!(motivo.unwrap().contains("PODMAN_SYSTEMD_UNIT"));

        let (detectadas, motivo) = detectar(None, Some("abc123abc123"), &archivos);
        assert!(detectadas.is_empty());
        assert!(motivo.unwrap().contains("Podman no respondió"));
    }

    /// El id sale de containerenv y del cgroup, y un prefijo
    /// corto no casa a ciegas.
    #[test]
    fn id_propio_de_containerenv_y_cgroup() {
        assert_eq!(
            id_de_containerenv("engine=podman\nid=\"abc123abc123def\"\n").as_deref(),
            Some("abc123abc123def")
        );
        assert_eq!(
            id_de_cgroup("0::/user.slice/libpod-abc123abc123def.scope\n").as_deref(),
            Some("abc123abc123def")
        );
        assert!(ids_casan("abc123abc123", "abc123abc123def456"));
        assert!(!ids_casan("abc123", "abc123def456"));
        assert!(!ids_casan("abc123abc123", "fff123abc123def456"));
    }

    /// SELinux: cada modo con su diagnóstico y sin
    /// recomendar desactivarlo.
    #[test]
    fn selinux_por_modo() {
        assert_eq!(selinux_desde(Some("1\n")).status, "enforcing");
        assert_eq!(selinux_desde(Some("0")).status, "permissive");
        assert_eq!(selinux_desde(None).status, "absent");
        assert_eq!(selinux_desde(Some("quiza")).status, "unknown");
        for contenido in [Some("1"), Some("0"), None] {
            let estado = selinux_desde(contenido);
            assert!(
                !estado.message.contains("desactiva SELinux y"),
                "{}",
                estado.message
            );
        }
    }

    /// Versiones: mayor o menor distinto avisa, patch no.
    #[test]
    fn diferencia_de_versiones() {
        assert_eq!(
            version_de_texto("podman version 5.4.2\n").as_deref(),
            Some("5.4.2")
        );
        assert_eq!(version_de_texto("sin version").as_deref(), None);
        assert!(aviso_diferencia_versiones(Some("5.5.0"), Some("5.4.2")).is_some());
        assert!(aviso_diferencia_versiones(Some("6.0.0"), Some("5.4.2")).is_some());
        assert_eq!(
            aviso_diferencia_versiones(Some("5.4.9"), Some("5.4.2")),
            None
        );
        assert_eq!(aviso_diferencia_versiones(None, Some("5.4.2")), None);
        assert_eq!(aviso_diferencia_versiones(Some("5.4.2"), None), None);
    }
}

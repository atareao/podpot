//! La hora propia del temporizador nativo, con drop-in.
//!
//! Cambiar la hora escribe `50-podpot.conf` en el
//! directorio de drop-ins del temporizador, con
//! `OnCalendar=` vacío primero —el reset que borra el
//! calendario de paquete— y el nuevo valor diario
//! después. La verdad del horario es systemd: aquí solo
//! se escribe el archivo y se lee lo que hay; la
//! verificación contra el calendario declarado la hace
//! la API tras recargar.
//!
//! Drop-ins ajenos o el propio tocado a mano bloquean:
//! podpot solo toca el archivo que escribió él, con el
//! formato exacto que escribe él. Sin directorio
//! alcanzable la hora es solo lectura con el montaje
//! exacto, sin fabricar una casa efímera.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::ajustes::escribir_atomico;
use crate::editor::Huella;

/// El nombre del drop-in propio.
pub const NOMBRE_DROP_IN: &str = "50-podpot.conf";

/// La marca de cabecera del drop-in propio.
const MARCA: &str = "# Escrito por podpot: hora del temporizador de autoactualización.";

/// El montaje exacto que falta sin directorio de drop-ins.
pub const MONTAJE_DROP_INS: &str = "Volume=%h/.config/systemd/user/podman-auto-update.timer.d:%h/.config/systemd/user/podman-auto-update.timer.d";

/// Un bloqueo de la hora propia, dicho en llano.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BloqueoHorario {
    /// Código estable del bloqueo.
    pub code: String,
    /// Qué bloquea, en llano.
    pub message: String,
    /// La salida manual.
    pub remedy: String,
}

/// El horario propio tal y como está en disco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HorarioPropio {
    /// Hora propia `HH:MM` si el drop-in es el de podpot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own_time: Option<String>,
    /// Huella del drop-in propio, para guardar sobre ella.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<Huella>,
    /// Drop-ins presentes en el directorio propio.
    pub drop_ins: Vec<String>,
    /// Drop-ins que no son el propio y bloquean.
    pub foreign_drop_ins: Vec<String>,
    /// Si la hora no se puede escribir desde el panel.
    pub read_only: bool,
    /// El montaje exacto que falta, si falta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_mount: Option<String>,
    /// Bloqueos que impiden cambiar o quitar la hora.
    pub blockers: Vec<BloqueoHorario>,
}

/// El contenido exacto del drop-in para una hora diaria.
pub fn contenido_drop_in(hora: &str) -> String {
    format!("{MARCA}\n[Timer]\nOnCalendar=\nOnCalendar=*-*-* {hora}:00\n")
}

/// La hora de un drop-in si casa exactamente con el
/// formato que podpot escribe; tocado a mano no casa.
pub fn hora_del_drop_in(contenido: &str) -> Option<String> {
    let mut lineas = contenido.lines();
    if lineas.next()? != MARCA {
        return None;
    }
    if lineas.next()? != "[Timer]" {
        return None;
    }
    if lineas.next()? != "OnCalendar=" {
        return None;
    }
    let ultima = lineas.next()?;
    if lineas.next().is_some() {
        return None;
    }
    let hora = ultima
        .strip_prefix("OnCalendar=*-*-* ")?
        .strip_suffix(":00")?;
    hora_valida(hora).then(|| hora.to_owned())
}

/// Si una hora `HH:MM` es una hora diaria válida.
pub fn hora_valida(hora: &str) -> bool {
    let Some((hh, mm)) = hora.split_once(':') else {
        return false;
    };
    if hh.len() != 2 || mm.len() != 2 {
        return false;
    }
    let Ok(hh) = hh.parse::<u32>() else {
        return false;
    };
    let Ok(mm) = mm.parse::<u32>() else {
        return false;
    };
    hh < 24 && mm < 60
}

/// Lee el horario propio del directorio, cruzándolo con
/// los drop-ins que systemd declara: un ajeno fuera del
/// directorio propio también bloquea, porque cambiar la
/// hora pisaría su calendario sin decirlo.
pub fn leer_horario(directorio: Option<&Path>, declarados: &[String]) -> HorarioPropio {
    let Some(directorio) = directorio else {
        return HorarioPropio {
            own_time: None,
            fingerprint: None,
            drop_ins: Vec::new(),
            foreign_drop_ins: Vec::new(),
            read_only: true,
            missing_mount: Some(MONTAJE_DROP_INS.to_owned()),
            blockers: vec![bloqueo_sin_montaje()],
        };
    };
    let mut drop_ins = Vec::new();
    let mut foreign = Vec::new();
    let mut own_time = None;
    let mut fingerprint = None;
    let mut blockers = Vec::new();
    if let Ok(entradas) = fs::read_dir(directorio) {
        for entrada in entradas.flatten() {
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            if !nombre.ends_with(".conf") {
                continue;
            }
            drop_ins.push(nombre.clone());
            if nombre != NOMBRE_DROP_IN {
                foreign.push(nombre);
            }
        }
    }
    // Ajenos declarados por systemd fuera del directorio
    // propio: otra ruta de usuario o de paquete con
    // drop-in. El propio declarado no es ajeno.
    let propio = directorio.join(NOMBRE_DROP_IN);
    for declarado in declarados {
        let ruta = PathBuf::from(declarado);
        if ruta != propio && !foreign.iter().any(|nombre| declarado.ends_with(nombre)) {
            foreign.push(declarado.clone());
        }
    }
    drop_ins.sort();
    foreign.sort();
    foreign.dedup();
    if propio.exists() {
        match fs::read(&propio) {
            Ok(bytes) => {
                fingerprint = Some(Huella::de_bytes(
                    &bytes,
                    fs::metadata(&propio).and_then(|m| m.modified()).ok(),
                ));
                own_time = std::str::from_utf8(&bytes).ok().and_then(hora_del_drop_in);
                if own_time.is_none() {
                    blockers.push(BloqueoHorario {
                        code: "own_drop_in_touched".to_owned(),
                        message: format!(
                            "el drop-in propio {NOMBRE_DROP_IN} no casa con lo que \
                             podpot escribe: se tocó a mano y podpot no lo pisa"
                        ),
                        remedy: "edítalo a mano o retíralo y vuelve a esta página".to_owned(),
                    });
                }
            }
            Err(_) => {
                blockers.push(BloqueoHorario {
                    code: "own_drop_in_unreadable".to_owned(),
                    message: format!("no se puede leer el drop-in propio {NOMBRE_DROP_IN}"),
                    remedy: "míralo a mano en el directorio de drop-ins del temporizador"
                        .to_owned(),
                });
            }
        }
    }
    if !foreign.is_empty() {
        blockers.push(BloqueoHorario {
            code: "foreign_drop_ins".to_owned(),
            message: format!(
                "hay drop-ins ajenos del temporizador ({}): cambiar la hora \
                 desde el panel pisaría su calendario sin decirlo",
                foreign.join(", ")
            ),
            remedy: "edita la hora a mano en esos drop-ins o retira el ajeno \
                     y vuelve a esta página"
                .to_owned(),
        });
    }
    let escribible = directorio_escribible(directorio);
    if !escribible {
        blockers.push(bloqueo_sin_montaje());
    }
    HorarioPropio {
        own_time,
        fingerprint,
        drop_ins,
        foreign_drop_ins: foreign,
        read_only: !escribible,
        missing_mount: (!escribible).then(|| MONTAJE_DROP_INS.to_owned()),
        blockers,
    }
}

fn bloqueo_sin_montaje() -> BloqueoHorario {
    BloqueoHorario {
        code: "timer_drop_in_read_only".to_owned(),
        message: "el directorio de drop-ins del temporizador no es escribible \
                  desde podpot: la hora se enseña en solo lectura"
            .to_owned(),
        remedy: format!(
            "añade el montaje {MONTAJE_DROP_INS} al Quadlet de podpot, crea el \
             directorio en el anfitrión si no existe y reinicia podpot"
        ),
    }
}

/// Si el directorio se puede escribir sin fabricar casa:
/// existe y es escribible, o su padre existe y se puede
/// crear dentro —el mismo criterio que Ajustes—.
fn directorio_escribible(directorio: &Path) -> bool {
    if directorio.is_dir() {
        return escribible(directorio);
    }
    match directorio.parent() {
        Some(padre) => padre.is_dir() && escribible(padre),
        None => false,
    }
}

fn escribible(ruta: &Path) -> bool {
    let Ok(metadatos) = fs::metadata(ruta) else {
        return false;
    };
    if metadatos.permissions().readonly() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadatos.permissions().mode() & 0o222 != 0
    }
    #[cfg(not(unix))]
    true
}

/// Escribe la hora propia con copia previa y huella:
/// si el archivo cambió desde la vista, conflicto sin
/// escribir. Devuelve la huella nueva.
pub fn escribir_hora(
    directorio: &Path,
    hora: &str,
    esperada: Option<&Huella>,
) -> Result<Huella, String> {
    let propio = directorio.join(NOMBRE_DROP_IN);
    comprobar_huella(&propio, esperada)?;
    if propio.exists() {
        copiar_previo(&propio)?;
    }
    let contenido = contenido_drop_in(hora);
    escribir_atomico(&propio, contenido.as_bytes()).map_err(|error| error.to_string())?;
    Ok(Huella::de_bytes(
        contenido.as_bytes(),
        fs::metadata(&propio).and_then(|m| m.modified()).ok(),
    ))
}

/// Quita la hora propia: copia previa y borra solo ese
/// drop-in, con la huella confirmada.
pub fn quitar_hora(directorio: &Path, esperada: Option<&Huella>) -> Result<(), String> {
    let propio = directorio.join(NOMBRE_DROP_IN);
    if !propio.exists() {
        return Err("no hay hora propia que quitar".to_owned());
    }
    comprobar_huella(&propio, esperada)?;
    copiar_previo(&propio)?;
    fs::remove_file(&propio).map_err(|_| "no se pudo borrar el drop-in propio".to_owned())?;
    if let Ok(dir) = fs::File::open(directorio) {
        let _ = dir.sync_all();
    }
    Ok(())
}

fn comprobar_huella(propio: &Path, esperada: Option<&Huella>) -> Result<(), String> {
    match (propio.exists(), esperada) {
        (true, Some(esperada)) => {
            let bytes =
                fs::read(propio).map_err(|_| "no se pudo leer el drop-in propio".to_owned())?;
            let actual = Huella::de_bytes(&bytes, None);
            if actual.coincide_con(esperada) {
                Ok(())
            } else {
                Err("el drop-in propio cambió desde que se enseñó: recarga la \
                     página y confirma sobre lo que hay"
                    .to_owned())
            }
        }
        (true, None) => Err(
            "ya hay un drop-in propio y no se confirmó sobre su huella: \
             recarga la página"
                .to_owned(),
        ),
        (false, Some(_)) => Err(
            "el drop-in propio ya no está: recarga la página y confirma \
             sobre lo que hay"
                .to_owned(),
        ),
        (false, None) => Ok(()),
    }
}

/// Copia previa junto al drop-in, sin terminar en `.conf`
/// para que systemd no la lea como drop-in.
fn copiar_previo(propio: &Path) -> Result<(), String> {
    let marca = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_nanos())
        .unwrap_or(0);
    let copia = propio.with_extension(format!("conf.copia-{marca}"));
    let bytes = fs::read(propio).map_err(|_| "no se pudo copiar el drop-in previo".to_owned())?;
    escribir_atomico(&copia, &bytes).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_drop_in_lleva_reset_y_hora_diaria() {
        let contenido = contenido_drop_in("04:30");
        assert!(contenido.contains("[Timer]\nOnCalendar=\nOnCalendar=*-*-* 04:30:00\n"));
        assert_eq!(hora_del_drop_in(&contenido).as_deref(), Some("04:30"));
    }

    #[test]
    fn el_drop_in_tocado_a_mano_no_casa() {
        let tocado = contenido_drop_in("04:30").replace("04:30", "05:00") + "Persistent=true\n";
        assert_eq!(hora_del_drop_in(&tocado), None);
        assert_eq!(hora_del_drop_in("[Timer]\nOnCalendar=daily\n"), None);
    }

    #[test]
    fn las_horas_invalidas_no_valen() {
        for hora in ["24:00", "4:30", "04:60", "04:30:00", "mañana", ""] {
            assert!(!hora_valida(hora), "{hora}");
        }
        assert!(hora_valida("00:00"));
        assert!(hora_valida("23:59"));
    }

    #[test]
    fn escribir_y_quitar_con_copia_y_huella() {
        let casa = std::env::temp_dir().join(format!(
            "podpot-drop-in-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let directorio = casa.join("podman-auto-update.timer.d");
        fs::create_dir_all(&directorio).expect("directorio de prueba");
        let huella = escribir_hora(&directorio, "04:30", None).expect("escribe");
        let leido = leer_horario(Some(&directorio), &[]);
        assert_eq!(leido.own_time.as_deref(), Some("04:30"));
        assert!(leido.blockers.is_empty());
        // Huella vieja: conflicto sin escribir.
        let otra = escribir_hora(&directorio, "05:00", Some(&huella)).expect("reescribe");
        assert!(escribir_hora(&directorio, "06:00", Some(&huella)).is_err());
        quitar_hora(&directorio, Some(&otra)).expect("quita");
        assert!(!directorio.join(NOMBRE_DROP_IN).exists());
        // Quedan copias previas, ninguna legible como drop-in.
        let copias: Vec<_> = fs::read_dir(&directorio)
            .expect("lee")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("copia"))
            .collect();
        assert_eq!(copias.len(), 2);
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn los_ajenos_y_el_propio_tocado_bloquean_dicho() {
        let casa = std::env::temp_dir().join(format!(
            "podpot-drop-in-ajeno-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let directorio = casa.join("podman-auto-update.timer.d");
        fs::create_dir_all(&directorio).expect("directorio de prueba");
        fs::write(directorio.join("10-mio.conf"), "[Timer]\n").expect("ajeno");
        fs::write(
            directorio.join(NOMBRE_DROP_IN),
            "[Timer]\nOnCalendar=daily\n",
        )
        .expect("tocado");
        let leido = leer_horario(Some(&directorio), &[]);
        assert_eq!(leido.foreign_drop_ins, vec!["10-mio.conf".to_owned()]);
        let codigos: Vec<_> = leido.blockers.iter().map(|b| b.code.as_str()).collect();
        assert!(codigos.contains(&"foreign_drop_ins"));
        assert!(codigos.contains(&"own_drop_in_touched"));
        let _ = fs::remove_dir_all(&casa);
    }

    #[test]
    fn sin_directorio_la_hora_es_solo_lectura_con_montaje() {
        let leido = leer_horario(None, &[]);
        assert!(leido.read_only);
        assert_eq!(leido.missing_mount.as_deref(), Some(MONTAJE_DROP_INS));
    }
}

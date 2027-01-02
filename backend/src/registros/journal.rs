//! El lector real de journald: `journalctl` por CLI canónica.
//!
//! Argumentos separados y sin shell, como el generador de la fase 2:
//! `--output=json --follow`, cola inicial, un `--user-unit=` por
//! servicio —casa con `_SYSTEMD_USER_UNIT` y con `USER_UNIT`, así
//! entran la salida del contenedor y el ciclo de vida del gestor de
//! usuario—, `--directory=` por directorio configurado que exista y
//! `--after-cursor=` al reanudar. No se pasa `--user`: con
//! `--directory` mandan los directorios montados.
//!
//! Sin binario, sin directorio existente o con el lector saliendo
//! con error, el desenlace es degradado y dicho con el montaje
//! exacto que falta, sin vuelta a otra fuente y sin relanzar en
//! bucle. La salida de error del proceso se acota y no se publica
//! tal cual al cliente. Al soltarse el receptor, el proceso hijo
//! muere.

use std::path::PathBuf;
use std::process::Stdio;

use async_trait::async_trait;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use super::{
    EstadoDeJournal, EventoDeLector, FuenteJournal, LineaCruda, UnidadDeTarjeta, recortar,
};

/// El mayor JSON de una entrada que se lee entero. Una entrada mayor
/// se descarta hasta el salto y se enseña como línea recortada: el
/// búfer no crece sin freno por una línea desmesurada.
const TOPE_DE_ENTRADA: usize = 256 * 1024;

/// Lo que se guarda de la salida de error del lector, para el
/// registro del servidor. Nunca viaja al cliente tal cual.
const TOPE_DE_ERROR: usize = 8 * 1024;

/// Lo que se lee de la cola de una unidad: escaneo acotado en
/// bytes además de en líneas, porque una entrada puede ser
/// desmesurada aunque el número de líneas no lo sea.
const TOPE_DE_COLA: usize = 16 * 1024 * 1024;

/// El plazo de leer una cola: es una lectura puntual para el
/// panel, no un lector en vivo; si el journal no contesta en
/// esto, se dice degradado y se enseña la ventana en memoria.
const PLAZO_DE_COLA: std::time::Duration = std::time::Duration::from_secs(10);

/// Los únicos campos que el análisis de una entrada lee. Pedir
/// el JSON completo de journald infla la cola con decenas de
/// campos por entrada que nadie mira.
const CAMPOS_DE_COLA: &str = "--output-fields=MESSAGE,__REALTIME_TIMESTAMP,__CURSOR,PRIORITY,_SYSTEMD_USER_UNIT,USER_UNIT,_SYSTEMD_UNIT,UNIT";

/// La fuente real: binario y directorios de la configuración.
#[derive(Debug, Clone)]
pub struct Journalctl {
    binario: PathBuf,
    directorios: Vec<PathBuf>,
}

impl Journalctl {
    /// Una fuente con el binario y los directorios configurados.
    pub fn new(binario: PathBuf, directorios: Vec<PathBuf>) -> Self {
        Self {
            binario,
            directorios,
        }
    }

    /// Los directorios configurados que existen en disco.
    fn existentes(&self) -> Vec<PathBuf> {
        self.directorios
            .iter()
            .filter(|dir| dir.is_dir())
            .cloned()
            .collect()
    }

    /// El montaje exacto que falta, en líneas `Volume=` listas para
    /// el Quadlet.
    fn montaje_que_falta(&self) -> String {
        self.directorios
            .iter()
            .map(|dir| {
                let ruta = dir.display();
                format!("Volume={ruta}:{ruta}:ro")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[async_trait]
impl FuenteJournal for Journalctl {
    async fn seguir(
        &self,
        unidades: &[UnidadDeTarjeta],
        cola: usize,
        cursor: Option<&str>,
    ) -> mpsc::Receiver<EventoDeLector> {
        let (emisor, receptor) = mpsc::channel(512);
        let existentes = self.existentes();
        if existentes.is_empty() {
            let _ = emisor.try_send(EventoDeLector::Degradado {
                reason: "no se encontró ningún directorio de journal: el journal del \
                         anfitrión no está montado en el contenedor"
                    .to_owned(),
                missing_mount: Some(self.montaje_que_falta()),
            });
            return receptor;
        }

        let mut comando = Command::new(&self.binario);
        comando
            .arg("--output=json")
            .arg("--follow")
            .arg(format!("--lines={cola}"))
            .arg("--no-pager");
        for unidad in unidades {
            comando.arg(format!("--user-unit={}", unidad.unit));
        }
        for dir in &existentes {
            comando.arg(format!("--directory={}", dir.display()));
        }
        if let Some(cursor) = cursor {
            comando.arg(format!("--after-cursor={cursor}"));
        }
        comando
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut hijo = match comando.spawn() {
            Ok(hijo) => hijo,
            Err(error) => {
                tracing::warn!(error = %error, "no se pudo lanzar el lector de journal");
                let _ = emisor.try_send(EventoDeLector::Degradado {
                    reason: "no se pudo lanzar journalctl: falta la herramienta de \
                             journal en la imagen o la ruta configurada no existe"
                        .to_owned(),
                    missing_mount: None,
                });
                return receptor;
            }
        };

        let salida = hijo.stdout.take().expect("stdout entubado");
        let errores = hijo.stderr.take().expect("stderr entubado");
        let montaje = self.montaje_que_falta();
        tokio::spawn(async move {
            leer(hijo, salida, errores, emisor, montaje).await;
        });
        receptor
    }

    async fn cola_de_unidad(
        &self,
        unidad: &str,
        lineas: usize,
    ) -> Result<Vec<LineaCruda>, EstadoDeJournal> {
        let existentes = self.existentes();
        if existentes.is_empty() {
            return Err(EstadoDeJournal::degradado(
                "no se encontró ningún directorio de journal: el journal del \
                 anfitrión no está montado en el contenedor",
                Some(self.montaje_que_falta()),
            ));
        }

        let mut comando = Command::new(&self.binario);
        comando
            .arg("--output=json")
            .arg(CAMPOS_DE_COLA)
            .arg(format!("--lines={lineas}"))
            .arg("--no-pager")
            .arg(format!("--user-unit={unidad}"));
        for dir in &existentes {
            comando.arg(format!("--directory={}", dir.display()));
        }
        comando
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut hijo = match comando.spawn() {
            Ok(hijo) => hijo,
            Err(error) => {
                tracing::warn!(error = %error, "no se pudo lanzar la lectura del journal propio");
                return Err(EstadoDeJournal::degradado(
                    "no se pudo lanzar journalctl: falta la herramienta de \
                     journal en la imagen o la ruta configurada no existe",
                    None,
                ));
            }
        };

        let salida = hijo.stdout.take().expect("stdout entubado");
        let errores = hijo.stderr.take().expect("stderr entubado");
        // La salida de error se drena acotada como en el lector
        // en vivo: va al registro, nunca al cliente tal cual.
        let drenaje = tokio::spawn(async move { drenar_error(errores).await });

        // Drenaje completo conservando solo hasta el tope:
        // dejar de leer al llegar a él bloquearía a journalctl
        // en el tubo mientras se espera su salida, y el plazo
        // vencería aunque el journal respondiera.
        let lectura = async {
            let mut lector = BufReader::new(salida);
            let mut crudo = Vec::new();
            let mut trozo = [0_u8; 8192];
            loop {
                let leidos = lector.read(&mut trozo).await?;
                if leidos == 0 {
                    break;
                }
                if crudo.len() < TOPE_DE_COLA {
                    let cabe = (TOPE_DE_COLA - crudo.len()).min(leidos);
                    crudo.extend_from_slice(&trozo[..cabe]);
                }
            }
            let estado = hijo.wait().await?;
            Ok::<_, std::io::Error>((crudo, estado))
        };
        let (crudo, estado) = match tokio::time::timeout(PLAZO_DE_COLA, lectura).await {
            Ok(Ok(par)) => par,
            Ok(Err(error)) => {
                tracing::warn!(error = %error, "falló la lectura del journal propio");
                return Err(EstadoDeJournal::degradado(
                    "journalctl no pudo leer el journal montado: puede faltar el \
                     montaje o el permiso de lectura sobre él",
                    Some(self.montaje_que_falta()),
                ));
            }
            Err(_) => {
                tracing::warn!("la lectura del journal propio venció su plazo");
                return Err(EstadoDeJournal::degradado(
                    "journalctl no contestó a tiempo leyendo el journal montado",
                    Some(self.montaje_que_falta()),
                ));
            }
        };
        let error_texto = drenaje.await.unwrap_or_default();
        if !error_texto.trim().is_empty() {
            tracing::warn!(salida = %error_texto.trim(), "journalctl escribió en su salida de error");
        }
        if !estado.success() {
            return Err(EstadoDeJournal::degradado(
                "journalctl no pudo leer el journal montado: puede faltar el \
                 montaje o el permiso de lectura sobre él",
                Some(self.montaje_que_falta()),
            ));
        }

        Ok(String::from_utf8_lossy(&crudo)
            .lines()
            .filter(|linea| linea.len() <= TOPE_DE_ENTRADA)
            .filter_map(|linea| analizar(linea.trim()))
            .collect())
    }
}

/// Drena la salida de error entera conservando solo el
/// principio acotado para el registro: dejar de leer
/// bloquearía al proceso en el tubo.
async fn drenar_error(errores: tokio::process::ChildStderr) -> String {
    let mut lector = BufReader::new(errores);
    let mut guardado = Vec::new();
    let mut trozo = [0_u8; 4096];
    loop {
        match lector.read(&mut trozo).await {
            Ok(0) | Err(_) => break,
            Ok(leidos) => {
                if guardado.len() < TOPE_DE_ERROR {
                    let cabe = (TOPE_DE_ERROR - guardado.len()).min(leidos);
                    guardado.extend_from_slice(&trozo[..cabe]);
                }
            }
        }
    }
    String::from_utf8_lossy(&guardado).into_owned()
}

/// Lee el proceso hasta que muere o el receptor se suelta.
async fn leer(
    mut hijo: tokio::process::Child,
    salida: tokio::process::ChildStdout,
    errores: tokio::process::ChildStderr,
    emisor: mpsc::Sender<EventoDeLector>,
    montaje: String,
) {
    // La salida de error se drena acotada para que el proceso no se
    // bloquee escribiendo en un tubo lleno; va al registro, no al
    // cliente.
    let drenaje = tokio::spawn(async move { drenar_error(errores).await });

    let mut lector = BufReader::new(salida);
    let mut crudo: Vec<u8> = Vec::new();
    loop {
        crudo.clear();
        let leidos = tokio::select! {
            resultado = lector.read_until(b'\n', &mut crudo) => resultado,
            () = emisor.closed() => {
                // Nadie mira: el lector muere con su proceso.
                let _ = hijo.kill().await;
                return;
            }
        };
        match leidos {
            Ok(0) => break,
            Ok(_) => {
                if crudo.len() > TOPE_DE_ENTRADA {
                    let evento = EventoDeLector::Linea(LineaCruda {
                        cursor: None,
                        timestamp_ms: None,
                        unit: None,
                        priority: None,
                        line: "línea del journal demasiado larga, descartada".to_owned(),
                        truncated: true,
                    });
                    if emisor.send(evento).await.is_err() {
                        let _ = hijo.kill().await;
                        return;
                    }
                    continue;
                }
                let texto = String::from_utf8_lossy(&crudo);
                let texto = texto.trim();
                if texto.is_empty() {
                    continue;
                }
                if let Some(linea) = analizar(texto)
                    && emisor.send(EventoDeLector::Linea(linea)).await.is_err()
                {
                    let _ = hijo.kill().await;
                    return;
                }
            }
            Err(error) => {
                tracing::warn!(error = %error, "falló la lectura del journal");
                break;
            }
        }
    }

    let estado = hijo.wait().await;
    let error_texto = drenaje.await.unwrap_or_default();
    if !error_texto.trim().is_empty() {
        tracing::warn!(salida = %error_texto.trim(), "journalctl escribió en su salida de error");
    }
    let degradado = match estado {
        Ok(estado) if estado.success() => EventoDeLector::Fin,
        _ => EventoDeLector::Degradado {
            reason: "journalctl no pudo leer el journal montado: puede faltar el \
                     montaje o el permiso de lectura sobre él"
                .to_owned(),
            missing_mount: Some(montaje),
        },
    };
    let _ = emisor.send(degradado).await;
}

/// Analiza una entrada JSON de journald. Sin `MESSAGE` legible no
/// hay línea que enseñar y se devuelve `None`.
pub fn analizar(texto: &str) -> Option<LineaCruda> {
    let valor: serde_json::Value = serde_json::from_str(texto).ok()?;
    let mensaje = match valor.get("MESSAGE")? {
        serde_json::Value::String(texto) => texto.clone(),
        // journald entrega los mensajes no UTF-8 como array de bytes.
        serde_json::Value::Array(bytes) => {
            let bytes: Vec<u8> = bytes
                .iter()
                .filter_map(|byte| byte.as_u64().and_then(|n| u8::try_from(n).ok()))
                .collect();
            String::from_utf8_lossy(&bytes).into_owned()
        }
        _ => return None,
    };
    let (line, truncated) = recortar(&mensaje);
    let timestamp_ms = valor
        .get("__REALTIME_TIMESTAMP")
        .and_then(|hora| hora.as_str())
        .and_then(|hora| hora.parse::<i64>().ok())
        .map(|microsegundos| microsegundos / 1_000);
    let unit = ["_SYSTEMD_USER_UNIT", "USER_UNIT", "_SYSTEMD_UNIT", "UNIT"]
        .iter()
        .find_map(|campo| {
            valor
                .get(campo)
                .and_then(|unidad| unidad.as_str())
                .map(str::to_owned)
        });
    let priority = valor
        .get("PRIORITY")
        .and_then(|prioridad| prioridad.as_str())
        .and_then(|prioridad| prioridad.parse::<u8>().ok())
        .filter(|prioridad| *prioridad <= 7);
    let cursor = valor
        .get("__CURSOR")
        .and_then(|cursor| cursor.as_str())
        .map(str::to_owned);
    Some(LineaCruda {
        cursor,
        timestamp_ms,
        unit,
        priority,
        line,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una entrada de journald se lee entera: hora, unidad de
    /// usuario, prioridad, cursor y texto.
    #[test]
    fn una_entrada_se_analiza_entera() {
        let linea = analizar(
            r#"{"__CURSOR":"s=abc;i=1","__REALTIME_TIMESTAMP":"1767139200123456","MESSAGE":"arranca web","PRIORITY":"6","_SYSTEMD_USER_UNIT":"web.service"}"#,
        )
        .expect("la entrada se analiza");
        assert_eq!(linea.cursor.as_deref(), Some("s=abc;i=1"));
        assert_eq!(linea.timestamp_ms, Some(1_767_139_200_123));
        assert_eq!(linea.unit.as_deref(), Some("web.service"));
        assert_eq!(linea.priority, Some(6));
        assert_eq!(linea.line, "arranca web");
        assert!(!linea.truncated);
    }

    /// El mensaje no UTF-8 llega como array de bytes y se decodifica
    /// con pérdida sin romper el flujo; sin mensaje no hay línea.
    #[test]
    fn el_mensaje_en_bytes_se_decodifica_con_perdida() {
        let linea = analizar(r#"{"MESSAGE":[104,111,108,97,255],"USER_UNIT":"web.service"}"#)
            .expect("la entrada se analiza");
        assert!(linea.line.starts_with("hola"), "{}", linea.line);
        assert_eq!(linea.unit.as_deref(), Some("web.service"));
        assert!(analizar(r#"{"PRIORITY":"6"}"#).is_none());
        assert!(analizar("esto no es json").is_none());
    }

    /// Escenario «Sin journal alcanzable»: ningún directorio
    /// existente degrada con el montaje exacto, sin lanzar nada.
    #[tokio::test]
    async fn sin_directorios_degrada_con_el_montaje() {
        let fuente = Journalctl::new(
            PathBuf::from("/no/existe/journalctl"),
            vec![PathBuf::from("/no/existe/journal")],
        );
        let mut receptor = fuente
            .seguir(
                &[UnidadDeTarjeta {
                    file: "web.container".to_owned(),
                    unit: "web.service".to_owned(),
                }],
                200,
                None,
            )
            .await;
        match receptor.recv().await {
            Some(EventoDeLector::Degradado {
                reason,
                missing_mount,
            }) => {
                assert!(reason.contains("directorio de journal"), "{reason}");
                assert_eq!(
                    missing_mount.as_deref(),
                    Some("Volume=/no/existe/journal:/no/existe/journal:ro")
                );
            }
            otro => panic!("se esperaba degradado: {otro:?}"),
        }
    }

    /// Una cola que pasa del tope se drena entera: la lectura
    /// termina con lo conservado en vez de bloquear a
    /// journalctl en el tubo hasta vencer el plazo, y pide
    /// solo los campos que el análisis lee. Regresión de la
    /// pasada del 2027-01-02.
    #[tokio::test]
    async fn cola_que_pasa_del_tope_se_drena() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = dir.path().join("journalctl");
        std::fs::write(
            &ruta,
            "#!/bin/sh\ncase \"$*\" in *--output-fields=*) ;; *) exit 3 ;; esac\nhead -c 20000000 /dev/zero | tr '\\0' x\necho\n",
        )
        .expect("script");
        std::fs::set_permissions(&ruta, std::fs::Permissions::from_mode(0o755))
            .expect("ejecutable");
        let fuente = Journalctl::new(ruta, vec![dir.path().to_path_buf()]);
        let lineas = fuente
            .cola_de_unidad("podpot.service", 2_000)
            .await
            .expect("la cola drenada no degrada");
        assert!(lineas.is_empty(), "{lineas:?}");
    }
}

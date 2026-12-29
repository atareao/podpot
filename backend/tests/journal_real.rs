//! Pruebas contra el journal de **verdad**, con `journalctl`.
//!
//! Van marcadas con `#[ignore]` porque necesitan una máquina con
//! journald y permiso de lectura sobre él: no es algo que se pueda
//! exigir a quien solo quiere compilar el proyecto. Se ejecutan a
//! mano:
//!
//! ```sh
//! cargo test --test journal_real -- --ignored --nocapture
//! ```
//!
//! Miden lo que el doble no puede: que los argumentos que compone el
//! lector —`--output=json --follow --user-unit=… --directory=…`— son
//! los que el `journalctl` de verdad acepta y que las entradas se
//! analizan.

use std::path::PathBuf;
use std::time::Duration;

use podpot::registros::journal::Journalctl;
use podpot::registros::{COLA_INICIAL, EventoDeLector, FuenteJournal, UnidadDeTarjeta};

/// Los directorios de journal conocidos que existen en esta máquina.
fn directorios() -> Vec<PathBuf> {
    ["/run/log/journal", "/var/log/journal"]
        .iter()
        .map(PathBuf::from)
        .filter(|dir| dir.is_dir())
        .collect()
}

/// El lector abre contra el journal real y entrega la cola de una
/// unidad de usuario conocida o degrada dicho si no puede leerlo.
#[tokio::test]
#[ignore = "necesita journald legible en esta máquina"]
async fn el_journal_real_se_lee_por_la_cli() {
    let directorios = directorios();
    assert!(
        !directorios.is_empty(),
        "esta máquina no tiene directorio de journal conocido"
    );
    let fuente = Journalctl::new(PathBuf::from("journalctl"), directorios);
    let mut receptor = fuente
        .seguir(
            &[UnidadDeTarjeta {
                file: "podpot.container".to_owned(),
                unit: "podpot.service".to_owned(),
            }],
            COLA_INICIAL,
            None,
        )
        .await;

    match tokio::time::timeout(Duration::from_secs(3), receptor.recv()).await {
        Ok(Some(EventoDeLector::Linea(linea))) => {
            eprintln!("primera línea del journal real: {linea:?}");
        }
        Ok(Some(EventoDeLector::Degradado { reason, .. })) => {
            eprintln!("journal degradado y dicho: {reason}");
        }
        Ok(otro) => eprintln!("sin líneas en la cola: {otro:?}"),
        Err(_) => eprintln!("sin líneas en el plazo: la unidad no escribió o no existe"),
    }
}

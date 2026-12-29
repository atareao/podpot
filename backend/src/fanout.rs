//! El fan-out: convierte los avisos del vigilante en avisos al modelo.
//!
//! Es la junta entre las dos mitades del canal en vivo. El vigilante
//! ([`UnitWatcher`]) dice «algo cambió» y no transporta datos; el canal
//! del modelo ([`AppState::avisos_modelo`]) dice «reconstruye». Esta
//! tarea es lo que va de uno al otro: por cada aviso del vigilante,
//! avisa al modelo y quien escucha reconstruye la instantánea entera
//! desde archivos, systemd y Podman.
//!
//! Que el aviso no traiga datos es lo que hace que esta tarea sea tan
//! corta: no hay que decidir **qué** cambió —una unidad que arranca,
//! una quadlet nueva, un `daemon-reload`— ni mantener un estado
//! incremental que pueda divergir de las tres capas.

use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use crate::state::AppState;
use crate::systemd::UnitWatcher;

/// Arranca la tarea del fan-out y devuelve su trazo.
///
/// Se suscribe **antes** de lanzar la tarea, y eso no es un detalle: el canal de
/// avisos no guarda historia, así que una suscripción perezosa perdería los avisos
/// que llegaran entre el arranque y la primera vuelta del bucle.
pub fn arrancar(estado: AppState, vigilante: &dyn UnitWatcher) -> JoinHandle<()> {
    let avisos = vigilante.subscribe();

    tokio::spawn(ejecutar(estado, avisos))
}

/// El bucle del fan-out: por cada aviso, avisa al modelo.
///
/// Termina —sin dejar nada colgado— cuando el proceso se apaga o cuando el
/// vigilante se va, que es lo que pasa si se cae el bus.
pub async fn ejecutar(estado: AppState, mut avisos: broadcast::Receiver<()>) {
    let AppState {
        avisos_modelo,
        mut apagado,
        ..
    } = estado;

    loop {
        tokio::select! {
            biased;

            // El cierre se mira primero: apagándose no se avisa de nada más.
            cierre = apagado.wait_for(|apagado| *apagado) => {
                let _ = cierre;
                return;
            }
            aviso = avisos.recv() => match aviso {
                Ok(()) => {}
                // El fan-out se quedó atrás y el canal tiró avisos viejos. No
                // hay nada que recuperar: la reconstrucción es de la
                // instantánea entera, así que este aviso ya la pone al día.
                Err(broadcast::error::RecvError::Lagged(omitidos)) => {
                    tracing::debug!(
                        omitidos,
                        "el fan-out se saltó avisos de cambio: se avisa igual"
                    );
                }
                Err(broadcast::error::RecvError::Closed) => return,
            },
        }

        // Sin suscriptores el envío falla, y no es un error: nadie mira.
        let _ = avisos_modelo.send(());
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::entorno_con_vigilante;

    use super::arrancar;

    /// El plazo de las esperas de estas pruebas: de sobra para una tarea en
    /// memoria, corto para que una prueba rota no cuelgue la suite.
    const ESPERA: Duration = Duration::from_secs(5);

    /// Escenario «Cambio detectado por señal»: un aviso del vigilante
    /// llega como aviso al modelo, para que reconstruya la instantánea.
    #[tokio::test]
    async fn un_aviso_del_vigilante_avisa_al_modelo() {
        let doble = Arc::new(FakeSystemd::demo());
        let (entorno, vigilante) = entorno_con_vigilante(doble.clone()).await;

        // Suscribirse antes de arrancar: el canal no guarda historia.
        let mut avisos = entorno.state().avisos_modelo.subscribe();
        let fanout = arrancar(entorno.state().clone(), vigilante.as_ref());

        doble.notificar();

        tokio::time::timeout(ESPERA, avisos.recv())
            .await
            .expect("el aviso tiene que llegar al modelo")
            .expect("el canal sigue vivo mientras el fan-out exista");

        entorno.cerrar();
        tokio::time::timeout(ESPERA, fanout)
            .await
            .expect("el fan-out tiene que terminar al apagarse")
            .expect("el fan-out no puede entrar en pánico");
    }

    /// Escenario «Apagado con un cliente conectado» (la mitad del fan-out): al
    /// dispararse el cierre, el bucle termina en vez de quedarse esperando avisos.
    ///
    /// Es lo que impide que el apagado ordenado se quede colgado: `serve` espera a
    /// las tareas en curso, y una que no termina nunca lo bloquearía.
    #[tokio::test]
    async fn el_cierre_detiene_el_fanout() {
        let doble = Arc::new(FakeSystemd::demo());
        let (entorno, vigilante) = entorno_con_vigilante(doble).await;

        let fanout = arrancar(entorno.state().clone(), vigilante.as_ref());

        entorno.cerrar();

        tokio::time::timeout(ESPERA, fanout)
            .await
            .expect("el cierre tiene que terminar el fan-out")
            .expect("el fan-out no puede entrar en pánico");
    }

    /// Y el cierre gana aunque no llegue ningún aviso: el bucle no espera a que
    /// haya trabajo para mirar el cierre.
    #[tokio::test]
    async fn el_cierre_detiene_el_fanout_aunque_no_haya_avisos() {
        let doble = Arc::new(FakeSystemd::demo());
        let (entorno, vigilante) = entorno_con_vigilante(doble).await;

        // Un estado ya apagado antes de arrancar: el fan-out no puede quedarse
        // esperando un aviso que no va a llegar.
        entorno.cerrar();
        let fanout = arrancar(entorno.state().clone(), vigilante.as_ref());

        tokio::time::timeout(ESPERA, fanout)
            .await
            .expect("un fan-out que arranca apagado tiene que terminar enseguida")
            .expect("el fan-out no puede entrar en pánico");
    }
}

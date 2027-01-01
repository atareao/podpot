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
//!
//! Con webhook encendido, el fan-out además siembra la foto
//! —sin avisar de lo ya fallido— al arrancar y cada vez que
//! Ajustes lo enciende en caliente, y en cada aviso
//! reconstruye el modelo para comparar transiciones a
//! fallida y de recuperación. Apagado no reconstruye nada:
//! cero coste y cero llamadas, y la foto se suelta. El envío
//! va en una tarea aparte para que un receptor lento no
//! retrase los avisos al modelo.

use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use crate::modelo;
use crate::state::AppState;
use crate::systemd::UnitWatcher;
use crate::webhook::{FotoAnterior, ahora_ms, enviar_con_reintento};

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
/// Con webhook, siembra la foto inicial reconstruyendo sin
/// avisar y compara en cada aviso; los eventos salen en una
/// tarea aparte, en orden. Termina —sin dejar nada colgado—
/// cuando el proceso se apaga o cuando el vigilante se va,
/// que es lo que pasa si se cae el bus.
pub async fn ejecutar(estado: AppState, mut avisos: broadcast::Receiver<()>) {
    let mut apagado = estado.apagado.clone();

    // La siembra va antes del bucle: la suscripción ya está
    // hecha y los avisos que lleguen mientras se reconstruye
    // quedan en el canal para compararse después.
    // Suscribirse antes de mirar si está encendido: un
    // encendido entre la mirada y la suscripción no se
    // puede perder.
    let mut webhook_vivo = estado.webhook.suscribir();
    let mut foto = if estado.webhook.activo() {
        let instantanea = modelo::construir(
            &estado.config,
            estado.systemd.as_ref(),
            estado.inventario.as_ref(),
        )
        .await;
        Some(FotoAnterior::sembrar(&instantanea))
    } else {
        None
    };

    enum Despertar {
        Cierre,
        Webhook(bool),
        Aviso,
    }

    loop {
        let despertar = tokio::select! {
            biased;

            // El cierre se mira primero: apagándose no se avisa de nada más.
            cierre = apagado.wait_for(|apagado| *apagado) => {
                let _ = cierre;
                Despertar::Cierre
            }
            cambio = webhook_vivo.changed() => match cambio {
                Ok(()) => Despertar::Webhook(*webhook_vivo.borrow_and_update()),
                // El titular vive en el estado: si se va,
                // el proceso se está apagando.
                Err(_) => Despertar::Cierre,
            },
            aviso = avisos.recv() => match aviso {
                Ok(()) => Despertar::Aviso,
                // El fan-out se quedó atrás y el canal tiró avisos viejos. No
                // hay nada que recuperar: la reconstrucción es de la
                // instantánea entera, así que este aviso ya la pone al día.
                Err(broadcast::error::RecvError::Lagged(omitidos)) => {
                    tracing::debug!(
                        omitidos,
                        "el fan-out se saltó avisos de cambio: se avisa igual"
                    );
                    Despertar::Aviso
                }
                Err(broadcast::error::RecvError::Closed) => Despertar::Cierre,
            },
        };

        match despertar {
            Despertar::Cierre => return,
            Despertar::Webhook(true) => {
                // Encendido en caliente: sembrar sin avisar
                // de lo que ya estaba fallido.
                let instantanea = modelo::construir(
                    &estado.config,
                    estado.systemd.as_ref(),
                    estado.inventario.as_ref(),
                )
                .await;
                foto = Some(FotoAnterior::sembrar(&instantanea));
                continue;
            }
            Despertar::Webhook(false) => {
                foto = None;
                continue;
            }
            Despertar::Aviso => {}
        }

        // Sin suscriptores el envío falla, y no es un error: nadie mira.
        let _ = estado.avisos_modelo.send(());
        // La vigilancia de vuelta automática se despierta
        // con el mismo aviso: sin ventana vuelve a dormir
        // sin inspeccionar nada.
        estado.despertar_vigilancia.notify_one();

        if let (Some(foto), Some(avisador)) = (&mut foto, estado.webhook.actual()) {
            let instantanea = modelo::construir(
                &estado.config,
                estado.systemd.as_ref(),
                estado.inventario.as_ref(),
            )
            .await;
            let eventos = foto.comparar(&instantanea, ahora_ms());
            if !eventos.is_empty() {
                tokio::spawn(async move {
                    for evento in &eventos {
                        enviar_con_reintento(avisador.as_ref(), evento).await;
                    }
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use crate::systemd::ActiveState;
    use crate::systemd::fake::FakeSystemd;
    use crate::test_support::{entorno_con_vigilante, escribir_demo};
    use crate::webhook::fake::FakeWebhook;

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
    /// Con webhook, una unidad gobernada que pasa a fallida
    /// avisa una vez y su recuperación otra; el estado
    /// inicial sembrado no avisa.
    #[tokio::test]
    async fn el_webhook_avisa_de_fallida_y_recuperacion() {
        let doble = Arc::new(FakeSystemd::demo());
        let (entorno, vigilante) = entorno_con_vigilante(doble.clone()).await;
        escribir_demo(&entorno);

        let webhook = Arc::new(FakeWebhook::new());
        let estado = entorno.state().clone();
        estado.webhook.fijar(Some(webhook.clone()));
        let mut avisos = estado.avisos_modelo.subscribe();
        let fanout = arrancar(estado, vigilante.as_ref());

        // Un aviso inocuo confirma que la siembra terminó:
        // el bucle solo avisa al modelo tras sembrar.
        doble.notificar();
        tokio::time::timeout(ESPERA, avisos.recv())
            .await
            .expect("el aviso inocuo llega al modelo")
            .expect("el canal sigue vivo");
        assert!(webhook.intentos().is_empty(), "sembrar no avisa");

        doble.con_estado("podpot-demo-db.service", ActiveState::Failed);
        esperar_intentos(&webhook, 1).await;
        assert_eq!(webhook.intentos()[0].event, "unit_failed");
        assert_eq!(webhook.intentos()[0].service, "podpot-demo-db.container");

        doble.con_estado("podpot-demo-db.service", ActiveState::Active);
        esperar_intentos(&webhook, 2).await;
        assert_eq!(webhook.intentos()[1].event, "unit_recovered");

        entorno.cerrar();
        tokio::time::timeout(ESPERA, fanout)
            .await
            .expect("el fan-out termina al apagarse")
            .expect("el fan-out no puede entrar en pánico");
    }

    /// Encender el webhook en caliente siembra sin avisar
    /// de lo ya fallido; apagarlo suelta la foto y deja de
    /// comparar.
    #[tokio::test]
    async fn el_webhook_en_caliente_siembra_y_apagado_no_compara() {
        let doble = Arc::new(FakeSystemd::demo());
        let (entorno, vigilante) = entorno_con_vigilante(doble.clone()).await;
        escribir_demo(&entorno);
        let estado = entorno.state().clone();
        let mut avisos = estado.avisos_modelo.subscribe();
        let fanout = arrancar(estado.clone(), vigilante.as_ref());

        doble.con_estado("podpot-demo-db.service", ActiveState::Failed);
        tokio::time::timeout(ESPERA, avisos.recv())
            .await
            .expect("aviso sin webhook")
            .expect("canal vivo");

        let webhook = Arc::new(FakeWebhook::new());
        estado.webhook.fijar(Some(webhook.clone()));
        doble.notificar();
        tokio::time::timeout(ESPERA, avisos.recv())
            .await
            .expect("aviso tras encender")
            .expect("canal vivo");
        assert!(webhook.intentos().is_empty(), "sembrar no avisa");

        doble.con_estado("podpot-demo-db.service", ActiveState::Active);
        esperar_intentos(&webhook, 1).await;
        assert_eq!(webhook.intentos()[0].event, "unit_recovered");

        estado.webhook.fijar(None);
        doble.con_estado("podpot-demo-db.service", ActiveState::Failed);
        tokio::time::timeout(ESPERA, avisos.recv())
            .await
            .expect("aviso tras apagar")
            .expect("canal vivo");
        assert_eq!(webhook.intentos().len(), 1, "apagado no compara");

        entorno.cerrar();
        tokio::time::timeout(ESPERA, fanout)
            .await
            .expect("el fan-out termina al apagarse")
            .expect("el fan-out no puede entrar en pánico");
    }

    /// Espera por condición a que el doble anote `cuantos`
    /// intentos, sin fiarse del reloj de pared más que como
    /// plazo de la prueba.
    async fn esperar_intentos(webhook: &FakeWebhook, cuantos: usize) {
        tokio::time::timeout(ESPERA, async {
            while webhook.intentos().len() < cuantos {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("el aviso tiene que llegar al doble");
    }
}

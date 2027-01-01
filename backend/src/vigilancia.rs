//! La vigilancia de vuelta atrás automática.
//!
//! Duerme sin ventana: la despiertan los avisos del
//! vigilante systemd —por el fan-out—, el armado de una
//! observación y un temporizador acotado solo mientras hay
//! ventana abierta. Fuera de ventana no inspecciona nada ni
//! reconstruye el modelo si no hay anterior conocida que el
//! temporizador nativo pudiera mover: coste cero de sondeo.
//!
//! Dentro de ventana juzga solo los servicios observados,
//! con lecturas acotadas de su contenedor: unidad fallida,
//! bucle por contador de reinicios —dos o más desde la
//! base— y healthcheck `unhealthy` tras su periodo de
//! arranque declarado. Sin señal no hay vuelta: un servicio
//! lento sin healthcheck no se declara roto por tardar, y
//! activo al cerrar la ventana es éxito dicho como ventana
//! cerrada sin señal.
//!
//! La vuelta reutiliza la resolución y el trabajo del PR 6
//! con actor `podpot`, sin reautenticación. El temporizador
//! nativo se observa en lo observable: si podpot conocía la
//! imagen anterior y el contenedor pasa a otra con política
//! efectiva activa, se arma observación con origen nativo;
//! sin anterior guardada no se arma ni se inventa, y la
//! ficha lo dice.

use std::time::Duration;

use tokio::task::JoinHandle;

use crate::api::modelo::construir;
use crate::api::vuelta_atras::ejecutar_automatica;
use crate::comprobacion::{
    ImagenAnteriorGuardada, ObservacionNueva, ahora_ms, anotaciones, armar_observaciones,
    cerrar_observaciones, fijar_base_observacion, observacion_vigente,
};
use crate::podman::InspeccionContenedor;
use crate::state::AppState;
use crate::webhook::{EventoWebhook, enviar_con_reintento};

/// Ritmo de lectura acotada dentro de ventana.
///
/// Solo mientras hay ventana abierta y solo de los
/// contenedores observados: fuera, la tarea duerme.
const LECTURA_EN_VENTANA: Duration = Duration::from_secs(15);

/// La señal que dispara la vuelta automática.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Senal {
    /// La unidad pasó a fallida.
    UnidadFallida,
    /// El contenedor salió y systemd lo reinició dos o
    /// más veces dentro de la ventana.
    BucleReinicios,
    /// El healthcheck pasó a `unhealthy` tras su periodo
    /// de arranque declarado.
    HealthUnhealthy,
}

impl Senal {
    /// Nombre estable de la señal, en registro y webhook.
    pub fn como_str(self) -> &'static str {
        match self {
            Senal::UnidadFallida => "unit_failed",
            Senal::BucleReinicios => "restart_loop",
            Senal::HealthUnhealthy => "health_unhealthy",
        }
    }
}

/// Juzga una observación con lo leído: señal o nada.
///
/// Sin señal no hay vuelta, por lento que vaya el servicio:
/// tardar no es romperse.
pub fn juzgar(
    estado_unidad: Option<&str>,
    inspeccion: Option<&InspeccionContenedor>,
    anotacion: &ImagenAnteriorGuardada,
    ahora: i64,
) -> Option<Senal> {
    if estado_unidad == Some("failed") {
        return Some(Senal::UnidadFallida);
    }
    let inspeccion = inspeccion?;
    if let (Some(base), Some(contador)) = (
        anotacion.observation_restart_count,
        inspeccion.restart_count,
    ) && contador - base >= 2
    {
        return Some(Senal::BucleReinicios);
    }
    if inspeccion.health_status.as_deref() == Some("unhealthy") {
        // `unhealthy` tras el periodo declarado: si el
        // periodo y el arranque se leen, se espera a que
        // pase; sin periodo declarado no hay periodo que
        // esperar y la señal vale tal cual.
        let tras_arranque = match (inspeccion.health_start_period_ms, inspeccion.started_at_ms) {
            (Some(periodo), Some(arranque)) => ahora >= arranque + periodo,
            _ => true,
        };
        if tras_arranque {
            return Some(Senal::HealthUnhealthy);
        }
    }
    None
}

/// Lo que una pasada hizo, para las pruebas y el registro.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ResultadoPasada {
    /// Contenedores inspeccionados en la pasada.
    pub inspecciones: usize,
    /// Servicios revertidos automáticamente.
    pub revertidos: Vec<String>,
    /// Observaciones armadas por el temporizador nativo.
    pub armadas_nativas: Vec<String>,
    /// Observaciones cerradas por caducar sin señal.
    pub caducadas: Vec<String>,
}

/// Arranca la vigilancia y devuelve su trazo.
///
/// La primera pasada retoma lo que quedara abierto al
/// reiniciar podpot: ventana vigente se sigue mirando y
/// vencida se cierra dicha, sin fingir control con podpot
/// caído.
pub fn arrancar(estado: AppState) -> JoinHandle<()> {
    tokio::spawn(ejecutar(estado))
}

/// El bucle: pasada, y dormir hasta aviso, armado o el
/// próximo cierre o lectura acotada si hay ventana.
async fn ejecutar(estado: AppState) {
    let mut apagado = estado.apagado.clone();
    loop {
        if *apagado.borrow() {
            return;
        }
        pasada(&estado, ahora_ms()).await;
        let ahora = ahora_ms();
        let vigentes: Vec<i64> = anotaciones(&estado.estado_actualizaciones)
            .values()
            .filter(|a| observacion_vigente(a, ahora))
            .filter_map(|a| a.observation_until_ms)
            .collect();
        let espera = if vigentes.is_empty() {
            None
        } else {
            let hasta_cierre = vigentes
                .iter()
                .min()
                .map(|hasta| Duration::from_millis((hasta - ahora).max(0) as u64))
                .unwrap_or(LECTURA_EN_VENTANA);
            Some(hasta_cierre.min(LECTURA_EN_VENTANA))
        };
        tokio::select! {
            biased;
            cierre = apagado.wait_for(|apagado| *apagado) => {
                let _ = cierre;
                return;
            }
            () = estado.despertar_vigilancia.notified() => {}
            () = async {
                match espera {
                    Some(espera) => tokio::time::sleep(espera).await,
                    None => std::future::pending::<()>().await,
                }
            } => {}
        }
    }
}

/// Una pasada de vigilancia con la hora dada.
///
/// El reloj entra por parámetro: las pruebas fijan la hora
/// y no se fían del reloj de pared.
pub async fn pasada(estado: &AppState, ahora: i64) -> ResultadoPasada {
    let mut resultado = ResultadoPasada::default();
    let anotadas = anotaciones(&estado.estado_actualizaciones);

    // Ventanas vencidas sin señal: se cierran dichas.
    let vencidas: Vec<String> = anotadas
        .values()
        .filter(|a| {
            a.observation_status.as_deref() == Some("watching")
                && !a.observation_until_ms.is_some_and(|hasta| hasta > ahora)
        })
        .map(|a| a.service_id.clone())
        .collect();
    if !vencidas.is_empty() {
        resultado.caducadas = cerrar_observaciones(
            &estado.estado_actualizaciones,
            &vencidas,
            ahora,
            "expired",
            None,
            "la ventana de observación cerró sin señal de fallo: la vuelta atrás manual sigue disponible durante el plazo",
            false,
        );
        for servicio in &resultado.caducadas {
            crate::acciones::registrar(
                "podpot",
                "rollback-observation-expired",
                servicio,
                "expired",
            );
        }
        let _ = estado.avisos_modelo.send(());
    }

    let anotadas = anotaciones(&estado.estado_actualizaciones);
    let vigentes: Vec<ImagenAnteriorGuardada> = anotadas
        .values()
        .filter(|a| observacion_vigente(a, ahora))
        .cloned()
        .collect();
    // Candidatas a armar por el nativo: anterior conocida,
    // sin revertir y sin ventana vigente. Sin ninguna y sin
    // ventana, ni modelo ni inspección: coste cero.
    let candidatas_nativas: Vec<ImagenAnteriorGuardada> = anotadas
        .values()
        .filter(|a| {
            !a.reverted
                && (a.previous_image_id.is_some() || a.previous_image_digest.is_some())
                && !observacion_vigente(a, ahora)
        })
        .cloned()
        .collect();
    if vigentes.is_empty() && candidatas_nativas.is_empty() {
        return resultado;
    }

    let foto = construir(estado).await;
    let inventario = estado.inventario.inventario().await.ok();

    // Armar lo del temporizador nativo en lo observable.
    let ventana = estado.ajustes.actuales().rollback_window_minutes;
    let mut nuevas: Vec<ObservacionNueva> = Vec::new();
    for anotacion in &candidatas_nativas {
        let Some(servicio) = foto.services.iter().find(|s| s.id == anotacion.service_id) else {
            continue;
        };
        if !matches!(
            servicio.auto_update_policy.effective.as_deref(),
            Some("registry") | Some("local")
        ) {
            continue;
        }
        let Some(inventario) = inventario.as_ref() else {
            continue;
        };
        let Some(contenedor) = inventario
            .contenedores
            .iter()
            .find(|c| Some(&c.id) == servicio.podman.id.as_ref())
        else {
            continue;
        };
        let Some(imagen_actual) = contenedor.imagen_id.clone() else {
            continue;
        };
        // Sigue en la anterior o en la candidata conocida:
        // nada nuevo que observar.
        if Some(&imagen_actual) == anotacion.previous_image_id.as_ref()
            || Some(&imagen_actual) == anotacion.candidate_image_id.as_ref()
        {
            continue;
        }
        // Imagen nueva con política activa y anterior
        // conocida: el nativo actualizó. Si la anotación
        // venía de una actualización aplicada por podpot,
        // la que corría era la candidata y rota a anterior;
        // si venía de descargar sin aplicar, la anterior
        // anotada sigue siendo la que corría.
        let (anterior_id, anterior_digest) =
            if anotacion.origin != "entity" && anotacion.candidate_image_id.is_some() {
                (
                    anotacion.candidate_image_id.clone(),
                    anotacion.candidate_digest.clone(),
                )
            } else {
                (None, None)
            };
        nuevas.push(ObservacionNueva {
            service_id: anotacion.service_id.clone(),
            started_at_ms: ahora,
            until_ms: ahora + i64::from(ventana) * 60_000,
            origin: "native_timer".to_owned(),
            container_id: Some(contenedor.id.clone()),
            restart_count: None,
            candidate_image_id: Some(imagen_actual),
            previous_image_id: anterior_id,
            previous_image_digest: anterior_digest,
        });
    }
    if !nuevas.is_empty() {
        resultado.armadas_nativas = armar_observaciones(&estado.estado_actualizaciones, &nuevas);
        for servicio in &resultado.armadas_nativas {
            crate::acciones::registrar(
                "podpot",
                "rollback-observation-armed",
                servicio,
                "native_timer",
            );
        }
        let _ = estado.avisos_modelo.send(());
    }

    // Juzgar las vigentes, incluidas las recién armadas.
    let anotadas = anotaciones(&estado.estado_actualizaciones);
    let vigentes: Vec<ImagenAnteriorGuardada> = anotadas
        .values()
        .filter(|a| observacion_vigente(a, ahora))
        .cloned()
        .collect();
    for anotacion in &vigentes {
        let Some(servicio) = foto.services.iter().find(|s| s.id == anotacion.service_id) else {
            cerrar_observaciones(
                &estado.estado_actualizaciones,
                std::slice::from_ref(&anotacion.service_id),
                ahora,
                "cancelled",
                Some("service_gone"),
                "observación cerrada: el servicio ya no está en el modelo",
                true,
            );
            continue;
        };
        let objetivo_inspeccion = servicio
            .podman
            .id
            .clone()
            .or_else(|| anotacion.observation_container_id.clone())
            .or_else(|| servicio.podman.expected_name.clone());
        let inspeccion = match objetivo_inspeccion {
            Some(objetivo) => {
                resultado.inspecciones += 1;
                estado.inspector_podman.inspeccionar(&objetivo).await.ok()
            }
            None => None,
        };
        if let Some(inspeccion) = &inspeccion
            && anotacion.observation_restart_count.is_none()
        {
            fijar_base_observacion(
                &estado.estado_actualizaciones,
                &anotacion.service_id,
                Some(inspeccion.container_id.clone()),
                inspeccion.restart_count,
            );
        }
        let senal = juzgar(
            servicio.systemd.active_state.as_deref(),
            inspeccion.as_ref(),
            anotacion,
            ahora,
        );
        let Some(senal) = senal else {
            continue;
        };
        match ejecutar_automatica(estado, &anotacion.service_id, senal.como_str()).await {
            Ok(revertidos) => {
                // Webhook de vuelta, una vez por servicio
                // revertido, con claves exactas.
                if let Some(avisador) = estado.webhook.actual() {
                    for servicio_id in &revertidos {
                        if let Some(revertido) = foto.services.iter().find(|s| &s.id == servicio_id)
                        {
                            let evento = EventoWebhook::vuelta_atras(
                                revertido.card_id.clone(),
                                revertido.card_name.clone(),
                                revertido.id.clone(),
                                revertido.systemd.expected_unit.clone(),
                                senal.como_str().to_owned(),
                                revertido.image.clone(),
                                anotacion.candidate_digest.clone(),
                                ahora_ms(),
                            );
                            enviar_con_reintento(avisador.as_ref(), &evento).await;
                        }
                    }
                }
                resultado.revertidos.extend(revertidos);
            }
            Err(motivo) => {
                cerrar_observaciones(
                    &estado.estado_actualizaciones,
                    std::slice::from_ref(&anotacion.service_id),
                    ahora,
                    "blocked",
                    Some(senal.como_str()),
                    &format!(
                        "la señal {} disparó la vuelta automática pero no se pudo volver: {motivo}",
                        senal.como_str()
                    ),
                    true,
                );
                crate::acciones::registrar(
                    "podpot",
                    "rollback-auto",
                    &anotacion.service_id,
                    "error",
                );
                let _ = estado.avisos_modelo.send(());
            }
        }
    }
    resultado
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::comprobacion::ImagenAnteriorGuardada;

    fn anotacion() -> ImagenAnteriorGuardada {
        ImagenAnteriorGuardada {
            service_id: "web.container".to_owned(),
            service_name: "web".to_owned(),
            card_id: "label:web".to_owned(),
            card_name: "web".to_owned(),
            unit: "web.service".to_owned(),
            declared_image: Some("docker.io/library/nginx:latest".to_owned()),
            previous_image_digest: Some("sha256:anterior".to_owned()),
            previous_image_id: Some("sha256:anterior".to_owned()),
            previous_repo_digests: vec!["sha256:anterior".to_owned()],
            candidate_image_id: Some("sha256:candidata".to_owned()),
            candidate_digest: Some("sha256:candidata".to_owned()),
            updated_at_ms: 1_000_000,
            origin: "card".to_owned(),
            reverted: false,
            reverted_at_ms: None,
            rollback_blocked_until_ms: None,
            protection_until_ms: None,
            notified_digest: None,
            observation_status: Some("watching".to_owned()),
            observation_started_at_ms: Some(1_000_000),
            observation_until_ms: Some(1_600_000),
            observation_signal: None,
            observation_message: None,
            observation_origin: Some("podpot".to_owned()),
            observation_container_id: Some("c1".to_owned()),
            observation_restart_count: Some(3),
        }
    }

    fn inspeccion() -> InspeccionContenedor {
        InspeccionContenedor {
            container_id: "c1".to_owned(),
            image_id: Some("sha256:candidata".to_owned()),
            estado: Some("running".to_owned()),
            restart_count: Some(3),
            health_status: None,
            health_start_period_ms: None,
            started_at_ms: Some(1_000_000),
        }
    }

    #[test]
    fn unidad_fallida_es_senal() {
        assert_eq!(
            juzgar(Some("failed"), None, &anotacion(), 1_100_000),
            Some(Senal::UnidadFallida)
        );
    }

    #[test]
    fn bucle_es_contador_que_crece_dos_o_mas() {
        let mut inspeccion = inspeccion();
        inspeccion.restart_count = Some(4);
        assert_eq!(
            juzgar(Some("active"), Some(&inspeccion), &anotacion(), 1_100_000),
            None,
            "un reinicio no es bucle"
        );
        inspeccion.restart_count = Some(5);
        assert_eq!(
            juzgar(Some("active"), Some(&inspeccion), &anotacion(), 1_100_000),
            Some(Senal::BucleReinicios)
        );
    }

    #[test]
    fn unhealthy_tras_el_periodo_de_arranque_es_senal() {
        let mut inspeccion = inspeccion();
        inspeccion.health_status = Some("unhealthy".to_owned());
        inspeccion.health_start_period_ms = Some(60_000);
        assert_eq!(
            juzgar(Some("active"), Some(&inspeccion), &anotacion(), 1_030_000),
            None,
            "dentro del periodo de arranque no se declara roto"
        );
        assert_eq!(
            juzgar(Some("active"), Some(&inspeccion), &anotacion(), 1_100_000),
            Some(Senal::HealthUnhealthy)
        );
    }

    #[test]
    fn servicio_lento_sin_senal_no_vuelve() {
        // Activo, sin healthcheck, sin reinicios: tardar no
        // es romperse y no hay señal que juzgar.
        assert_eq!(
            juzgar(Some("active"), Some(&inspeccion()), &anotacion(), 1_590_000),
            None
        );
        assert_eq!(
            juzgar(Some("activating"), None, &anotacion(), 1_590_000),
            None
        );
    }

    // Integración de pasada con la casa de la vuelta manual:
    // web en marcha con anterior y candidata en disco.

    use std::sync::Arc;

    use crate::comprobacion::{anotar_actualizacion, armar_observaciones};
    use crate::podman::fake::{FakeInspector, FakeInventario, FakeReetiquetado};
    use crate::podman::{ContenedorReal, ImagenReal, Inventario};
    use crate::state::AppState;
    use crate::systemd::fake::FakeSystemd;
    use crate::systemd::{ActiveState, UnitFileState, UnitName, UnitOrigin, UnitStatus};
    use crate::test_support::{Entorno, entorno_con_vuelta_atras};
    use crate::webhook::fake::FakeWebhook;

    fn unidad(activa: bool, fallida: bool) -> UnitStatus {
        UnitStatus {
            name: UnitName::parse("web.service").expect("nombre"),
            active_state: if fallida {
                ActiveState::Failed
            } else if activa {
                ActiveState::Active
            } else {
                ActiveState::Inactive
            },
            sub_state: if fallida {
                "failed".to_owned()
            } else if activa {
                "running".to_owned()
            } else {
                "dead".to_owned()
            },
            unit_file_state: UnitFileState::Generated,
            origin: UnitOrigin::desde("web.container"),
        }
    }

    fn imagen(id: &str) -> ImagenReal {
        ImagenReal {
            id: id.to_owned(),
            etiquetas_repo: vec!["docker.io/library/nginx:latest".to_owned()],
            ..ImagenReal::default()
        }
    }

    /// Casa con web corriendo la imagen dada, anotación con
    /// anterior conocida y, si se pide, política efectiva.
    async fn casa(
        imagen_en_uso: &str,
        fallida: bool,
        con_politica: bool,
        con_anotacion: bool,
    ) -> (Entorno, Arc<FakeReetiquetado>, Arc<FakeSystemd>) {
        let systemd = Arc::new(FakeSystemd::con([unidad(true, fallida)]));
        let mut contenedor = ContenedorReal {
            id: "id-web".to_owned(),
            nombre: "systemd-web".to_owned(),
            estado: "running".to_owned(),
            imagen_id: Some(imagen_en_uso.to_owned()),
            uso_conocido: true,
            ..ContenedorReal::default()
        };
        if con_politica {
            contenedor
                .etiquetas
                .insert("io.containers.autoupdate".to_owned(), "registry".to_owned());
        }
        let inventario = Arc::new(FakeInventario::con(Inventario {
            contenedores: vec![contenedor],
            imagenes: vec![
                imagen("sha256:vieja"),
                imagen("sha256:nueva"),
                imagen("sha256:tercera"),
            ],
            ..Inventario::default()
        }));
        let reetiquetado = Arc::new(FakeReetiquetado::new());
        let entorno =
            entorno_con_vuelta_atras(systemd.clone(), inventario, reetiquetado.clone(), &[]).await;
        std::fs::write(
            entorno.quadlet_dir().join("web.container"),
            "[Container]\nImage=nginx\nLabel=podpot.stack=web\nAutoUpdate=registry\n",
        )
        .expect("fixture");
        if con_anotacion {
            let mut anotada = anotacion();
            anotada.declared_image = Some("nginx".to_owned());
            anotada.previous_image_id = Some("sha256:vieja".to_owned());
            anotada.previous_image_digest = Some("sha256:digest-vieja".to_owned());
            anotada.previous_repo_digests = Vec::new();
            anotada.candidate_image_id = Some("sha256:nueva".to_owned());
            anotada.candidate_digest = Some("sha256:digest-nueva".to_owned());
            anotada.updated_at_ms = ahora_ms();
            anotada.observation_status = None;
            anotada.observation_started_at_ms = None;
            anotada.observation_until_ms = None;
            anotada.observation_origin = None;
            anotada.observation_container_id = None;
            anotada.observation_restart_count = None;
            anotar_actualizacion(&entorno.state().estado_actualizaciones, &[anotada])
                .expect("anota");
        }
        (entorno, reetiquetado, systemd)
    }

    fn armar(entorno: &Entorno, ahora: i64) {
        let armadas = armar_observaciones(
            &entorno.state().estado_actualizaciones,
            &[ObservacionNueva {
                service_id: "web.container".to_owned(),
                started_at_ms: ahora,
                until_ms: ahora + 600_000,
                origin: "podpot".to_owned(),
                container_id: Some("id-web".to_owned()),
                restart_count: Some(0),
                candidate_image_id: None,
                previous_image_id: None,
                previous_image_digest: None,
            }],
        );
        assert_eq!(armadas, ["web.container"]);
    }

    fn estado_con_inspector(entorno: &Entorno, inspector: Arc<FakeInspector>) -> AppState {
        let mut estado = entorno.state().clone();
        estado.inspector_podman = inspector;
        estado
    }

    #[tokio::test]
    async fn unidad_fallida_vuelve_sola_y_avisa_una_vez() {
        let (entorno, reetiquetado, systemd) = casa("sha256:nueva", true, false, true).await;
        let ahora = ahora_ms();
        armar(&entorno, ahora);
        let inspector = Arc::new(FakeInspector::new());
        inspector.programar("id-web", inspeccion());
        let estado = estado_con_inspector(&entorno, inspector);
        let webhook = Arc::new(FakeWebhook::new());
        estado.webhook.fijar(Some(
            webhook.clone() as Arc<dyn crate::webhook::AvisadorWebhook>
        ));

        let resultado = pasada(&estado, ahora + 1_000).await;
        assert_eq!(resultado.revertidos, ["web.container"]);
        assert_eq!(
            reetiquetado.pedidos(),
            vec![("sha256:vieja".to_owned(), "nginx".to_owned())]
        );
        assert_eq!(
            systemd.acciones_ejecutadas().len(),
            1,
            "reinicia lo que corría"
        );
        let anotada = &anotaciones(&estado.estado_actualizaciones)["web.container"];
        assert!(anotada.reverted);
        assert_eq!(anotada.observation_status.as_deref(), Some("reverted_auto"));
        assert_eq!(anotada.observation_signal.as_deref(), Some("unit_failed"));
        let intentos = webhook.intentos();
        assert_eq!(intentos.len(), 1, "webhook de vuelta una vez");
        assert_eq!(intentos[0].event, "update_rolled_back");
        assert_eq!(intentos[0].signal.as_deref(), Some("unit_failed"));

        // Segunda pasada: ya revertida, no se repite nada.
        let resultado = pasada(&estado, ahora + 2_000).await;
        assert!(resultado.revertidos.is_empty());
        assert_eq!(webhook.intentos().len(), 1);
        assert_eq!(reetiquetado.pedidos().len(), 1);
    }

    #[tokio::test]
    async fn ventana_que_caduca_sin_senal_no_vuelve() {
        let (entorno, reetiquetado, _systemd) = casa("sha256:nueva", false, false, true).await;
        let ahora = ahora_ms();
        armar(&entorno, ahora);
        let inspector = Arc::new(FakeInspector::new());
        inspector.programar("id-web", inspeccion());
        let estado = estado_con_inspector(&entorno, inspector);

        let resultado = pasada(&estado, ahora + 601_000).await;
        assert_eq!(resultado.caducadas, ["web.container"]);
        assert!(resultado.revertidos.is_empty());
        assert!(reetiquetado.pedidos().is_empty());
        let anotada = &anotaciones(&estado.estado_actualizaciones)["web.container"];
        assert_eq!(anotada.observation_status.as_deref(), Some("expired"));
        assert!(!anotada.reverted);
    }

    #[tokio::test]
    async fn fuera_de_ventana_coste_cero() {
        // Sin anotación ni ventana: ni inspección ni modelo.
        let (entorno, _reetiquetado, _systemd) = casa("sha256:nueva", false, false, false).await;
        let inspector = Arc::new(FakeInspector::new());
        let estado = estado_con_inspector(&entorno, inspector.clone());
        let resultado = pasada(&estado, ahora_ms()).await;
        assert_eq!(resultado, ResultadoPasada::default());
        assert!(inspector.pedidos().is_empty());
    }

    #[tokio::test]
    async fn nativo_con_anterior_conocida_arma_y_sin_ella_no_inventa() {
        // El contenedor pasó a una tercera imagen con
        // política efectiva y anterior conocida: se arma
        // con origen nativo y la candidata anterior rota.
        let (entorno, _reetiquetado, _systemd) = casa("sha256:tercera", false, true, true).await;
        let inspector = Arc::new(FakeInspector::new());
        let estado = estado_con_inspector(&entorno, inspector);
        let resultado = pasada(&estado, ahora_ms()).await;
        assert_eq!(resultado.armadas_nativas, ["web.container"]);
        let anotada = &anotaciones(&estado.estado_actualizaciones)["web.container"];
        assert_eq!(anotada.observation_status.as_deref(), Some("watching"));
        assert_eq!(anotada.observation_origin.as_deref(), Some("native_timer"));
        assert_eq!(anotada.previous_image_id.as_deref(), Some("sha256:nueva"));
        assert_eq!(
            anotada.candidate_image_id.as_deref(),
            Some("sha256:tercera")
        );

        // Sin anotación no hay anterior guardada: no se arma.
        let (entorno, _reetiquetado, _systemd) = casa("sha256:tercera", false, true, false).await;
        let inspector = Arc::new(FakeInspector::new());
        let estado = estado_con_inspector(&entorno, inspector.clone());
        let resultado = pasada(&estado, ahora_ms()).await;
        assert!(resultado.armadas_nativas.is_empty());
        assert!(inspector.pedidos().is_empty());
    }

    #[tokio::test]
    async fn bucle_por_contador_vuelve_sola() {
        let (entorno, reetiquetado, _systemd) = casa("sha256:nueva", false, false, true).await;
        let ahora = ahora_ms();
        armar(&entorno, ahora);
        let inspector = Arc::new(FakeInspector::new());
        let mut lectura = inspeccion();
        lectura.restart_count = Some(2);
        inspector.programar("id-web", lectura);
        let estado = estado_con_inspector(&entorno, inspector);
        let resultado = pasada(&estado, ahora + 1_000).await;
        assert_eq!(resultado.revertidos, ["web.container"]);
        assert_eq!(reetiquetado.pedidos().len(), 1);
        let anotada = &anotaciones(&estado.estado_actualizaciones)["web.container"];
        assert_eq!(anotada.observation_signal.as_deref(), Some("restart_loop"));
    }

    #[tokio::test]
    async fn parar_a_mano_cancela_la_observacion_y_queda_registrado() {
        let (entorno, _reetiquetado, _systemd) = casa("sha256:nueva", false, false, true).await;
        let ahora = ahora_ms();
        armar(&entorno, ahora);
        crate::api::cancelar_observacion_manual(
            entorno.state(),
            None,
            &["web.container".to_owned()],
        );
        let anotada = &anotaciones(&entorno.state().estado_actualizaciones)["web.container"];
        assert_eq!(anotada.observation_status.as_deref(), Some("cancelled"));
        assert_eq!(anotada.observation_signal.as_deref(), Some("manual"));
        assert!(
            crate::acciones::ventana().iter().any(|entrada| {
                entrada.action == "rollback-observation-cancel" && entrada.target == "web.container"
            }),
            "la cancelación queda en el registro"
        );
        // Y la vigilancia ya no la juzga: sin inspección.
        let inspector = Arc::new(FakeInspector::new());
        let estado = estado_con_inspector(&entorno, inspector.clone());
        let resultado = pasada(&estado, ahora + 1_000).await;
        assert!(resultado.revertidos.is_empty());
    }
}

//! El binario de podpot: sólo la composición.
//!
//! Aquí no hay lógica: se lee la configuración, se levanta el registro, se
//! elige el cliente de systemd, se compone el estado y se escucha
//! hasta que llega una señal de terminación. Todo lo demás vive en la
//! biblioteca, donde las pruebas lo alcanzan.

use std::process::ExitCode;
use std::sync::Arc;

use tokio::sync::{broadcast, watch};

use podpot::config::{Config, DEFAULT_LOG_FILTER, SystemdBackend};
use podpot::despliegue;
use podpot::editor::generador::{GeneradorQuadlet, ValidadorQuadlet};
use podpot::podman::cliente::{
    PodmanBorrado, PodmanDescarga, PodmanInspeccion, PodmanInventario, PodmanMedicion,
    PodmanReetiquetado,
};
use podpot::podman::terminal::PodmanTerminal;
use podpot::registros::HubDeRegistros;
use podpot::registros::journal::Journalctl;
use podpot::state::{AppState, CAPACIDAD_DE_EVENTOS};
use podpot::systemd::dbus::DbusSystemdClient;
#[cfg(debug_assertions)]
use podpot::systemd::fake::FakeSystemd;
use podpot::systemd::{SystemdClient, SystemdError, UnitWatcher};
use podpot::trabajos::RegistroTrabajos;
use podpot::{fanout, periodica, server, vigilancia};

#[tokio::main]
async fn main() -> ExitCode {
    // `.env` es una comodidad de desarrollo: si no está, no pasa nada.
    let _ = dotenvy::dotenv();

    // 1. Configuración. Un fallo no arranca el proceso, y el mensaje nombra la
    //    variable que falta y nunca su valor. Sale por `stderr` porque el registro
    //    todavía no está en pie.
    let mut config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("podpot no puede arrancar: {error}");
            return ExitCode::FAILURE;
        }
    };

    // 2. Registro, con el filtro de la configuración.
    init_tracing(&config.log_filter);

    // 3. El panel, contra el disco: definido **y** existente, o nada. Va después
    //    de levantar el registro para que el aviso de un `PODPOT_STATIC_DIR` que
    //    no existe llegue a alguien; un panel ausente no impide el arranque.
    config.confirmar_panel();

    // La identidad propia automática nace aquí: el id del
    // contenedor propio sale de containerenv o del cgroup y
    // cada foto lo cruza con el inventario. Sin id no se
    // adivina; lo declarado sigue mandando si está.
    config.contenedor_propio_id = despliegue::id_contenedor_propio();

    tracing::info!(config = %config.describe(), "configuración efectiva al arrancar");

    tracing::info!(
        systemd = %config.systemd_backend,
        "sin base de datos: el estado sale de archivos, systemd y Podman"
    );

    // 4. El cliente de systemd. La elección se toma aquí y en ningún otro sitio:
    //    el estado se queda con el objeto que se le dé, así que ninguna ruta tiene
    //    que saber si por debajo hay bus o doble. El mismo objeto se entrega como
    //    **dos** trazos: el listado que contesta preguntas y el vigilante que avisa
    //    de los cambios de unidad. Los trabajos de acción viven en su registro en
    //    memoria, que nace vacío en cada arranque.
    let (systemd, vigilante) = match cliente_de_systemd(config.systemd_backend).await {
        Ok(par) => par,
        Err(error) => {
            eprintln!("podpot no puede arrancar: {error}");
            return ExitCode::FAILURE;
        }
    };

    // 5. El hub de logs por tarjeta sobre journald. No se comprueba
    //    que el binario o los directorios existan —un journal sin
    //    montar no impide arrancar, y el flujo lo dice degradado con
    //    el montaje que falta—, así que aquí no hay rama de error.
    let registros = Arc::new(HubDeRegistros::new(Arc::new(Journalctl::new(
        config.journalctl.clone(),
        config.journal_dirs.clone(),
    ))));
    // El inventario usa el socket de Podman:
    // son dos puertos con ciclos de vida distintos —stream frente a
    // foto— y un socket ausente degrada la capa, no el arranque.
    let inventario = Arc::new(PodmanInventario::new(config.podman_socket.clone()));
    // El borrador de objeto real comparte socket pero no puerto con
    // el inventario: borrar volumen, red o imagen es la única
    // mutación contra Podman y vive separada de la foto de lectura.
    let borrado_podman = Arc::new(PodmanBorrado::new(config.podman_socket.clone()));
    // El descargador de registro comparte socket pero no puerto con
    // el inventario ni con el borrador: Update descarga por aquí,
    // sin heredar el AuthFile= del Quadlet.
    let descarga_podman = Arc::new(PodmanDescarga::new(config.podman_socket.clone()));
    // El reetiquetador comparte socket pero no puerto: la vuelta
    // atrás manual pone la referencia declarada sobre la imagen
    // anterior por aquí, sin editar el Quadlet.
    let reetiquetado_podman = Arc::new(PodmanReetiquetado::new(config.podman_socket.clone()));
    // El inspector acotado comparte socket pero no puerto: solo
    // la vigilancia lo llama, y solo dentro de ventana.
    let inspector_podman = Arc::new(PodmanInspeccion::new(config.podman_socket.clone()));
    // El medidor de consumo comparte socket pero no puerto: el
    // colector lo despierta solo si alguien mira el canal y
    // duerme sin suscriptores, sin peticiones que nadie verá.
    let medidor_podman = Arc::new(PodmanMedicion::new(config.podman_socket.clone()));
    // La terminal comparte socket pero no puerto: entrar
    // en un contenedor es la capacidad más delicada y
    // vive separada, tras la cerradura y la
    // reautenticación de su ruta.
    let terminal_podman = Arc::new(PodmanTerminal::new(config.podman_socket.clone()));
    // El generador que valida al guardar: la ruta declarada o la
    // búsqueda de rutas conocidas, siempre el del anfitrión
    // montado y nunca uno empaquetado. Al arrancar se le pide
    // la versión sin efectos y el volcado dice cuál responde
    // y con qué versión. Sin generador alcanzable no hay rama
    // de error de arranque —abrir y leer sigue funcionando—:
    // guardar se bloquea con el motivo y el montaje exacto.
    let generador = GeneradorQuadlet::new(
        config.quadlet_generator.clone(),
        config.home_dir.clone(),
        config.runtime_dir.clone(),
    );
    generador.detectar().await;
    {
        let estado = generador.estado();
        tracing::info!(
            generador = estado.path.as_deref().unwrap_or("sin-generador"),
            origen = %estado.source,
            version = estado.version.as_deref().unwrap_or("desconocida"),
            alcanzable = estado.available,
            mensaje = estado.message.as_deref().unwrap_or(""),
            "generador Quadlet al arrancar"
        );
    }
    let generador = Arc::new(generador);

    // 6. Los canales del canal en vivo. Sus extremos «de escritura» se quedan
    //    aquí: el de avisos lo comparte el estado —el fan-out publica por él—
    //    y el del cierre lo dispara la señal de terminación.
    let (avisos_modelo, _) = broadcast::channel(CAPACIDAD_DE_EVENTOS);
    let (disparador, apagado) = watch::channel(false);

    // 7. Escucha y apagado: el estado se compone con las piezas ya resueltas.
    let estado = AppState::new(
        config,
        systemd,
        Arc::new(RegistroTrabajos::new()),
        registros,
        inventario,
        borrado_podman,
        descarga_podman,
        reetiquetado_podman,
        inspector_podman,
        medidor_podman,
        terminal_podman,
        generador,
        avisos_modelo,
        apagado,
    );
    let direccion = estado.bind_address();

    let listener = match tokio::net::TcpListener::bind(direccion).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("podpot no puede arrancar: no se puede escuchar en {direccion}: {error}");
            return ExitCode::FAILURE;
        }
    };

    tracing::info!(%direccion, "escuchando");

    // 8. El fan-out: consume los avisos del vigilante, recalcula la instantánea y
    //    la publica en el canal que lee el stream. Se arranca antes de escuchar
    //    para que ningún cambio entre el arranque y la primera petición se pierda.
    let fanout = fanout::arrancar(estado.clone(), vigilante.as_ref());

    // La comprobación periódica duerme hasta su hora y
    // despierta con Ajustes; se apaga con el mismo canal.
    let periodica = periodica::arrancar(estado.clone());

    // La vigilancia de vuelta automática duerme sin ventana y
    // se despierta con avisos, armados y su temporizador acotado.
    let vigilancia = vigilancia::arrancar(estado.clone());

    // 9. El cierre: la señal de terminación apaga el canal y con él los flujos SSE
    //     y el fan-out, **antes** de que el apagado ordenado espere a las conexiones
    //     en curso —si no, un stream perpetuo lo colgaría—.
    let cierre = async move {
        server::shutdown_signal().await;
        // Sin receptores el envío falla, y no es un error: nadie mira.
        let _ = disparador.send(true);
    };

    let resultado = server::serve(estado, listener, cierre).await;

    // El fan-out mira el mismo canal de cierre, así que termina solo; se espera
    // para no dejar una tarea a la espalda.
    let _ = fanout.await;
    let _ = periodica.await;
    let _ = vigilancia.await;

    match resultado {
        Ok(()) => {
            tracing::info!("apagado ordenado: el proceso termina");
            ExitCode::SUCCESS
        }
        Err(error) => {
            // El registro puede estar apagado (`RUST_LOG=off`), así que el fallo
            // fatal también sale por `stderr`.
            eprintln!("el servidor se detuvo con error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// El cliente de systemd que pide la configuración, con sus **dos** trazos.
///
/// El doble de desarrollo no conecta con nada —sus unidades son de muestra— y el
/// modo de verdad es el bus de **usuario**: si no hay bus, el proceso no arranca,
/// porque un panel que enseñara el doble creyendo que enseña la máquina sería
/// peor que un panel que no arranca.
///
/// Devuelve el mismo objeto dos veces con dos formas distintas —el listado que
/// contesta preguntas y el vigilante que avisa de los cambios de unidad— porque
/// tienen que ser el **mismo** objeto: con dos distintos, un aviso no tendría
/// nada que ver con lo que se lista.
async fn cliente_de_systemd(
    backend: SystemdBackend,
) -> Result<(Arc<dyn SystemdClient>, Arc<dyn UnitWatcher>), SystemdError> {
    match backend {
        // En release la configuración ya rechazó `fake` al arrancar y el
        // módulo ni compila: este brazo solo existe en debug, que es donde
        // el doble tiene sentido.
        #[cfg(debug_assertions)]
        SystemdBackend::Fake => {
            let doble = Arc::new(FakeSystemd::demo());
            let cliente: Arc<dyn SystemdClient> = doble.clone();
            let vigilante: Arc<dyn UnitWatcher> = doble;

            Ok((cliente, vigilante))
        }
        #[cfg(not(debug_assertions))]
        SystemdBackend::Fake => Err(SystemdError::Transport {
            causa: Box::new(std::io::Error::other(
                "el backend fake no existe en release",
            )),
        }),
        SystemdBackend::Dbus => {
            let real = Arc::new(DbusSystemdClient::connect_user().await?);
            let cliente: Arc<dyn SystemdClient> = real.clone();
            let vigilante: Arc<dyn UnitWatcher> = real;

            Ok((cliente, vigilante))
        }
    }
}

/// Inicializa el registro con el filtro ya resuelto por la configuración.
///
/// El filtro entra por parámetro en vez de volver a leer el entorno: el
/// `EnvFilter` que se aplica y el que se vuelca en el arranque tienen que ser el
/// mismo, o el volcado miente.
fn init_tracing(filtro: &str) {
    let filter = match tracing_subscriber::EnvFilter::try_new(filtro) {
        Ok(filter) => filter,
        Err(error) => {
            eprintln!(
                "el filtro de registro {filtro:?} no es válido: {error}; se usa {DEFAULT_LOG_FILTER}"
            );
            tracing_subscriber::EnvFilter::new(DEFAULT_LOG_FILTER)
        }
    };

    if let Err(error) = tracing_subscriber::fmt().with_env_filter(filter).try_init() {
        eprintln!("no se pudo inicializar el registro: {error}");
    }
}

//! El doble de journald: líneas fabricadas sin journal real.
//!
//! Entrega la cola inicial a cada lector nuevo —respetando el cursor
//! de reanudación—, lo que se emita a los lectores vivos, o un
//! degradado dicho. Cuenta lectores abiertos y cerrados para probar
//! el apagado sin suscriptores esperando por condición.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use tokio::sync::mpsc;

use super::{EstadoDeJournal, EventoDeLector, FuenteJournal, LineaCruda, UnidadDeTarjeta};

/// Una fuente de journal que no habla con nadie.
#[derive(Debug)]
pub struct FakeJournal {
    iniciales: Mutex<Vec<LineaCruda>>,
    degradado: Option<(String, Option<String>)>,
    lectores: Mutex<Vec<mpsc::Sender<EventoDeLector>>>,
    abiertos: AtomicUsize,
    cerrados: Arc<AtomicUsize>,
}

impl Default for FakeJournal {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeJournal {
    /// Un doble sin cola inicial.
    pub fn new() -> Self {
        Self::con([])
    }

    /// Un doble con la cola inicial que se le dé.
    pub fn con(iniciales: impl IntoIterator<Item = LineaCruda>) -> Self {
        Self {
            iniciales: Mutex::new(iniciales.into_iter().collect()),
            degradado: None,
            lectores: Mutex::new(Vec::new()),
            abiertos: AtomicUsize::new(0),
            cerrados: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Un doble que se declara degradado, como un journal sin montar.
    pub fn degradado(reason: impl Into<String>, missing_mount: Option<String>) -> Self {
        Self {
            iniciales: Mutex::new(Vec::new()),
            degradado: Some((reason.into(), missing_mount)),
            lectores: Mutex::new(Vec::new()),
            abiertos: AtomicUsize::new(0),
            cerrados: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Emite una línea a los lectores vivos y la guarda en la cola:
    /// un lector que arranque después también la ve, como journald.
    pub fn emitir(&self, linea: LineaCruda) {
        self.iniciales
            .lock()
            .expect("cola del doble")
            .push(linea.clone());
        let mut lectores = self.lectores.lock().expect("lectores del doble");
        lectores.retain(|lector| {
            lector
                .try_send(EventoDeLector::Linea(linea.clone()))
                .is_ok()
        });
    }

    /// Cuántos lectores se han abierto.
    pub fn lectores_abiertos(&self) -> usize {
        self.abiertos.load(Ordering::SeqCst)
    }

    /// Cuántos lectores se han cerrado al soltarse su receptor.
    pub fn lectores_cerrados(&self) -> usize {
        self.cerrados.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl FuenteJournal for FakeJournal {
    async fn seguir(
        &self,
        _unidades: &[UnidadDeTarjeta],
        _cola: usize,
        cursor: Option<&str>,
    ) -> mpsc::Receiver<EventoDeLector> {
        self.abiertos.fetch_add(1, Ordering::SeqCst);
        let (emisor, receptor) = mpsc::channel(512);
        if let Some((reason, missing_mount)) = &self.degradado {
            let _ = emisor.try_send(EventoDeLector::Degradado {
                reason: reason.clone(),
                missing_mount: missing_mount.clone(),
            });
            return receptor;
        }
        // La cola respeta el cursor: tras él, solo lo posterior.
        let mut tras_cursor = cursor.is_none();
        for linea in &*self.iniciales.lock().expect("cola del doble") {
            if !tras_cursor {
                if linea.cursor.as_deref() == cursor {
                    tras_cursor = true;
                }
                continue;
            }
            let _ = emisor.try_send(EventoDeLector::Linea(linea.clone()));
        }
        self.lectores
            .lock()
            .expect("lectores del doble")
            .push(emisor.clone());
        // El cierre se cuenta cuando el receptor se suelta: una tarea
        // vigía espera a que el canal se cierre por el otro lado.
        let cerrados = Arc::clone(&self.cerrados);
        tokio::spawn(async move {
            emisor.closed().await;
            cerrados.fetch_add(1, Ordering::SeqCst);
        });
        receptor
    }

    async fn cola_de_unidad(
        &self,
        unidad: &str,
        lineas: usize,
    ) -> Result<Vec<LineaCruda>, EstadoDeJournal> {
        if let Some((reason, missing_mount)) = &self.degradado {
            return Err(EstadoDeJournal::degradado(
                reason.clone(),
                missing_mount.clone(),
            ));
        }
        let de_la_unidad: Vec<LineaCruda> = self
            .iniciales
            .lock()
            .expect("cola del doble")
            .iter()
            .filter(|linea| linea.unit.as_deref() == Some(unidad))
            .cloned()
            .collect();
        let desde = de_la_unidad.len().saturating_sub(lineas);
        Ok(de_la_unidad[desde..].to_vec())
    }
}

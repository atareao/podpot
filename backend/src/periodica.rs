//! La comprobación periódica que duerme hasta su hora.
//!
//! Una sola tarea calcula la próxima hora debida desde
//! Ajustes y la última comprobación persistida, duerme
//! hasta ella sin sondeo corto y despierta si cambian
//! Ajustes, si se anota una comprobación o al apagarse.
//! Vencida con podpot caído se recupera una sola vez tras
//! espera corta con dispersión, no una ráfaga por periodo
//! perdido. La coordinación con el temporizador nativo
//! la decide el trabajo al ejecutar, con la hora debida
//! que esta tarea le pasa.
//!
//! Zona horaria sin caja nueva: `TZ` si nombra una zona
//! del sistema o `/etc/localtime` como archivo TZif, con
//! cálculo civil propio. Sin zona legible, UTC dicho.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::ajustes::{Ajustes, FrecuenciaComprobacion};
use crate::comprobacion::{ahora_ms, vista_anotada};
use crate::state::AppState;

/// Una zona horaria leída del sistema: transiciones y
/// desplazamientos, sin nombre inventado.
#[derive(Debug, Clone)]
pub struct ZonaHoraria {
    nombre: String,
    /// Desplazamiento antes de la primera transición.
    inicial: i64,
    /// `(instante UTC en segundos, desplazamiento nuevo)`.
    transiciones: Vec<(i64, i64)>,
    /// Todos los desplazamientos posibles.
    desplazamientos: Vec<i64>,
}

impl ZonaHoraria {
    /// UTC, cuando no hay zona del sistema legible.
    pub fn utc() -> Self {
        Self {
            nombre: "UTC".to_owned(),
            inicial: 0,
            transiciones: Vec::new(),
            desplazamientos: vec![0],
        }
    }

    /// Zona de desplazamiento fijo, para pruebas.
    pub fn fija(nombre: &str, desplazamiento_segundos: i64) -> Self {
        Self {
            nombre: nombre.to_owned(),
            inicial: desplazamiento_segundos,
            transiciones: Vec::new(),
            desplazamientos: vec![desplazamiento_segundos],
        }
    }

    /// Zona con transiciones dadas, para pruebas de
    /// cambio de hora con reloj de mentira.
    pub fn con_transiciones(nombre: &str, inicial: i64, transiciones: Vec<(i64, i64)>) -> Self {
        let mut desplazamientos = vec![inicial];
        for (_, desplazamiento) in &transiciones {
            if !desplazamientos.contains(desplazamiento) {
                desplazamientos.push(*desplazamiento);
            }
        }
        Self {
            nombre: nombre.to_owned(),
            inicial,
            transiciones,
            desplazamientos,
        }
    }

    /// La zona del sistema: `TZ`, `/etc/timezone` o
    /// `/etc/localtime`, en ese orden; UTC si nada lee.
    pub fn del_sistema() -> Self {
        if let Ok(tz) = std::env::var("TZ") {
            let nombre = tz.trim().trim_start_matches(':');
            if !nombre.is_empty()
                && let Some(zona) = Self::desde_nombre(nombre)
            {
                return zona;
            }
        }
        if let Ok(nombre) = std::fs::read_to_string("/etc/timezone") {
            let nombre = nombre.trim();
            if !nombre.is_empty()
                && let Some(zona) = Self::desde_nombre(nombre)
            {
                return zona;
            }
        }
        if let Ok(destino) = std::fs::read_link("/etc/localtime") {
            let texto = destino.to_string_lossy().replace('\\', "/");
            if let Some(posicion) = texto.find("zoneinfo/") {
                let nombre = &texto[posicion + "zoneinfo/".len()..];
                if let Some(zona) = Self::desde_nombre(nombre) {
                    return zona;
                }
            }
        }
        if let Ok(bytes) = std::fs::read("/etc/localtime")
            && let Some(zona) = Self::desde_tzif("hora del sistema", &bytes)
        {
            return zona;
        }
        Self::utc()
    }

    fn desde_nombre(nombre: &str) -> Option<Self> {
        if nombre.contains("..") {
            return None;
        }
        for base in ["/usr/share/zoneinfo", "/usr/share/lib/zoneinfo"] {
            let ruta: PathBuf = Path::new(base).join(nombre);
            if let Ok(bytes) = std::fs::read(&ruta) {
                return Self::desde_tzif(nombre, &bytes);
            }
        }
        None
    }

    /// Parsea un archivo TZif versión 1 a 4.
    pub fn desde_tzif(nombre: &str, bytes: &[u8]) -> Option<Self> {
        fn u32be(bytes: &[u8], posicion: usize) -> Option<u32> {
            let tramo = bytes.get(posicion..posicion + 4)?;
            Some(u32::from_be_bytes(tramo.try_into().ok()?))
        }
        fn cabecera(bytes: &[u8], inicio: usize) -> Option<(u8, [usize; 6])> {
            if bytes.get(inicio..inicio + 4)? != b"TZif" {
                return None;
            }
            let version = *bytes.get(inicio + 4)?;
            let mut conteos = [0usize; 6];
            for (indice, conteo) in conteos.iter_mut().enumerate() {
                *conteo = u32be(bytes, inicio + 20 + indice * 4)? as usize;
            }
            Some((version, conteos))
        }
        fn tamano_v1(conteos: [usize; 6]) -> usize {
            let [isut, isstd, leap, time, tipos, chars] = conteos;
            44 + time * 4 + time + tipos * 6 + chars + leap * 8 + isstd + isut
        }
        let (version, conteos) = cabecera(bytes, 0)?;
        let (inicio, conteos, ancho) = if version == 0 || version == b'1' {
            (44, conteos, 4)
        } else {
            let segundo = tamano_v1(conteos);
            let (_, conteos2) = cabecera(bytes, segundo)?;
            (segundo + 44, conteos2, 8)
        };
        let [_, _, _, timecnt, typecnt, _] = conteos;
        if typecnt == 0 {
            return None;
        }
        let mut posicion = inicio;
        let mut instantes = Vec::with_capacity(timecnt);
        for _ in 0..timecnt {
            let instante = if ancho == 8 {
                let tramo = bytes.get(posicion..posicion + 8)?;
                i64::from_be_bytes(tramo.try_into().ok()?)
            } else {
                let tramo = bytes.get(posicion..posicion + 4)?;
                i64::from(i32::from_be_bytes(tramo.try_into().ok()?))
            };
            instantes.push(instante);
            posicion += ancho;
        }
        let indices: Vec<usize> = bytes
            .get(posicion..posicion + timecnt)?
            .iter()
            .map(|indice| *indice as usize)
            .collect();
        posicion += timecnt;
        let mut tipos: Vec<(i64, bool)> = Vec::with_capacity(typecnt);
        for _ in 0..typecnt {
            let tramo = bytes.get(posicion..posicion + 4)?;
            let desplazamiento = i64::from(i32::from_be_bytes(tramo.try_into().ok()?));
            let es_verano = *bytes.get(posicion + 4)? != 0;
            tipos.push((desplazamiento, es_verano));
            posicion += 6;
        }
        let inicial = tipos
            .iter()
            .find(|(_, es_verano)| !es_verano)
            .map(|(desplazamiento, _)| *desplazamiento)
            .unwrap_or(tipos[0].0);
        let mut transiciones = Vec::with_capacity(timecnt);
        for (instante, indice) in instantes.into_iter().zip(indices) {
            let desplazamiento = tipos.get(indice)?.0;
            transiciones.push((instante, desplazamiento));
        }
        transiciones.sort_by_key(|(instante, _)| *instante);
        let mut desplazamientos: Vec<i64> = Vec::new();
        for (desplazamiento, _) in &tipos {
            if !desplazamientos.contains(desplazamiento) {
                desplazamientos.push(*desplazamiento);
            }
        }
        Some(Self {
            nombre: nombre.to_owned(),
            inicial,
            transiciones,
            desplazamientos,
        })
    }

    /// El nombre enseñado en la página.
    pub fn nombre(&self) -> &str {
        &self.nombre
    }

    /// Desplazamiento vigente en un instante UTC.
    pub fn desplazamiento_en(&self, utc_segundos: i64) -> i64 {
        let mut desplazamiento = self.inicial;
        for (instante, nuevo) in &self.transiciones {
            if utc_segundos >= *instante {
                desplazamiento = *nuevo;
            } else {
                break;
            }
        }
        desplazamiento
    }

    /// Fecha y hora local de un instante en milisegundos:
    /// días desde la época civil y segundos del día.
    fn local(&self, ms: i64) -> (i64, i64) {
        let segundos = ms.div_euclid(1000) + self.desplazamiento_en(ms.div_euclid(1000));
        (segundos.div_euclid(86_400), segundos.rem_euclid(86_400))
    }

    /// Instante UTC de una hora local de un día civil.
    ///
    /// Inexistente por salto: el instante del salto, la
    /// primera hora válida siguiente. Repetida: su
    /// segunda aparición, para no duplicar.
    fn instante_local(&self, dias: i64, segundos_del_dia: i64) -> i64 {
        let pared = dias * 86_400 + segundos_del_dia;
        let mut candidatos: Vec<i64> = self
            .desplazamientos
            .iter()
            .map(|desplazamiento| pared - desplazamiento)
            .filter(|candidato| self.desplazamiento_en(*candidato) == pared - candidato)
            .collect();
        candidatos.sort_unstable();
        candidatos.dedup();
        match candidatos.len() {
            1 => candidatos[0] * 1000,
            2.. => candidatos[1] * 1000,
            _ => {
                for (instante, nuevo) in &self.transiciones {
                    let antes = self.desplazamiento_en(instante - 1);
                    let local_antes = instante - 1 + antes;
                    let local_despues = instante + nuevo;
                    if local_antes < pared && pared < local_despues {
                        return instante * 1000;
                    }
                }
                (pared - self.inicial) * 1000
            }
        }
    }
}

/// Días civiles desde la época para una fecha gregoriana.
#[cfg(test)]
fn dias_desde_civil(anio: i64, mes: i64, dia: i64) -> i64 {
    let anio = if mes <= 2 { anio - 1 } else { anio };
    let era = anio.div_euclid(400);
    let anio_en_era = anio - era * 400;
    let mes_ajustado = if mes > 2 { mes - 3 } else { mes + 9 };
    let dia_del_anio = (153 * mes_ajustado + 2) / 5 + dia - 1;
    let dia_de_era = anio_en_era * 365 + anio_en_era / 4 - anio_en_era / 100 + dia_del_anio;
    era * 146_097 + dia_de_era - 719_468
}

/// Día de la semana de un día civil: 0 lunes, 6 domingo.
/// La época, 1970-01-01, fue jueves.
fn dia_semana(dias: i64) -> i64 {
    (dias + 3).rem_euclid(7)
}

fn segundos_de_hora(hora: &str) -> Option<i64> {
    let (hh, mm) = hora.split_once(':')?;
    let hh: i64 = hh.parse().ok()?;
    let mm: i64 = mm.parse().ok()?;
    if (0..24).contains(&hh) && (0..60).contains(&mm) {
        Some(hh * 3600 + mm * 60)
    } else {
        None
    }
}

/// La próxima hora debida según Ajustes y la última
/// comprobación persistida. Puede venir vencida: eso es
/// la recuperación, y quien llama la distingue.
pub fn proxima_debida(
    ajustes: &Ajustes,
    ultima_ms: Option<i64>,
    ahora_ms: i64,
    zona: &ZonaHoraria,
) -> Option<i64> {
    let intervalo = match ajustes.check_frequency {
        FrecuenciaComprobacion::Off => return None,
        FrecuenciaComprobacion::Hourly => Some(3_600_000i64),
        FrecuenciaComprobacion::Every6Hours => Some(6 * 3_600_000i64),
        FrecuenciaComprobacion::Daily | FrecuenciaComprobacion::Weekly => None,
    };
    if let Some(intervalo) = intervalo {
        let base = ultima_ms.unwrap_or(ahora_ms);
        return Some(base + intervalo);
    }
    let segundos = segundos_de_hora(&ajustes.check_time).unwrap_or(4 * 3600);
    let base = ultima_ms.unwrap_or(ahora_ms);
    let (dias_base, _) = zona.local(base);
    let semanal = ajustes.check_frequency == FrecuenciaComprobacion::Weekly;
    for suma in 0..9 {
        let dias = dias_base + suma;
        if semanal && dia_semana(dias) != 0 {
            continue;
        }
        let candidato = zona.instante_local(dias, segundos);
        if candidato > base {
            return Some(candidato);
        }
    }
    None
}

/// Si dos instantes caen en la misma noche local, ventana
/// de 18:00 a 12:00: es la coordinación con el nativo.
pub fn misma_noche(a_ms: i64, b_ms: i64, zona: &ZonaHoraria) -> bool {
    fn noche(ms: i64, zona: &ZonaHoraria) -> Option<i64> {
        let (dias, segundos) = zona.local(ms);
        let hora = segundos / 3600;
        if hora >= 18 {
            Some(dias)
        } else if hora < 12 {
            Some(dias - 1)
        } else {
            None
        }
    }
    match (noche(a_ms, zona), noche(b_ms, zona)) {
        (Some(una), Some(otra)) => una == otra,
        _ => false,
    }
}

/// Espera corta con dispersión antes de recuperar una
/// vencida al arrancar: entre 5 y 30 segundos según la
/// semilla del proceso, determinista y testeable.
pub fn espera_recuperacion(semilla: u64) -> Duration {
    Duration::from_millis(5_000 + semilla % 25_001)
}

/// El planificador vivo: próxima debida enseñable y zona.
pub struct Planificador {
    proxima: watch::Sender<Option<i64>>,
    zona: RwLock<ZonaHoraria>,
}

impl fmt::Debug for Planificador {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Planificador")
            .field("zona", &self.zona().nombre().to_owned())
            .field("proxima", &self.proxima())
            .finish()
    }
}

impl Default for Planificador {
    fn default() -> Self {
        Self::new()
    }
}

impl Planificador {
    /// Nace con la zona del sistema y sin próxima aún:
    /// la tarea la calcula al arrancar el binario.
    pub fn new() -> Self {
        let (proxima, _) = watch::channel(None);
        Self {
            proxima,
            zona: RwLock::new(ZonaHoraria::del_sistema()),
        }
    }

    /// Con zona dada, para pruebas.
    pub fn con_zona(zona: ZonaHoraria) -> Self {
        let (proxima, _) = watch::channel(None);
        Self {
            proxima,
            zona: RwLock::new(zona),
        }
    }

    /// La próxima debida calculada, si está armada.
    pub fn proxima(&self) -> Option<i64> {
        *self.proxima.borrow()
    }

    /// La zona aplicada, para enseñarla.
    pub fn zona(&self) -> ZonaHoraria {
        self.zona.read().expect("zona").clone()
    }

    /// Fija la zona: la puerta de las pruebas con reloj
    /// de mentira, sin depender de la máquina que compila.
    #[cfg(test)]
    pub fn fijar_zona(&self, zona: ZonaHoraria) {
        *self.zona.write().expect("zona") = zona;
    }

    fn fijar_proxima(&self, proxima: Option<i64>) {
        let _ = self.proxima.send(proxima);
    }
}

/// Arranca la tarea periódica. Solo la llama el binario:
/// componer el estado en pruebas no programa nada.
pub fn arrancar(estado: AppState) -> JoinHandle<()> {
    tokio::spawn(ejecutar(estado))
}

async fn ejecutar(estado: AppState) {
    let mut cambios_ajustes = estado.ajustes.suscribir_cambios();
    let mut cambios_estado = estado.estado_actualizaciones.suscribir_cambios();
    let mut apagado = estado.apagado.clone();
    let mut primer_vuelta = true;
    // Último intento de este proceso: si anotar falla, la
    // siguiente sale de aquí y no hay ráfaga de reintentos.
    let mut ultimo_intento: Option<i64> = None;

    enum Despertar {
        Cierre,
        Recalcular,
        Hora,
    }

    loop {
        let ajustes = estado.ajustes.actuales();
        let ultima_persistida = vista_anotada(&estado.estado_actualizaciones)
            .last_check
            .map(|ultima| ultima.checked_at_ms);
        let base = match (ultima_persistida, ultimo_intento) {
            (Some(persistida), Some(intento)) => Some(persistida.max(intento)),
            (persistida, intento) => persistida.or(intento),
        };
        let ahora = ahora_ms();
        let debida = proxima_debida(&ajustes, base, ahora, &estado.periodica.zona());
        estado.periodica.fijar_proxima(debida);

        let despertar = match debida {
            None => {
                tokio::select! {
                    biased;
                    cierre = apagado.wait_for(|apagado| *apagado) => {
                        let _ = cierre;
                        Despertar::Cierre
                    }
                    cambio = cambios_ajustes.changed() => {
                        let _ = cambio;
                        Despertar::Recalcular
                    }
                    cambio = cambios_estado.changed() => {
                        let _ = cambio;
                        Despertar::Recalcular
                    }
                }
            }
            Some(debida) if debida > ahora => {
                let espera = Duration::from_millis((debida - ahora) as u64);
                tokio::select! {
                    biased;
                    cierre = apagado.wait_for(|apagado| *apagado) => {
                        let _ = cierre;
                        Despertar::Cierre
                    }
                    cambio = cambios_ajustes.changed() => {
                        let _ = cambio;
                        Despertar::Recalcular
                    }
                    cambio = cambios_estado.changed() => {
                        let _ = cambio;
                        Despertar::Recalcular
                    }
                    () = tokio::time::sleep(espera) => Despertar::Hora,
                }
            }
            Some(_) => Despertar::Hora,
        };

        match despertar {
            Despertar::Cierre => return,
            Despertar::Recalcular => {
                primer_vuelta = false;
                continue;
            }
            Despertar::Hora => {}
        }

        let Some(debida) = debida else {
            continue;
        };
        // Recuperación al arrancar: espera corta con
        // dispersión, interrumpible por Ajustes o cierre.
        if primer_vuelta && debida <= ahora {
            let semilla = u64::from(std::process::id()) ^ (ahora as u64);
            tokio::select! {
                biased;
                cierre = apagado.wait_for(|apagado| *apagado) => {
                    let _ = cierre;
                    return;
                }
                cambio = cambios_ajustes.changed() => {
                    let _ = cambio;
                    primer_vuelta = false;
                    continue;
                }
                () = tokio::time::sleep(espera_recuperacion(semilla)) => {}
            }
        }
        primer_vuelta = false;
        ultimo_intento = Some(ahora_ms());
        let trabajo = crate::api::comprobacion::lanzar_periodica(&estado, debida).await;
        // Esperar a que termine antes de recalcular: la
        // siguiente sale de la anotada, no de la debida.
        let mut cambios = estado.trabajos.observar();
        loop {
            if estado
                .trabajos
                .obtener(&trabajo.id)
                .is_none_or(|actual| actual.state.terminado())
            {
                break;
            }
            tokio::select! {
                biased;
                cierre = apagado.wait_for(|apagado| *apagado) => {
                    let _ = cierre;
                    return;
                }
                cambio = cambios.recv() => {
                    if cambio.is_err() {
                        break;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ajustes(frecuencia: FrecuenciaComprobacion, hora: &str) -> Ajustes {
        Ajustes {
            check_frequency: frecuencia,
            check_time: hora.to_owned(),
            ..Ajustes::default()
        }
    }

    fn ms(anio: i64, mes: i64, dia: i64, hora: i64, minuto: i64) -> i64 {
        (dias_desde_civil(anio, mes, dia) * 86_400 + hora * 3600 + minuto * 60) * 1000
    }

    #[test]
    fn diaria_vencida_con_podpot_caido_es_recuperacion_unica() {
        let zona = ZonaHoraria::fija("fija", 3600);
        let ajustes = ajustes(FrecuenciaComprobacion::Daily, "04:00");
        // Última el lunes 03:00 local, ahora miércoles:
        // debida el lunes 04:00 local, vencida una vez.
        let ultima = ms(2026, 12, 28, 2, 0);
        let ahora = ms(2026, 12, 30, 12, 0);
        let debida = proxima_debida(&ajustes, Some(ultima), ahora, &zona).expect("debida");
        assert_eq!(debida, ms(2026, 12, 28, 3, 0));
        assert!(debida <= ahora, "vencida: recuperación, no ráfaga");
        // Tras recuperar y anotar ahora, la siguiente es
        // mañana a las 04:00 local, no cada día perdido.
        let siguiente = proxima_debida(&ajustes, Some(ahora), ahora, &zona).expect("siguiente");
        assert_eq!(siguiente, ms(2026, 12, 31, 3, 0));
    }

    #[test]
    fn sin_ultima_la_primera_es_futura_y_semanal_es_lunes() {
        let zona = ZonaHoraria::utc();
        let diaria = ajustes(FrecuenciaComprobacion::Daily, "04:00");
        let ahora = ms(2026, 12, 30, 12, 0);
        assert_eq!(
            proxima_debida(&diaria, None, ahora, &zona),
            Some(ms(2026, 12, 31, 4, 0))
        );
        let semanal = ajustes(FrecuenciaComprobacion::Weekly, "04:00");
        // 2026-12-30 es miércoles; el lunes es 2027-01-04.
        assert_eq!(
            proxima_debida(&semanal, None, ahora, &zona),
            Some(ms(2027, 1, 4, 4, 0))
        );
        let cada_hora = ajustes(FrecuenciaComprobacion::Hourly, "04:00");
        assert_eq!(
            proxima_debida(&cada_hora, Some(ahora), ahora, &zona),
            Some(ahora + 3_600_000)
        );
        let apagada = ajustes(FrecuenciaComprobacion::Off, "04:00");
        assert_eq!(proxima_debida(&apagada, Some(ahora), ahora, &zona), None);
    }

    #[test]
    fn cambio_de_hora_inexistente_y_repetida() {
        // Salto de primavera: 2026-03-29 02:00 local pasa
        // a 03:00; caída: 2026-10-25 03:00 vuelve a 02:00.
        let primavera = ms(2026, 3, 29, 1, 0) / 1000;
        let otono = ms(2026, 10, 25, 1, 0) / 1000;
        let zona =
            ZonaHoraria::con_transiciones("prueba", 3600, vec![(primavera, 7200), (otono, 3600)]);
        let ajustes = ajustes(FrecuenciaComprobacion::Daily, "02:30");
        let antes = ms(2026, 3, 28, 12, 0);
        assert_eq!(
            proxima_debida(&ajustes, Some(antes), antes, &zona),
            Some(ms(2026, 3, 29, 1, 0)),
            "inexistente: primera hora válida siguiente, el salto"
        );
        let antes = ms(2026, 10, 24, 12, 0);
        assert_eq!(
            proxima_debida(&ajustes, Some(antes), antes, &zona),
            Some(ms(2026, 10, 25, 1, 30)),
            "repetida: segunda aparición de las 02:30"
        );
    }

    #[test]
    fn misma_noche_coordina_y_el_dia_no() {
        let zona = ZonaHoraria::utc();
        assert!(misma_noche(
            ms(2026, 12, 30, 4, 0),
            ms(2026, 12, 30, 0, 30),
            &zona
        ));
        assert!(misma_noche(
            ms(2026, 12, 30, 23, 0),
            ms(2026, 12, 31, 1, 0),
            &zona
        ));
        assert!(!misma_noche(
            ms(2026, 12, 30, 4, 0),
            ms(2026, 12, 31, 0, 30),
            &zona
        ));
        assert!(!misma_noche(
            ms(2026, 12, 30, 15, 0),
            ms(2026, 12, 30, 23, 0),
            &zona
        ));
    }

    #[test]
    fn espera_de_recuperacion_acotada() {
        for semilla in [0, 1, 42, u64::MAX] {
            let espera = espera_recuperacion(semilla);
            assert!(espera >= Duration::from_secs(5));
            assert!(espera <= Duration::from_secs(30));
        }
    }
}

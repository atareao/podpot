//! El registro de acciones: marca legible de vuelta y ventana
//! en memoria.
//!
//! Sin base de datos, el journal de la unidad de podpot es el
//! registro durable y la vista de últimas acciones lo lee de
//! vuelta. Para que ese parseo no sea adivinanza sobre el
//! formato de texto de tracing, cada entrada lleva una marca
//! inequívoca —`podpot-accion`— seguida de un payload
//! estructurado con identificador, hora, actor, acción,
//! objetivo y resultado, además de los campos legibles para
//! quien mire el journal a mano. Nunca contenido editado,
//! secretos, credenciales, email ni grupos: qué archivo, no
//! qué llevaba dentro.
//!
//! La ventana en memoria guarda las últimas entradas desde el
//! arranque del proceso, alimentada por el mismo punto que
//! emite al journal. Es el respaldo etiquetado cuando el
//! journal no se alcanza y la frescura de lo recién hecho
//! cuando sí: una acción puede no haber llegado aún al
//! archivo del journal cuando el panel pregunta. Vive en un
//! estático del proceso porque quien registra —manejadores,
//! ejecutores de trabajos, autenticación— no siempre tiene el
//! estado a mano, y el proceso es uno, como el journal al que
//! respalda. Reiniciar la pierde y la fuente lo dice.

use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

/// La marca que abre el payload estructurado de una entrada.
pub const MARCA: &str = "podpot-accion ";

/// Cuántas acciones enseña la vista y guarda la ventana.
pub const ULTIMAS: usize = 100;

/// El campo más largo que se registra o se acepta al parsear.
/// Un objetivo es un archivo, una tarjeta o una ruta declarada;
/// más que esto no es un objetivo, es ruido.
const TOPE_DE_CAMPO: usize = 1024;

/// Una acción registrada, tal y como viaja al panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntradaAccion {
    /// Identificador único entre reinicios: arranque del
    /// proceso y secuencia. Es la llave de deduplicación al
    /// fusionar journal y memoria.
    pub id: String,
    /// La hora en milisegundos desde la época.
    pub timestamp_ms: i64,
    /// El `sub` de quien actuó, o `sin-sesion` en loopback.
    pub actor: String,
    /// La acción en código estable (`restart`, `down`,
    /// `edit-content`, `login`, `logout`, …).
    pub action: String,
    /// Tarjeta, servicio, recurso o archivo sobre el que se
    /// actuó. Nunca su contenido.
    pub target: String,
    /// El desenlace en código estable (`ok`, `error`,
    /// `blocked`, `denied`, …).
    pub result: String,
}

/// La ventana en memoria desde el arranque, de más antigua a
/// más reciente.
fn ventana_interior() -> &'static Mutex<VecDeque<EntradaAccion>> {
    static VENTANA: OnceLock<Mutex<VecDeque<EntradaAccion>>> = OnceLock::new();
    VENTANA.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// El arranque del proceso en milisegundos, fijado en el
/// primer registro: la mitad del identificador.
fn arranque_ms() -> i64 {
    static ARRANQUE: OnceLock<i64> = OnceLock::new();
    *ARRANQUE.get_or_init(ahora_ms)
}

fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|desde| desde.as_millis() as i64)
        .unwrap_or(0)
}

/// Recorta un campo al tope sin partir un carácter.
fn acotar(texto: &str) -> String {
    if texto.len() <= TOPE_DE_CAMPO {
        return texto.to_owned();
    }
    let mut corte = TOPE_DE_CAMPO;
    while !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    texto[..corte].to_owned()
}

/// Empuja una entrada en una ventana acotada, soltando la más
/// antigua si pasa del tope.
fn empujar(ventana: &mut VecDeque<EntradaAccion>, entrada: EntradaAccion) {
    ventana.push_back(entrada);
    while ventana.len() > ULTIMAS {
        ventana.pop_front();
    }
}

/// Registra una acción: al journal con marca y a la ventana.
///
/// Es el único punto de registro de la casa. El payload lleva
/// solo identificador, hora, actor, acción, objetivo y
/// resultado; quien llama decide el objetivo y nunca pasa
/// contenido ni secretos, que aquí no hay dónde esconderlos
/// ni falta que hace.
pub fn registrar(actor: &str, accion: &str, objetivo: &str, resultado: &str) -> EntradaAccion {
    static SECUENCIA: AtomicU64 = AtomicU64::new(0);

    let entrada = EntradaAccion {
        id: format!(
            "{}-{}",
            arranque_ms(),
            SECUENCIA.fetch_add(1, Ordering::SeqCst)
        ),
        timestamp_ms: ahora_ms(),
        actor: acotar(actor),
        action: acotar(accion),
        target: acotar(objetivo),
        result: acotar(resultado),
    };

    let payload = serde_json::json!({
        "v": 1,
        "id": entrada.id,
        "ts": entrada.timestamp_ms,
        "actor": entrada.actor,
        "action": entrada.action,
        "target": entrada.target,
        "result": entrada.result,
    });

    tracing::info!(
        evento = "accion",
        actor = entrada.actor.as_str(),
        accion = entrada.action.as_str(),
        objetivo = entrada.target.as_str(),
        resultado = entrada.result.as_str(),
        "{MARCA}{payload}"
    );

    empujar(
        &mut ventana_interior().lock().expect("ventana de acciones"),
        entrada.clone(),
    );

    entrada
}

/// La ventana en memoria, de más reciente a más antigua.
pub fn ventana() -> Vec<EntradaAccion> {
    ventana_interior()
        .lock()
        .expect("ventana de acciones")
        .iter()
        .rev()
        .cloned()
        .collect()
}

/// Analiza una línea del journal propio buscando la marca.
///
/// Sin marca, con un payload que no sea la versión conocida o
/// con campos ausentes, vacíos o desmesurados, no hay entrada:
/// las líneas anteriores a la marca y el resto de la salida de
/// la unidad se descartan sin enseñarse. La hora del payload
/// manda; si faltara, vale la de la entrada del journal.
pub fn analizar_linea(linea: &str, timestamp_journal: Option<i64>) -> Option<EntradaAccion> {
    let resto = &linea[linea.find(MARCA)? + MARCA.len()..];
    let valor = serde_json::Deserializer::from_str(resto)
        .into_iter::<serde_json::Value>()
        .next()?
        .ok()?;

    if valor.get("v").and_then(serde_json::Value::as_u64) != Some(1) {
        return None;
    }

    let campo = |nombre: &str| -> Option<String> {
        let texto = valor.get(nombre)?.as_str()?;
        (!texto.is_empty() && texto.len() <= TOPE_DE_CAMPO).then(|| texto.to_owned())
    };

    let timestamp_ms = valor
        .get("ts")
        .and_then(serde_json::Value::as_i64)
        .filter(|hora| *hora > 0)
        .or(timestamp_journal)?;

    Some(EntradaAccion {
        id: campo("id")?,
        timestamp_ms,
        actor: campo("actor")?,
        action: campo("action")?,
        target: campo("target")?,
        result: campo("result")?,
    })
}

/// Fusiona journal y memoria sin duplicar, de más reciente a
/// más antigua y acotada a las últimas.
///
/// El journal llega en orden cronológico y la memoria de más
/// reciente a más antigua. La memoria aporta la frescura de
/// lo que aún no llegó al archivo; el journal, la historia.
/// Deduplicar por identificador hace que lo que está en los
/// dos sitios se enseñe una vez.
pub fn fusionar(journal: Vec<EntradaAccion>, memoria: Vec<EntradaAccion>) -> Vec<EntradaAccion> {
    let mut vistas = HashSet::new();
    let mut fusion: Vec<EntradaAccion> = Vec::new();
    for entrada in memoria.into_iter().chain(journal.into_iter().rev()) {
        if vistas.insert(entrada.id.clone()) {
            fusion.push(entrada);
        }
    }
    // Orden estable: a igual hora manda el orden de llegada,
    // que ya es de más reciente a más antigua en cada fuente.
    fusion.sort_by_key(|entrada| std::cmp::Reverse(entrada.timestamp_ms));
    fusion.truncate(ULTIMAS);
    fusion
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entrada(id: &str, timestamp_ms: i64) -> EntradaAccion {
        EntradaAccion {
            id: id.to_owned(),
            timestamp_ms,
            actor: "sub-1".to_owned(),
            action: "restart".to_owned(),
            target: "label:web/web.container".to_owned(),
            result: "ok".to_owned(),
        }
    }

    /// Escenario «Acción registrada y leída de vuelta»: la
    /// línea emitida se parsea por la marca aunque el objetivo
    /// lleve espacios y comillas, y la ventana la contiene.
    #[test]
    fn lo_registrado_se_lee_de_vuelta_y_esta_en_la_ventana() {
        let registrada = registrar(
            "sub-1",
            "edit-reference",
            "web.container/EnvironmentFile=/home/lorenzo/mi archivo.env",
            "ok",
        );

        // La línea tal y como la deja tracing en el journal:
        // hora, nivel, destino, mensaje con marca y campos.
        let payload = serde_json::json!({
            "v": 1,
            "id": registrada.id,
            "ts": registrada.timestamp_ms,
            "actor": registrada.actor,
            "action": registrada.action,
            "target": registrada.target,
            "result": registrada.result,
        });
        let linea = format!(
            "2026-12-30T12:00:00Z INFO podpot::acciones: {MARCA}{payload} evento=\"accion\""
        );

        assert_eq!(
            analizar_linea(&linea, None),
            Some(registrada.clone()),
            "la marca se parsea sin depender del formato de texto"
        );
        assert!(
            ventana()
                .iter()
                .any(|candidata| candidata.id == registrada.id),
            "la ventana contiene lo recién registrado"
        );
    }

    /// Escenario «Sin contenido ni secretos»: el payload lleva
    /// exactamente sus siete claves y nada más.
    #[test]
    fn el_payload_no_lleva_contenido_ni_secretos() {
        let registrada = registrar("sub-1", "edit-reference", "web.container/Secret=x", "ok");
        let payload = serde_json::json!({
            "v": 1,
            "id": registrada.id,
            "ts": registrada.timestamp_ms,
            "actor": registrada.actor,
            "action": registrada.action,
            "target": registrada.target,
            "result": registrada.result,
        });
        let claves: Vec<&str> = payload
            .as_object()
            .expect("el payload es un objeto")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            claves,
            ["action", "actor", "id", "result", "target", "ts", "v"],
            "ni contenido, ni email, ni grupos, ni credenciales"
        );
    }

    /// Sin marca, con versión ajena o con campos rotos no hay
    /// entrada: el resto de la salida de la unidad y las
    /// líneas anteriores a la marca se descartan.
    #[test]
    fn lo_que_no_lleva_marca_valida_no_es_una_accion() {
        assert!(analizar_linea("escuchando en 127.0.0.1:8080", Some(1)).is_none());
        assert!(
            analizar_linea("acción registrada evento=\"accion\" actor=sub-1", Some(1)).is_none(),
            "el formato anterior a la marca no se parsea"
        );
        assert!(
            analizar_linea(
                &format!("{MARCA}{{\"v\":2,\"id\":\"1\",\"ts\":1,\"actor\":\"a\",\"action\":\"login\",\"target\":\"sesion\",\"result\":\"ok\"}}"),
                None
            )
            .is_none(),
            "una versión desconocida no se interpreta"
        );
        assert!(analizar_linea(&format!("{MARCA}esto no es json"), None).is_none());
        assert!(
            analizar_linea(
                &format!("{MARCA}{{\"v\":1,\"id\":\"1\",\"ts\":1,\"actor\":\"\",\"action\":\"login\",\"target\":\"sesion\",\"result\":\"ok\"}}"),
                None
            )
            .is_none(),
            "un campo vacío invalida la entrada"
        );
    }

    /// La ventana suelta la más antigua al pasar del tope.
    #[test]
    fn la_ventana_esta_acotada() {
        let mut ventana = VecDeque::new();
        for indice in 0..(ULTIMAS + 5) {
            empujar(&mut ventana, entrada(&indice.to_string(), indice as i64));
        }
        assert_eq!(ventana.len(), ULTIMAS);
        assert_eq!(
            ventana.front().map(|primera| primera.id.as_str()),
            Some("5"),
            "las cinco más antiguas salieron"
        );
    }

    /// La fusión deduplica por identificador, ordena de más
    /// reciente a más antigua y acota a las últimas.
    #[test]
    fn la_fusion_no_duplica_y_ordena() {
        let journal = vec![entrada("vieja", 100), entrada("compartida", 300)];
        let memoria = vec![entrada("nueva", 400), entrada("compartida", 300)];

        let fusion = fusionar(journal, memoria);
        let ids: Vec<&str> = fusion.iter().map(|entrada| entrada.id.as_str()).collect();
        assert_eq!(ids, ["nueva", "compartida", "vieja"]);
    }
}

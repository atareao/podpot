//! La reescritura conservadora de la etiqueta de tarjeta.
//!
//! Mover un servicio y renombrar una tarjeta es tocar solo la línea
//! `Label=podpot.stack=...` dentro de `[Container]`: sustituirla si
//! la etiqueta efectiva existe, añadirla al final de la última
//! sección `[Container]` si no existe y retirarla al sacar el
//! servicio a tarjeta propia. El resto del archivo queda byte a
//! byte —comentarios, orden, claves desconocidas y fines de línea—
//! porque el archivo es del usuario y podpot solo agrupa.
//!
//! Lo que no se puede reescribir sin ambigüedad se bloquea con su
//! motivo y se arregla en el editor: etiqueta repetida con valores
//! distintos o sin valor, cualquier error de parseo, etiqueta en
//! línea continuada, línea con más claves además de `podpot.stack`
//! o falta de sección `[Container]`. Un `Label=` vacío reinicia las
//! etiquetas acumuladas como en systemd: lo anterior a ese reinicio
//! no es etiqueta efectiva.

use crate::quadlet::parse::{TipoDescubierto, parsear};
use crate::quadlet::stem_valido;

/// El resultado de reescribir la etiqueta de un `.container`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reescritura {
    /// La tarjeta de origen según el archivo, si llevaba etiqueta.
    pub origen: Option<String>,
    /// El contenido candidato: idéntico salvo la línea de etiqueta.
    /// Si el destino ya era el origen, es el contenido tal cual.
    pub contenido: String,
}

/// Una línea física: texto sin fin de línea y su fin exacto.
struct Linea<'a> {
    texto: &'a str,
    fin: &'a str,
}

/// Una línea lógica: las físicas que la forman y su texto fundido,
/// como las funde el parseo del modelo.
struct Logica {
    desde: usize,
    hasta: usize,
    texto: String,
}

/// Reescribe la etiqueta de tarjeta de un `.container`.
///
/// `destino` es el nombre de la tarjeta destino, o `None` para
/// sacarlo a tarjeta propia quitando la etiqueta. El error es el
/// motivo enseñable del bloqueo, sin citar el contenido.
pub fn reescribir_etiqueta(contenido: &str, destino: Option<&str>) -> Result<Reescritura, String> {
    if let Some(nombre) = destino
        && !stem_valido(nombre)
    {
        return Err(
            "el nombre de tarjeta no es válido: empieza por letra o dígito y sigue \
             con letras, dígitos, guión, guión bajo o punto, hasta 200 caracteres"
                .to_owned(),
        );
    }

    let parseo = parsear(TipoDescubierto::Container, contenido);
    if !parseo.errores.is_empty() {
        let motivos: Vec<String> = parseo
            .errores
            .iter()
            .map(|error| error.to_string())
            .collect();
        return Err(format!(
            "el archivo no se puede mover ni renombrar tal como está: {}",
            motivos.join("; ")
        ));
    }
    let origen = parseo.datos.stack.clone();

    let lineas = lineas_fisicas(contenido);
    let logicas = lineas_logicas(&lineas);

    // Las líneas físicas de la etiqueta efectiva —tras el último
    // reinicio `Label=`— y dónde acaba la última sección
    // `[Container]`, que es donde nace la etiqueta si no existe.
    let mut seccion: Option<String> = None;
    let mut efectivas: Vec<usize> = Vec::new();
    let mut fin_ultimo_container: Option<usize> = None;
    let mut en_container = false;

    for logica in &logicas {
        let texto = logica.texto.trim();
        if texto.is_empty() || texto.starts_with('#') || texto.starts_with(';') {
            continue;
        }
        if let Some(nombre) = cabecera(texto) {
            if en_container {
                fin_ultimo_container = Some(logica.desde);
            }
            en_container = nombre == "Container";
            seccion = Some(nombre.to_owned());
            continue;
        }
        if seccion.as_deref() != Some("Container") {
            continue;
        }
        let Some((clave, valor)) = texto.split_once('=') else {
            continue;
        };
        if clave.trim() != "Label" {
            continue;
        }
        let valor = valor.trim();
        if valor.is_empty() {
            // Reinicio de etiquetas: lo acumulado deja de contar.
            if logica.hasta > logica.desde {
                return Err("el reinicio de etiquetas va en una línea continuada: \
                     arregla el archivo en el editor antes de moverlo"
                    .to_owned());
            }
            efectivas.clear();
            continue;
        }
        if !es_etiqueta_de_tarjeta(valor) {
            if menciona_tarjeta(valor) {
                return Err("la etiqueta podpot.stack comparte línea con otras claves: \
                     arregla el archivo en el editor antes de moverlo"
                    .to_owned());
            }
            continue;
        }
        if logica.hasta > logica.desde {
            return Err("la etiqueta podpot.stack va en una línea continuada: \
                 arregla el archivo en el editor antes de moverlo"
                .to_owned());
        }
        let valor_etiqueta = valor
            .split_once('=')
            .map(|(_, resto)| descomillar(resto.trim()))
            .unwrap_or_default();
        if valor_etiqueta.chars().any(char::is_whitespace) {
            return Err("la etiqueta podpot.stack comparte línea con otras claves: \
                 arregla el archivo en el editor antes de moverlo"
                .to_owned());
        }
        efectivas.push(logica.desde);
    }
    if en_container {
        fin_ultimo_container = Some(lineas.len());
    }

    // Sin cambio de tarjeta no se toca ni una línea, ni siquiera
    // para normalizar una etiqueta repetida con el mismo valor.
    if origen.as_deref() == destino {
        return Ok(Reescritura {
            origen,
            contenido: contenido.to_owned(),
        });
    }

    let mut salida = String::with_capacity(contenido.len() + 64);
    match destino {
        Some(nombre) if !efectivas.is_empty() => {
            // Sustituir la primera efectiva y retirar las demás: una
            // repetida con el mismo valor que quedara con el valor
            // viejo crearía la repetida distinta que el modelo
            // declara inválida.
            for (indice, linea) in lineas.iter().enumerate() {
                if indice == efectivas[0] {
                    salida.push_str(sangria(linea.texto));
                    salida.push_str("Label=podpot.stack=");
                    salida.push_str(nombre);
                    salida.push_str(linea.fin);
                } else if efectivas.contains(&indice) {
                    continue;
                } else {
                    salida.push_str(linea.texto);
                    salida.push_str(linea.fin);
                }
            }
        }
        Some(nombre) => {
            // Sin etiqueta efectiva: nace al final de la última
            // sección `[Container]`, después de cualquier reinicio.
            let Some(insercion) = fin_ultimo_container else {
                return Err(
                    "el archivo no tiene sección [Container] donde poner la etiqueta".to_owned(),
                );
            };
            let fin = fin_de_linea(&lineas, insercion);
            for (indice, linea) in lineas.iter().enumerate() {
                if indice == insercion {
                    salida.push_str("Label=podpot.stack=");
                    salida.push_str(nombre);
                    salida.push_str(fin);
                }
                salida.push_str(linea.texto);
                salida.push_str(linea.fin);
            }
            if insercion == lineas.len() {
                if !salida.is_empty() && !salida.ends_with('\n') {
                    salida.push_str(fin);
                }
                salida.push_str("Label=podpot.stack=");
                salida.push_str(nombre);
                salida.push_str(fin);
            }
        }
        None => {
            // Tarjeta propia: se retira la línea efectiva y el resto
            // queda tal cual, reinicios incluidos.
            for (indice, linea) in lineas.iter().enumerate() {
                if efectivas.contains(&indice) {
                    continue;
                }
                salida.push_str(linea.texto);
                salida.push_str(linea.fin);
            }
        }
    }

    Ok(Reescritura {
        origen,
        contenido: salida,
    })
}

/// Las líneas físicas con su fin de línea exacto, `CRLF` incluido.
fn lineas_fisicas(contenido: &str) -> Vec<Linea<'_>> {
    contenido
        .split_inclusive('\n')
        .map(|trozo| {
            if let Some(sin_fin) = trozo.strip_suffix("\r\n") {
                Linea {
                    texto: sin_fin,
                    fin: "\r\n",
                }
            } else if let Some(sin_fin) = trozo.strip_suffix('\n') {
                Linea {
                    texto: sin_fin,
                    fin: "\n",
                }
            } else {
                Linea {
                    texto: trozo,
                    fin: "",
                }
            }
        })
        .collect()
}

/// Las líneas lógicas fundiendo la continuación con `\`, como el
/// parseo del modelo: la barra se retira y se funde con un espacio.
fn lineas_logicas(lineas: &[Linea<'_>]) -> Vec<Logica> {
    let mut logicas = Vec::new();
    let mut actual: Option<Logica> = None;
    for (indice, linea) in lineas.iter().enumerate() {
        let mut logica = actual.take().unwrap_or(Logica {
            desde: indice,
            hasta: indice,
            texto: String::new(),
        });
        logica.hasta = indice;
        match linea.texto.strip_suffix('\\') {
            Some(sin_barra) => {
                logica.texto.push_str(sin_barra);
                logica.texto.push(' ');
                actual = Some(logica);
            }
            None => {
                logica.texto.push_str(linea.texto);
                logicas.push(logica);
            }
        }
    }
    if let Some(pendiente) = actual {
        logicas.push(pendiente);
    }
    logicas
}

/// El nombre de sección de una cabecera válida, si la línea lo es.
fn cabecera(texto: &str) -> Option<&str> {
    let resto = texto.strip_prefix('[')?;
    resto.strip_suffix(']').map(str::trim).filter(|nombre| {
        !nombre.is_empty()
            && nombre
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    })
}

/// Si el valor de un `Label=` es la asignación de tarjeta y nada más
/// que ella en su clave: `podpot.stack=<nombre>`.
fn es_etiqueta_de_tarjeta(valor: &str) -> bool {
    match valor.split_once('=') {
        Some((clave, _)) => clave.trim() == "podpot.stack",
        None => valor.trim() == "podpot.stack",
    }
}

/// Si el valor menciona `podpot.stack` sin ser su asignación: otra
/// clave primero y la de tarjeta después, en la misma línea.
fn menciona_tarjeta(valor: &str) -> bool {
    valor
        .split_whitespace()
        .any(|token| token == "podpot.stack" || token.starts_with("podpot.stack="))
}

/// Quita las comillas que envuelven un valor, si las hay.
fn descomillar(valor: &str) -> &str {
    valor
        .strip_prefix('"')
        .and_then(|resto| resto.strip_suffix('"'))
        .unwrap_or(valor)
}

/// La sangría inicial de una línea, para conservarla al sustituir.
fn sangria(texto: &str) -> &str {
    let fin = texto
        .char_indices()
        .find(|(_, c)| !c.is_whitespace())
        .map(|(indice, _)| indice)
        .unwrap_or(texto.len());
    &texto[..fin]
}

/// El fin de línea que toca a una línea nueva insertada en
/// `insercion`: el de la línea anterior si lo hay, el de la
/// siguiente si no, y salto simple en último caso.
fn fin_de_linea<'a>(lineas: &[Linea<'a>], insercion: usize) -> &'a str {
    if insercion > 0 && !lineas[insercion - 1].fin.is_empty() {
        return lineas[insercion - 1].fin;
    }
    if let Some(linea) = lineas.get(insercion)
        && !linea.fin.is_empty()
    {
        return linea.fin;
    }
    "\n"
}

#[cfg(test)]
mod tests {
    use super::reescribir_etiqueta;

    /// Mover sustituye solo la línea de etiqueta: el resto, byte a
    /// byte, comentarios y claves desconocidas incluidos.
    #[test]
    fn mover_sustituye_solo_la_linea_de_etiqueta() {
        let antes = "# comentario\n[Unit]\nDescription=Web\n\n[Container]\n\
                     Image=nginx\nLabel=otra=cosa\n  Label=podpot.stack=web\n\
                     ClaveRara=lo que sea\n\n[Install]\nWantedBy=default.target\n";
        let reescrita = reescribir_etiqueta(antes, Some("atareao")).expect("reescribe");
        assert_eq!(reescrita.origen.as_deref(), Some("web"));
        assert_eq!(
            reescrita.contenido,
            antes.replace("  Label=podpot.stack=web", "  Label=podpot.stack=atareao")
        );
    }

    /// Sin etiqueta gana la suya al final de `[Container]`, antes de
    /// la siguiente sección.
    #[test]
    fn sin_etiqueta_gana_la_suya_en_container() {
        let antes = "[Container]\nImage=nginx\n\n[Install]\nWantedBy=default.target\n";
        let reescrita = reescribir_etiqueta(antes, Some("web")).expect("reescribe");
        assert_eq!(reescrita.origen, None);
        assert_eq!(
            reescrita.contenido,
            "[Container]\nImage=nginx\n\nLabel=podpot.stack=web\n[Install]\nWantedBy=default.target\n"
        );
    }

    /// Quitar la etiqueta lo deja en tarjeta propia y el resto no se
    /// mueve.
    #[test]
    fn quitar_la_etiqueta_deja_tarjeta_propia() {
        let antes = "[Container]\nImage=nginx\nLabel=podpot.stack=web\n";
        let reescrita = reescribir_etiqueta(antes, None).expect("reescribe");
        assert_eq!(reescrita.contenido, "[Container]\nImage=nginx\n");
    }

    /// Al destino en el que ya está no se toca ni una línea.
    #[test]
    fn mismo_destino_es_sin_cambios() {
        let antes = "[Container]\nLabel=podpot.stack=web\nImage=nginx\n";
        let reescrita = reescribir_etiqueta(antes, Some("web")).expect("reescribe");
        assert_eq!(reescrita.contenido, antes);
        let sin_etiqueta = "[Container]\nImage=nginx\n";
        let reescrita = reescribir_etiqueta(sin_etiqueta, None).expect("reescribe");
        assert_eq!(reescrita.contenido, sin_etiqueta);
    }

    /// Repetida con el mismo valor: se sustituye la primera y se
    /// retiran las demás, que con el valor viejo serían la repetida
    /// distinta inválida.
    #[test]
    fn repetida_con_el_mismo_valor_se_limpia() {
        let antes = "[Container]\nLabel=podpot.stack=web\nImage=nginx\nLabel=podpot.stack=web\n";
        let reescrita = reescribir_etiqueta(antes, Some("atareao")).expect("reescribe");
        assert_eq!(
            reescrita.contenido,
            "[Container]\nLabel=podpot.stack=atareao\nImage=nginx\n"
        );
    }

    /// Repetida con valores distintos, sin valor, nombre inválido y
    /// línea compartida bloquean con motivo.
    #[test]
    fn lo_ambiguo_bloquea_con_motivo() {
        let repetida = "[Container]\nLabel=podpot.stack=web\nLabel=podpot.stack=otra\n";
        let error = reescribir_etiqueta(repetida, Some("atareao")).expect_err("bloquea");
        assert!(error.contains("se repite"), "{error}");

        let sin_valor = "[Container]\nLabel=podpot.stack=\nImage=nginx\n";
        let error = reescribir_etiqueta(sin_valor, Some("atareao")).expect_err("bloquea");
        assert!(error.contains("no lleva valor"), "{error}");

        let valido = "[Container]\nImage=nginx\n";
        let error = reescribir_etiqueta(valido, Some("con espacios")).expect_err("bloquea");
        assert!(error.contains("no es válido"), "{error}");
        let error = reescribir_etiqueta(valido, Some("-empieza-mal")).expect_err("bloquea");
        assert!(error.contains("no es válido"), "{error}");

        let compartida = "[Container]\nLabel=podpot.stack=web otra=cosa\nImage=nginx\n";
        let error = reescribir_etiqueta(compartida, Some("atareao")).expect_err("bloquea");
        assert!(error.contains("comparte línea"), "{error}");

        let continuada = "[Container]\nLabel=podpot.stack=\\\nweb\nImage=nginx\n";
        let error = reescribir_etiqueta(continuada, Some("atareao")).expect_err("bloquea");
        assert!(error.contains("continuada"), "{error}");
    }

    /// El reinicio `Label=` manda: lo anterior no es etiqueta
    /// efectiva y la nueva nace después de él.
    #[test]
    fn el_reinicio_manda_sobre_lo_anterior() {
        let antes = "[Container]\nLabel=podpot.stack=web\nLabel=\nImage=nginx\n";
        let reescrita = reescribir_etiqueta(antes, Some("atareao")).expect("reescribe");
        assert_eq!(reescrita.origen, None);
        assert_eq!(
            reescrita.contenido,
            "[Container]\nLabel=podpot.stack=web\nLabel=\nImage=nginx\nLabel=podpot.stack=atareao\n"
        );
    }

    /// Secciones `[Container]` repetidas se funden como en el
    /// modelo y los fines `CRLF` se conservan.
    #[test]
    fn secciones_repetidas_y_crlf_se_conservan() {
        let antes = "[Container]\r\nImage=nginx\r\n[Unit]\r\nDescription=x\r\n\
                     [Container]\r\nLabel=podpot.stack=web\r\n";
        let reescrita = reescribir_etiqueta(antes, Some("atareao")).expect("reescribe");
        assert_eq!(
            reescrita.contenido,
            antes.replace("podpot.stack=web", "podpot.stack=atareao")
        );

        let sin_etiqueta = "[Container]\r\nImage=nginx\r\n[Install]\r\nWantedBy=x\r\n";
        let reescrita = reescribir_etiqueta(sin_etiqueta, Some("web")).expect("reescribe");
        assert_eq!(
            reescrita.contenido,
            "[Container]\r\nImage=nginx\r\nLabel=podpot.stack=web\r\n[Install]\r\nWantedBy=x\r\n"
        );
    }

    /// La etiqueta en otra sección no agrupa ni se toca: la nueva
    /// nace en `[Container]`.
    #[test]
    fn etiqueta_en_otra_seccion_no_cuenta() {
        let antes = "[Unit]\nLabel=podpot.stack=web\n[Container]\nImage=nginx\n";
        let reescrita = reescribir_etiqueta(antes, Some("atareao")).expect("reescribe");
        assert_eq!(reescrita.origen, None);
        assert_eq!(
            reescrita.contenido,
            "[Unit]\nLabel=podpot.stack=web\n[Container]\nImage=nginx\nLabel=podpot.stack=atareao\n"
        );
    }
}

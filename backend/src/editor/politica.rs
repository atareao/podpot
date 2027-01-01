//! La reescritura conservadora de `AutoUpdate=`.
//!
//! Cambiar la política es tocar solo esa línea dentro
//! de `[Container]`: sustituirla si existe, insertarla
//! tras `Image=` si falta y retirarla al pasar a sin
//! política. El resto queda byte a byte porque el
//! archivo es del usuario y podpot solo gobierna una
//! clave. Lo ambiguo bloquea dicho y se arregla en el
//! editor: clave duplicada —también con el mismo
//! valor, porque el generador manda el último—,
//! línea continuada, valor en otra sección o falta de
//! sección `[Container]`. Un valor no soportado sí se
//! puede sustituir o retirar: es lo que hay que
//! arreglar.

use crate::ajustes::PoliticaDefecto;
use crate::modelo::normalizar_politica_declarada;
use crate::quadlet::parse::{TipoDescubierto, parsear};

/// El resultado de reescribir la política de un
/// `.container`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReescrituraPolitica {
    /// La política declarada normalizada de origen.
    pub origen: String,
    /// El contenido candidato: idéntico salvo la
    /// línea de política. Si ya era la destino, es el
    /// contenido tal cual.
    pub contenido: String,
}

/// Una línea física: texto sin fin de línea y su fin
/// exacto.
struct Linea<'a> {
    texto: &'a str,
    fin: &'a str,
}

/// Una línea lógica fundiendo la continuación.
struct Logica {
    desde: usize,
    hasta: usize,
    texto: String,
}

/// Reescribe la política de un `.container`.
///
/// El error es el motivo enseñable del bloqueo, sin
/// citar el contenido salvo el valor de política, que
/// ya se enseña en la ficha.
pub fn reescribir_politica(
    contenido: &str,
    destino: PoliticaDefecto,
) -> Result<ReescrituraPolitica, String> {
    let parseo = parsear(TipoDescubierto::Container, contenido);
    if !parseo.errores.is_empty() {
        let motivos: Vec<String> = parseo
            .errores
            .iter()
            .map(|error| error.to_string())
            .collect();
        return Err(format!(
            "el archivo no se puede cambiar de política tal como está: {}",
            motivos.join("; ")
        ));
    }
    let origen = normalizar_politica_declarada(parseo.datos.auto_update.as_deref());

    let lineas = lineas_fisicas(contenido);
    let logicas = lineas_logicas(&lineas);

    let mut seccion: Option<String> = None;
    let mut existentes: Vec<usize> = Vec::new();
    let mut tras_imagen: Option<usize> = None;
    let mut apertura_container: Option<usize> = None;

    for logica in &logicas {
        let texto = logica.texto.trim();
        if texto.is_empty() || texto.starts_with('#') || texto.starts_with(';') {
            continue;
        }
        if let Some(nombre) = cabecera(texto) {
            if nombre == "Container" && apertura_container.is_none() {
                apertura_container = Some(logica.hasta + 1);
            }
            seccion = Some(nombre.to_owned());
            continue;
        }
        let Some((clave, _valor)) = texto.split_once('=') else {
            continue;
        };
        let clave = clave.trim();
        if clave == "AutoUpdate" && seccion.as_deref() != Some("Container") {
            return Err(
                "AutoUpdate= está fuera de [Container]: arregla el archivo en el editor antes de cambiar su política"
                    .to_owned(),
            );
        }
        if seccion.as_deref() != Some("Container") {
            continue;
        }
        if clave == "Image" && tras_imagen.is_none() {
            if logica.hasta > logica.desde {
                return Err(
                    "Image= va en una línea continuada: arregla el archivo en el editor antes de cambiar su política"
                        .to_owned(),
                );
            }
            tras_imagen = Some(logica.hasta + 1);
        }
        if clave != "AutoUpdate" {
            continue;
        }
        if logica.hasta > logica.desde {
            return Err(
                "AutoUpdate= va en una línea continuada: arregla el archivo en el editor antes de cambiar su política"
                    .to_owned(),
            );
        }
        existentes.push(logica.desde);
    }

    if existentes.len() > 1 {
        return Err(
            "AutoUpdate= se repite en [Container]: deja una sola línea en el editor antes de cambiar su política"
                .to_owned(),
        );
    }
    if apertura_container.is_none() {
        return Err("el archivo no tiene sección [Container] donde poner la política".to_owned());
    }

    // Sin cambio no se toca ni una línea, ni siquiera
    // para normalizar el alias histórico.
    if origen == destino.as_str() {
        return Ok(ReescrituraPolitica {
            origen,
            contenido: contenido.to_owned(),
        });
    }

    let mut salida = String::with_capacity(contenido.len() + 32);
    match destino {
        PoliticaDefecto::None => {
            for (indice, linea) in lineas.iter().enumerate() {
                if existentes.contains(&indice) {
                    continue;
                }
                salida.push_str(linea.texto);
                salida.push_str(linea.fin);
            }
        }
        PoliticaDefecto::Registry | PoliticaDefecto::Local => {
            let valor = destino.as_str();
            if let Some(&existente) = existentes.first() {
                for (indice, linea) in lineas.iter().enumerate() {
                    if indice == existente {
                        salida.push_str(sangria(linea.texto));
                        salida.push_str("AutoUpdate=");
                        salida.push_str(valor);
                        salida.push_str(linea.fin);
                    } else {
                        salida.push_str(linea.texto);
                        salida.push_str(linea.fin);
                    }
                }
            } else {
                let insercion = tras_imagen.or(apertura_container).expect("container");
                let fin = fin_de_linea(&lineas, insercion);
                for (indice, linea) in lineas.iter().enumerate() {
                    if indice == insercion {
                        salida.push_str("AutoUpdate=");
                        salida.push_str(valor);
                        salida.push_str(fin);
                    }
                    salida.push_str(linea.texto);
                    salida.push_str(linea.fin);
                }
                if insercion == lineas.len() {
                    if !salida.is_empty() && !salida.ends_with('\n') {
                        salida.push_str(fin);
                    }
                    salida.push_str("AutoUpdate=");
                    salida.push_str(valor);
                    salida.push_str(fin);
                }
            }
        }
    }

    Ok(ReescrituraPolitica {
        origen,
        contenido: salida,
    })
}

/// Las líneas físicas con su fin exacto, `CRLF`
/// incluido.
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

/// Las líneas lógicas fundiendo la continuación con
/// barra, como el parseo del modelo.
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

/// El nombre de sección de una cabecera válida.
fn cabecera(texto: &str) -> Option<&str> {
    let resto = texto.strip_prefix('[')?;
    resto.strip_suffix(']').map(str::trim).filter(|nombre| {
        !nombre.is_empty()
            && nombre
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    })
}

/// La sangría inicial de una línea.
fn sangria(texto: &str) -> &str {
    let fin = texto
        .char_indices()
        .find(|(_, c)| !c.is_whitespace())
        .map(|(indice, _)| indice)
        .unwrap_or(texto.len());
    &texto[..fin]
}

/// El fin de línea de una línea nueva insertada.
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
    use super::reescribir_politica;
    use crate::ajustes::PoliticaDefecto;

    /// Insertar nace tras `Image=` y el resto queda
    /// byte a byte.
    #[test]
    fn insertar_tras_la_imagen() {
        let antes = "# comentario\n[Container]\nImage=docker.io/library/nginx:latest\nLabel=podpot.stack=web\nClaveRara=x\n";
        let reescrita = reescribir_politica(antes, PoliticaDefecto::Registry).expect("reescribe");
        assert_eq!(reescrita.origen, "none");
        assert_eq!(
            reescrita.contenido,
            "# comentario\n[Container]\nImage=docker.io/library/nginx:latest\nAutoUpdate=registry\nLabel=podpot.stack=web\nClaveRara=x\n"
        );
    }

    /// Sustituir conserva sangría y retirar deja el
    /// resto tal cual.
    #[test]
    fn sustituir_y_retirar() {
        let antes = "[Container]\nImage=nginx\n  AutoUpdate=local\n";
        let reescrita = reescribir_politica(antes, PoliticaDefecto::Registry).expect("reescribe");
        assert_eq!(
            reescrita.contenido,
            "[Container]\nImage=nginx\n  AutoUpdate=registry\n"
        );
        let reescrita = reescribir_politica(antes, PoliticaDefecto::None).expect("reescribe");
        assert_eq!(reescrita.contenido, "[Container]\nImage=nginx\n");
    }

    /// Mismo destino sin cambios y no soportada
    /// arreglable.
    #[test]
    fn mismo_destino_y_no_soportada() {
        let antes = "[Container]\nImage=nginx\nAutoUpdate=registry\n";
        let reescrita = reescribir_politica(antes, PoliticaDefecto::Registry).expect("reescribe");
        assert_eq!(reescrita.contenido, antes);

        let rara = "[Container]\nImage=nginx\nAutoUpdate=cuando-sea\n";
        let reescrita = reescribir_politica(rara, PoliticaDefecto::Local).expect("reescribe");
        assert_eq!(reescrita.origen, "unsupported");
        assert!(reescrita.contenido.contains("AutoUpdate=local\n"));
    }

    /// Duplicada, continuada y fuera de sección
    /// bloquean con motivo.
    #[test]
    fn lo_ambiguo_bloquea() {
        let duplicada = "[Container]\nImage=nginx\nAutoUpdate=local\nAutoUpdate=local\n";
        let error = reescribir_politica(duplicada, PoliticaDefecto::Registry).expect_err("bloquea");
        assert!(error.contains("se repite"), "{error}");

        let continuada = "[Container]\nImage=nginx\nAutoUpdate=\\\nlocal\n";
        let error =
            reescribir_politica(continuada, PoliticaDefecto::Registry).expect_err("bloquea");
        assert!(error.contains("continuada"), "{error}");

        let fuera = "[Unit]\nAutoUpdate=local\n[Container]\nImage=nginx\n";
        let error = reescribir_politica(fuera, PoliticaDefecto::Registry).expect_err("bloquea");
        assert!(error.contains("fuera de [Container]"), "{error}");
    }

    /// Sin `Image=` nace al abrir `[Container]` y los
    /// fines `CRLF` se conservan.
    #[test]
    fn sin_imagen_y_crlf() {
        let antes = "[Container]\r\nLabel=podpot.stack=web\r\n";
        let reescrita = reescribir_politica(antes, PoliticaDefecto::Local).expect("reescribe");
        assert_eq!(
            reescrita.contenido,
            "[Container]\r\nAutoUpdate=local\r\nLabel=podpot.stack=web\r\n"
        );
    }
}

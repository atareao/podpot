//! El juicio de `PodmanArgs=` para la limpieza protegida.
//!
//! La lista es cerrada y de permitidos: solo argumentos de
//! `podman run` que limitan o comportan sin nombrar ningún
//! objeto de Podman ni ninguna ruta, con la forma del valor
//! comprobada. Todo lo demás —peligroso conocido,
//! desconocido, valor inválido o tokenización dudosa— es
//! riesgo de limpieza y bloquea dicho nombrando el
//! argumento. Esto no valida `podman run` ni sustituye al
//! generador: solo decide si la foto de limpieza puede
//! afirmar que ningún objeto queda referenciado a ciegas.

/// Por qué una clave bloquea la limpieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoRiesgoLimpieza {
    /// Clave entera no modelada que puede referenciar.
    ClaveNoModelada,
    /// Argumento fuera de la lista cerrada de permitidos.
    ArgumentoNoPermitido,
    /// Argumento permitido con valor de forma inválida.
    ValorInvalido,
    /// El valor no se puede tokenizar sin adivinar.
    TokenizacionDudosa,
}

impl MotivoRiesgoLimpieza {
    /// Código estable del motivo para el panel.
    pub const fn codigo(&self) -> &'static str {
        match self {
            Self::ClaveNoModelada => "unmodelled_key",
            Self::ArgumentoNoPermitido => "argument_not_allowed",
            Self::ValorInvalido => "invalid_argument_value",
            Self::TokenizacionDudosa => "ambiguous_tokenization",
        }
    }
}

/// Un riesgo de limpieza declarado en un archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiesgoLimpieza {
    /// Clave que lo declara (`PodmanArgs`, `GlobalArgs`…).
    pub clave: String,
    /// Argumento concreto que bloquea, sin su valor: el
    /// valor puede ser una ruta o un secreto y no se enseña.
    pub argumento: Option<String>,
    /// Clase de motivo.
    pub motivo: MotivoRiesgoLimpieza,
}

/// Un aviso de limpieza que no bloquea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvisoLimpieza {
    /// Clave que lo declara.
    pub clave: String,
    /// Argumento concreto que avisa, sin su valor.
    pub argumento: String,
}

/// El juicio de un valor de `PodmanArgs=`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JuicioPodmanArgs {
    /// Riesgos que bloquean la limpieza.
    pub riesgos: Vec<RiesgoLimpieza>,
    /// Avisos que se enseñan sin bloquear.
    pub avisos: Vec<AvisoLimpieza>,
}

const INTERRUPTORES: [&str; 5] = [
    "--init",
    "--oom-kill-disable",
    "--read-only",
    "--tty",
    "--interactive",
];

const CAPACIDADES: [&str; 41] = [
    "AUDIT_CONTROL",
    "AUDIT_READ",
    "AUDIT_WRITE",
    "BLOCK_SUSPEND",
    "BPF",
    "CHECKPOINT_RESTORE",
    "CHOWN",
    "DAC_OVERRIDE",
    "DAC_READ_SEARCH",
    "FOWNER",
    "FSETID",
    "IPC_LOCK",
    "IPC_OWNER",
    "KILL",
    "LEASE",
    "LINUX_IMMUTABLE",
    "MAC_ADMIN",
    "MAC_OVERRIDE",
    "MKNOD",
    "NET_ADMIN",
    "NET_BIND_SERVICE",
    "NET_BROADCAST",
    "NET_RAW",
    "PERFMON",
    "SETFCAP",
    "SETGID",
    "SETPCAP",
    "SETUID",
    "SYS_ADMIN",
    "SYS_BOOT",
    "SYS_CHROOT",
    "SYS_MODULE",
    "SYS_NICE",
    "SYS_PACCT",
    "SYS_PTRACE",
    "SYS_RAWIO",
    "SYS_RESOURCE",
    "SYS_TIME",
    "SYS_TTY_CONFIG",
    "SYSLOG",
    "WAKE_ALARM",
];

const SENALES: [&str; 31] = [
    "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT", "BUS", "FPE", "KILL", "USR1", "SEGV", "USR2",
    "PIPE", "ALRM", "TERM", "STKFLT", "CHLD", "CONT", "STOP", "TSTP", "TTIN", "TTOU", "URG",
    "XCPU", "XFSZ", "VTALRM", "PROF", "WINCH", "IO", "PWR", "SYS",
];

fn riesgo(argumento: Option<String>, motivo: MotivoRiesgoLimpieza) -> RiesgoLimpieza {
    RiesgoLimpieza {
        clave: "PodmanArgs".to_owned(),
        argumento,
        motivo,
    }
}

/// Juzga un valor de `PodmanArgs=` de un `.container`.
pub fn juzgar_podman_args(valor: &str) -> JuicioPodmanArgs {
    let mut juicio = JuicioPodmanArgs::default();
    let tokens = match tokenizar(valor) {
        Ok(tokens) => tokens,
        Err(()) => {
            juicio
                .riesgos
                .push(riesgo(None, MotivoRiesgoLimpieza::TokenizacionDudosa));
            return juicio;
        }
    };

    let mut indice = 0;
    while indice < tokens.len() {
        let token = &tokens[indice];
        indice += 1;
        let Some((nombre, valor_en_linea)) = partir_argumento(token) else {
            juicio.riesgos.push(riesgo(
                nombre_visible(token),
                MotivoRiesgoLimpieza::ArgumentoNoPermitido,
            ));
            continue;
        };

        if INTERRUPTORES.contains(&nombre.as_str()) {
            if valor_en_linea.is_some() {
                juicio
                    .riesgos
                    .push(riesgo(Some(nombre), MotivoRiesgoLimpieza::ValorInvalido));
            }
            continue;
        }

        if !es_argumento_con_valor(&nombre) {
            juicio.riesgos.push(riesgo(
                Some(nombre),
                MotivoRiesgoLimpieza::ArgumentoNoPermitido,
            ));
            continue;
        }

        let valor_argumento = match valor_en_linea {
            Some(valor) => Some(valor),
            None => match tokens.get(indice) {
                Some(siguiente) if !siguiente.starts_with("--") => {
                    indice += 1;
                    Some(siguiente.clone())
                }
                _ => None,
            },
        };
        let Some(valor_argumento) = valor_argumento else {
            juicio
                .riesgos
                .push(riesgo(Some(nombre), MotivoRiesgoLimpieza::ValorInvalido));
            continue;
        };

        if !valor_valido(&nombre, &valor_argumento) {
            juicio
                .riesgos
                .push(riesgo(Some(nombre), MotivoRiesgoLimpieza::ValorInvalido));
            continue;
        }

        if nombre == "--cap-add" && capacidad_normalizada(&valor_argumento) == Some("SYS_ADMIN") {
            juicio.avisos.push(AvisoLimpieza {
                clave: "PodmanArgs".to_owned(),
                argumento: nombre,
            });
        }
    }

    juicio
}

/// Parte un token en nombre de argumento largo y valor en
/// línea. `None` si no es un argumento largo bien formado.
fn partir_argumento(token: &str) -> Option<(String, Option<String>)> {
    let resto = token.strip_prefix("--")?;
    let (nombre, valor) = match resto.split_once('=') {
        Some((nombre, valor)) => (nombre, Some(valor.to_owned())),
        None => (resto, None),
    };
    if nombre.is_empty()
        || !nombre
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        || nombre.starts_with('-')
        || nombre.ends_with('-')
    {
        return None;
    }
    Some((format!("--{nombre}"), valor))
}

/// El nombre que se puede enseñar de un token rechazado:
/// solo el argumento largo, nunca su valor ni un posicional
/// que podría ser una ruta o un secreto.
fn nombre_visible(token: &str) -> Option<String> {
    let resto = token.strip_prefix("--")?;
    let nombre: String = resto
        .chars()
        .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
        .collect();
    if nombre.is_empty() {
        None
    } else {
        Some(format!("--{nombre}"))
    }
}

fn es_argumento_con_valor(nombre: &str) -> bool {
    matches!(
        nombre,
        "--cpus"
            | "--cpu-shares"
            | "--cpu-period"
            | "--cpu-quota"
            | "--cpuset-cpus"
            | "--cpuset-mems"
            | "--memory"
            | "--memory-swap"
            | "--memory-reservation"
            | "--pids-limit"
            | "--blkio-weight"
            | "--oom-score-adj"
            | "--shm-size"
            | "--stop-timeout"
            | "--stop-signal"
            | "--health-interval"
            | "--health-timeout"
            | "--health-retries"
            | "--health-start-period"
            | "--tz"
            | "--hostname"
            | "--domainname"
            | "--cap-add"
            | "--cap-drop"
    )
}

fn valor_valido(nombre: &str, valor: &str) -> bool {
    match nombre {
        "--cpus" => decimal_no_negativo(valor),
        "--cpu-shares" | "--cpu-period" | "--stop-timeout" | "--health-retries" => {
            entero_en_rango(valor, 0, i64::MAX)
        }
        "--cpu-quota" | "--pids-limit" => entero_en_rango(valor, -1, i64::MAX),
        "--cpuset-cpus" | "--cpuset-mems" => conjunto_valido(valor),
        "--memory" | "--memory-reservation" | "--shm-size" => tamano_valido(valor, false),
        "--memory-swap" => tamano_valido(valor, true),
        "--blkio-weight" => valor == "0" || entero_en_rango(valor, 10, 1000),
        "--oom-score-adj" => entero_en_rango(valor, -1000, 1000),
        "--stop-signal" => senal_valida(valor),
        "--health-interval" | "--health-timeout" | "--health-start-period" => {
            duracion_valida(valor)
        }
        "--tz" => zona_valida(valor),
        "--hostname" | "--domainname" => nombre_dns_valido(valor),
        "--cap-add" => capacidad_normalizada(valor).is_some(),
        // Soltar todas no añade frontera; añadirlas sí.
        "--cap-drop" => valor.eq_ignore_ascii_case("ALL") || capacidad_normalizada(valor).is_some(),
        _ => false,
    }
}

/// Entero estricto: signo menos opcional y dígitos, sin
/// más, espacios ni sufijos.
fn entero(valor: &str) -> Option<i64> {
    let digitos = valor.strip_prefix('-').unwrap_or(valor);
    if digitos.is_empty() || !digitos.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    valor.parse().ok()
}

fn entero_en_rango(valor: &str, minimo: i64, maximo: i64) -> bool {
    entero(valor).is_some_and(|numero| (minimo..=maximo).contains(&numero))
}

/// Decimal no negativo sin exponente: la forma que un
/// límite de CPU usa de verdad, sin sorpresas de parseo.
fn decimal_no_negativo(valor: &str) -> bool {
    let (entera, fraccion) = match valor.split_once('.') {
        Some((entera, fraccion)) => (entera, Some(fraccion)),
        None => (valor, None),
    };
    let entera_valida = !entera.is_empty() && entera.chars().all(|c| c.is_ascii_digit());
    let fraccion_valida =
        fraccion.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()));
    (entera_valida || entera.is_empty() && fraccion.is_some())
        && fraccion_valida
        && valor.parse::<f64>().is_ok_and(|numero| numero.is_finite())
}

/// Lista de números y rangos crecientes: `0-3,5`.
fn conjunto_valido(valor: &str) -> bool {
    !valor.is_empty()
        && valor.split(',').all(|parte| match parte.split_once('-') {
            Some((desde, hasta)) => {
                matches!((entero(desde), entero(hasta)), (Some(d), Some(h)) if d >= 0 && d <= h)
            }
            None => entero_en_rango(parte, 0, i64::MAX),
        })
}

/// Tamaño en bytes con sufijo opcional; `-1` solo donde
/// Podman lo entiende como sin límite.
fn tamano_valido(valor: &str, admite_menos_uno: bool) -> bool {
    if admite_menos_uno && valor == "-1" {
        return true;
    }
    let corte = valor
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(valor.len());
    let (numero, sufijo) = valor.split_at(corte);
    decimal_no_negativo(numero)
        && matches!(
            sufijo.to_ascii_lowercase().as_str(),
            "" | "b" | "k" | "kb" | "kib" | "m" | "mb" | "mib" | "g" | "gb" | "gib"
        )
}

/// Duración como la entiende Podman: `0` o parejas de
/// número y unidad pegadas, sin signo.
fn duracion_valida(valor: &str) -> bool {
    if valor == "0" {
        return true;
    }
    let mut resto = valor;
    let mut parejas = 0;
    while !resto.is_empty() {
        let corte = resto
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(resto.len());
        if corte == 0 || !decimal_no_negativo(&resto[..corte]) {
            return false;
        }
        resto = &resto[corte..];
        let unidad = ["ns", "us", "ms", "s", "m", "h"]
            .iter()
            .find(|unidad| resto.starts_with(**unidad));
        let Some(unidad) = unidad else {
            return false;
        };
        resto = &resto[unidad.len()..];
        parejas += 1;
    }
    parejas > 0
}

fn senal_valida(valor: &str) -> bool {
    if entero_en_rango(valor, 1, 64) {
        return true;
    }
    let nombre = valor.strip_prefix("SIG").unwrap_or(valor);
    SENALES.contains(&nombre)
}

/// Zona horaria simple: `UTC`, `local` o ruta IANA de
/// segmentos sin puntos ni barra inicial. Una ruta de
/// archivo de zona no entra: nombra una ruta.
fn zona_valida(valor: &str) -> bool {
    if matches!(valor, "UTC" | "local") {
        return true;
    }
    !valor.is_empty()
        && valor.split('/').all(|segmento| {
            !segmento.is_empty()
                && segmento != "."
                && segmento != ".."
                && segmento
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+'))
        })
}

fn nombre_dns_valido(valor: &str) -> bool {
    !valor.is_empty()
        && valor.len() <= 253
        && valor.split('.').all(|etiqueta| {
            !etiqueta.is_empty()
                && etiqueta.len() <= 63
                && !etiqueta.starts_with('-')
                && !etiqueta.ends_with('-')
                && etiqueta
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// Capacidad individual conocida, normalizada sin prefijo
/// `CAP_`. `ALL` no es una capacidad y no normaliza.
fn capacidad_normalizada(valor: &str) -> Option<&'static str> {
    let mayusculas = valor.to_ascii_uppercase();
    let nombre = mayusculas.strip_prefix("CAP_").unwrap_or(&mayusculas);
    CAPACIDADES
        .iter()
        .find(|capacidad| **capacidad == nombre)
        .copied()
}

/// Tokenización conservadora de la lista separada por
/// espacios: tokens sin comillas o enteros entre comillas
/// simples o dobles, escapes solo de espacio, tabulador,
/// comilla o barra. Cualquier otra cosa es dudosa y quien
/// llama bloquea sin adivinar cómo lo leería el generador.
fn tokenizar(valor: &str) -> Result<Vec<String>, ()> {
    let caracteres: Vec<char> = valor.chars().collect();
    let mut tokens = Vec::new();
    let mut indice = 0;

    while indice < caracteres.len() {
        while indice < caracteres.len() && matches!(caracteres[indice], ' ' | '\t') {
            indice += 1;
        }
        if indice >= caracteres.len() {
            break;
        }

        let mut token = String::new();
        if matches!(caracteres[indice], '\'' | '"') {
            let comilla = caracteres[indice];
            indice += 1;
            loop {
                let Some(&caracter) = caracteres.get(indice) else {
                    return Err(());
                };
                indice += 1;
                match caracter {
                    c if c == comilla => break,
                    '\\' => {
                        let Some(&escapado) = caracteres.get(indice) else {
                            return Err(());
                        };
                        if escapado != comilla && escapado != '\\' {
                            return Err(());
                        }
                        token.push(escapado);
                        indice += 1;
                    }
                    '%' | '$' => return Err(()),
                    c if c.is_control() => return Err(()),
                    c => token.push(c),
                }
            }
            if indice < caracteres.len() && !matches!(caracteres[indice], ' ' | '\t') {
                return Err(());
            }
        } else {
            while indice < caracteres.len() && !matches!(caracteres[indice], ' ' | '\t') {
                let caracter = caracteres[indice];
                indice += 1;
                match caracter {
                    '\\' => {
                        let Some(&escapado) = caracteres.get(indice) else {
                            return Err(());
                        };
                        if !matches!(escapado, ' ' | '\t' | '\'' | '"' | '\\') {
                            return Err(());
                        }
                        token.push(escapado);
                        indice += 1;
                    }
                    '\'' | '"' | '%' | '$' => return Err(()),
                    c if c.is_control() => return Err(()),
                    c => token.push(c),
                }
            }
        }
        tokens.push(token);
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::{MotivoRiesgoLimpieza, juzgar_podman_args};

    fn riesgos(valor: &str) -> Vec<(Option<String>, MotivoRiesgoLimpieza)> {
        juzgar_podman_args(valor)
            .riesgos
            .into_iter()
            .map(|riesgo| (riesgo.argumento, riesgo.motivo))
            .collect()
    }

    /// Los valores reales de la casa de Lorenzo limpian.
    #[test]
    fn los_valores_reales_de_la_pasada_limpian() {
        assert!(riesgos("--init").is_empty());
        assert!(riesgos("--init --cpus=2").is_empty());
    }

    /// Cada familia permitida limpia en sus dos formas.
    #[test]
    fn las_familias_permitidas_limpian() {
        for valor in [
            "--oom-kill-disable --read-only --tty --interactive",
            "--cpus 1.5 --cpu-shares=512 --cpu-period=100000 --cpu-quota=-1",
            "--cpuset-cpus=0-3,5 --cpuset-mems 0",
            "--memory=512m --memory-swap=-1 --memory-reservation 256mb --shm-size=64mib",
            "--pids-limit=-1 --blkio-weight=500 --oom-score-adj -500",
            "--stop-timeout=10 --stop-signal=SIGTERM",
            "--health-interval=30s --health-timeout 5s --health-retries=3 --health-start-period=1m30s",
            "--tz=Europe/Madrid --hostname=web --domainname=casa.local",
            "--cap-add=NET_BIND_SERVICE --cap-drop=ALL",
            "--cap-add cap_chown --cap-drop sys_admin",
        ] {
            assert!(riesgos(valor).is_empty(), "{valor}: {:?}", riesgos(valor));
        }
    }

    /// SYS_ADMIN avisa sin bloquear, en sus formas.
    #[test]
    fn sys_admin_avisa_sin_bloquear() {
        for valor in ["--cap-add=SYS_ADMIN", "--cap-add cap_sys_admin"] {
            let juicio = juzgar_podman_args(valor);
            assert!(juicio.riesgos.is_empty(), "{valor}");
            assert_eq!(juicio.avisos.len(), 1, "{valor}");
            assert_eq!(juicio.avisos[0].argumento, "--cap-add");
        }
    }

    /// Peligrosos conocidos y desconocidos bloquean
    /// nombrados, sin enseñar su valor.
    #[test]
    fn peligrosos_y_desconocidos_bloquean_nombrados() {
        for (valor, argumento) in [
            ("--volume=datos:/data", "--volume"),
            ("--mount type=volume,source=datos", "--mount"),
            ("--network=app", "--network"),
            ("--device=/dev/kvm", "--device"),
            ("--env-file=/home/lorenzo/web.env", "--env-file"),
            ("--secret=clave", "--secret"),
            ("--privileged", "--privileged"),
            ("--user=root", "--user"),
            ("--security-opt=label=disable", "--security-opt"),
            ("--workdir=/data", "--workdir"),
            ("--ulimit=nofile=1024", "--ulimit"),
            ("--log-level=debug", "--log-level"),
            ("--argumento-del-futuro=1", "--argumento-del-futuro"),
            ("-v datos:/data", "--volume"),
        ] {
            let encontrados = riesgos(valor);
            if valor.starts_with("-v ") {
                assert!(
                    encontrados.iter().any(|(_, motivo)| {
                        *motivo == MotivoRiesgoLimpieza::ArgumentoNoPermitido
                    }),
                    "{valor}: {encontrados:?}"
                );
                continue;
            }
            assert_eq!(
                encontrados.first(),
                Some(&(
                    Some(argumento.to_owned()),
                    MotivoRiesgoLimpieza::ArgumentoNoPermitido
                )),
                "{valor}: {encontrados:?}"
            );
        }
    }

    /// Valor de forma inválida bloquea nombrando el
    /// argumento, también si falta.
    #[test]
    fn valor_invalido_bloquea_nombrado() {
        for (valor, argumento) in [
            ("--cpus=muchos", "--cpus"),
            ("--cpus=-1", "--cpus"),
            ("--memory=512xb", "--memory"),
            ("--blkio-weight=5", "--blkio-weight"),
            ("--oom-score-adj=1001", "--oom-score-adj"),
            ("--cpuset-cpus=3-1", "--cpuset-cpus"),
            ("--health-interval=30", "--health-interval"),
            ("--stop-signal=SIGINVENTADA", "--stop-signal"),
            ("--tz=/etc/localtime", "--tz"),
            ("--hostname=-web", "--hostname"),
            ("--cap-add=ALL", "--cap-add"),
            ("--cap-add=INVENTADA", "--cap-add"),
            ("--init=true", "--init"),
            ("--cpus", "--cpus"),
            ("--cpus --init", "--cpus"),
        ] {
            assert_eq!(
                riesgos(valor),
                [(
                    Some(argumento.to_owned()),
                    MotivoRiesgoLimpieza::ValorInvalido
                )],
                "{valor}"
            );
        }
    }

    /// Tokenización dudosa bloquea sin adivinar; la clara
    /// con comillas enteras o escapes simples juzga igual.
    #[test]
    fn tokenizacion_dudosa_bloquea_y_la_clara_juzga() {
        for valor in [
            "--hostname='web",
            "--hostname=web'casa'",
            "--cpus=2\\n--init",
            "--cpus=%h",
            "--hostname=$HOSTNAME",
            "'--init'extra",
        ] {
            assert_eq!(
                riesgos(valor),
                [(None, MotivoRiesgoLimpieza::TokenizacionDudosa)],
                "{valor}"
            );
        }
        assert!(riesgos("'--init' \"--cpus=2\"").is_empty());
        assert_eq!(
            riesgos("--hostname=web\\ casa"),
            [(
                Some("--hostname".to_owned()),
                MotivoRiesgoLimpieza::ValorInvalido
            )]
        );
    }

    /// Repetidos se juzgan uno a uno: el peligroso entre
    /// seguros bloquea igual.
    #[test]
    fn repetidos_se_juzgan_uno_a_uno() {
        assert!(riesgos("--init --init --cpus=1 --cpus=2").is_empty());
        assert_eq!(
            riesgos("--init --volume=datos:/data --cpus=2"),
            [(
                Some("--volume".to_owned()),
                MotivoRiesgoLimpieza::ArgumentoNoPermitido
            )]
        );
    }
}

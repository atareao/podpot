//! Ajustes y estado persistente en HOME, sin base de datos.
//!
//! Las preferencias de funcionamiento viven en
//! `settings.toml` y el estado de actualizaciones en
//! `update-state.toml`, separados porque uno lo edita
//! una persona y el otro lo escribe podpot. Los dos se
//! guardan atómicamente con permisos cerrados, con
//! huella contra cambios de fuera y sin sobrescribir un
//! archivo corrupto sin copia previa. La foto viva se
//! aplica en caliente: guardar no reinicia nada.
//!
//! Arranque y cerradura no viven aquí: puerto, hosts,
//! OIDC y secreto siguen en el Quadlet.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::editor::Huella;

/// La versión de esquema que este podpot escribe.
pub const SCHEMA_VERSION: i64 = 1;

/// Las claves conocidas de Ajustes.
const CLAVES: [&str; 10] = [
    "schema_version",
    "default_auto_update",
    "check_frequency",
    "check_time",
    "webhook_update_available",
    "webhook_url",
    "webhook_disabled",
    "rollback_window_minutes",
    "rollback_retention_days",
    "language",
];

/// Política por defecto para servicios nuevos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PoliticaDefecto {
    /// Sin autoactualización.
    None,
    /// `AutoUpdate=registry`.
    Registry,
    /// `AutoUpdate=local`.
    Local,
}

impl PoliticaDefecto {
    /// El valor en el cable y en el archivo.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Registry => "registry",
            Self::Local => "local",
        }
    }

    /// Parsea el valor del archivo o del cable.
    pub fn parse(valor: &str) -> Option<Self> {
        match valor {
            "none" => Some(Self::None),
            "registry" => Some(Self::Registry),
            "local" => Some(Self::Local),
            _ => None,
        }
    }
}

/// Frecuencia de la comprobación periódica.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FrecuenciaComprobacion {
    /// Apagada.
    Off,
    /// Cada hora.
    Hourly,
    /// Cada seis horas.
    Every6Hours,
    /// Diaria a la hora elegida.
    Daily,
    /// Semanal, el lunes a la hora elegida.
    Weekly,
}

impl FrecuenciaComprobacion {
    /// El valor en el cable y en el archivo.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Hourly => "hourly",
            Self::Every6Hours => "every_6_hours",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
        }
    }

    /// Parsea el valor del archivo o del cable.
    pub fn parse(valor: &str) -> Option<Self> {
        match valor {
            "off" => Some(Self::Off),
            "hourly" => Some(Self::Hourly),
            "every_6_hours" => Some(Self::Every6Hours),
            "daily" => Some(Self::Daily),
            "weekly" => Some(Self::Weekly),
            _ => None,
        }
    }
}

/// Preferencia de idioma del panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IdiomaAjuste {
    /// Según el navegador, solo como nacimiento.
    Auto,
    /// Español expreso.
    Es,
    /// Inglés expreso.
    En,
}

impl IdiomaAjuste {
    /// El valor en el cable y en el archivo.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Es => "es",
            Self::En => "en",
        }
    }

    /// Parsea el valor del archivo o del cable.
    pub fn parse(valor: &str) -> Option<Self> {
        match valor {
            "auto" => Some(Self::Auto),
            "es" => Some(Self::Es),
            "en" => Some(Self::En),
            _ => None,
        }
    }
}

/// Qué dice Ajustes del webhook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookAjuste {
    /// Ajustes no dice nada: manda la semilla heredada.
    SinDecir,
    /// Apagado expreso: la variable queda tapada.
    Apagado,
    /// URL declarada en Ajustes. Nunca se registra.
    Url(String),
}

/// Las preferencias de funcionamiento vigentes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ajustes {
    /// Política por defecto de servicios nuevos.
    pub default_auto_update: PoliticaDefecto,
    /// Frecuencia de comprobación periódica.
    pub check_frequency: FrecuenciaComprobacion,
    /// Hora diaria o semanal, en formato de 24 horas.
    pub check_time: String,
    /// Avisar por webhook de actualización disponible.
    pub webhook_update_available: bool,
    /// Qué dice Ajustes del webhook.
    pub webhook: WebhookAjuste,
    /// Ventana de vuelta atrás automática, en minutos.
    pub rollback_window_minutes: u32,
    /// Plazo de protección de la imagen anterior, en días.
    pub rollback_retention_days: u32,
    /// Preferencia de idioma del panel.
    pub language: IdiomaAjuste,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            default_auto_update: PoliticaDefecto::None,
            check_frequency: FrecuenciaComprobacion::Daily,
            check_time: "04:00".to_owned(),
            webhook_update_available: false,
            webhook: WebhookAjuste::SinDecir,
            rollback_window_minutes: 10,
            rollback_retention_days: 7,
            language: IdiomaAjuste::Auto,
        }
    }
}

impl Ajustes {
    /// La URL efectiva con la semilla heredada aplicada.
    pub fn webhook_efectivo<'a>(&'a self, semilla: Option<&'a str>) -> Option<&'a str> {
        match &self.webhook {
            WebhookAjuste::Url(url) => Some(url.as_str()),
            WebhookAjuste::Apagado => None,
            WebhookAjuste::SinDecir => semilla,
        }
    }
}

/// De dónde sale un valor enseñado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origen {
    /// Valor seguro de nacimiento.
    Default,
    /// Escrito en el archivo de Ajustes.
    File,
    /// Variable heredada del Quadlet.
    LegacyEnv,
}

/// Degradado de solo lectura, con el montaje que falta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Degradado {
    /// Motivo en llano.
    pub reason: String,
    /// Montaje exacto que lo resuelve.
    pub missing_mount: String,
}

/// La foto de Ajustes tal y como se enseña.
#[derive(Debug, Clone)]
pub struct FotoAjustes {
    /// Valores vigentes.
    pub ajustes: Ajustes,
    /// Origen por clave del cable.
    pub origenes: BTreeMap<String, Origen>,
    /// Claves desconocidas conservadas, por nombre.
    pub desconocidas: Vec<String>,
    /// Error del archivo al leerlo, sin publicar valores.
    pub error_archivo: Option<String>,
    /// Huella del archivo leído, para guardar sobre ella.
    pub huella: Option<Huella>,
    /// Solo lectura degradada, si la hay ahora.
    pub solo_lectura: Option<Degradado>,
    /// Avisos de resolución de rutas.
    pub avisos: Vec<String>,
    /// Ruta del archivo, si se resolvió.
    pub ruta: Option<PathBuf>,
}

/// Qué puede fallar al guardar Ajustes o estado.
#[derive(Debug)]
pub enum AjustesError {
    /// Valores inválidos, por clave.
    Invalidos(BTreeMap<String, String>),
    /// El archivo cambió fuera desde la lectura.
    Conflicto,
    /// Solo lectura degradada: falta el montaje.
    SoloLectura(Degradado),
    /// La escritura falló; el motivo no lleva la URL.
    Escritura(String),
}

impl fmt::Display for AjustesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalidos(_) => write!(f, "ajustes inválidos"),
            Self::Conflicto => write!(f, "el archivo de ajustes cambió en disco"),
            Self::SoloLectura(degradado) => write!(f, "{}", degradado.reason),
            Self::Escritura(motivo) => write!(f, "{motivo}"),
        }
    }
}

impl std::error::Error for AjustesError {}

struct InteriorAjustes {
    ajustes: Ajustes,
    origenes: BTreeMap<String, Origen>,
    desconocidas: toml::Table,
    error_archivo: Option<String>,
    huella: Option<Huella>,
    corrupto: bool,
}

/// Ajustes vivos con su archivo detrás.
pub struct AjustesEnCasa {
    ruta: Option<PathBuf>,
    semilla_webhook: Option<String>,
    avisos: Vec<String>,
    interior: Mutex<InteriorAjustes>,
    /// Generación que sube al guardar: despierta al
    /// planificador periódico sin sondeo corto.
    cambios: tokio::sync::watch::Sender<u64>,
}

impl fmt::Debug for AjustesEnCasa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Sin valores: la URL del webhook no sale por Debug.
        f.debug_struct("AjustesEnCasa")
            .field("ruta", &self.ruta)
            .finish_non_exhaustive()
    }
}

impl AjustesEnCasa {
    /// Lee el archivo si existe; corrupto no tumba nada.
    pub fn cargar(
        ruta: Option<PathBuf>,
        semilla_webhook: Option<String>,
        avisos: Vec<String>,
    ) -> Self {
        let interior = match &ruta {
            Some(ruta) => leer_ajustes(ruta, semilla_webhook.as_deref()),
            None => InteriorAjustes {
                ajustes: Ajustes::default(),
                origenes: origenes_por_defecto(semilla_webhook.as_deref()),
                desconocidas: toml::Table::new(),
                error_archivo: None,
                huella: None,
                corrupto: false,
            },
        };
        if let Some(error) = &interior.error_archivo {
            tracing::warn!(
                motivo = error.as_str(),
                "archivo de ajustes ilegible: valores seguros y error enseñado en Ajustes"
            );
        }
        let (cambios, _) = tokio::sync::watch::channel(0);
        Self {
            ruta,
            semilla_webhook,
            avisos,
            interior: Mutex::new(interior),
            cambios,
        }
    }

    /// Los valores vigentes, sin la foto entera.
    pub fn actuales(&self) -> Ajustes {
        self.interior.lock().expect("ajustes").ajustes.clone()
    }

    /// Suscripción a guardados, para recalcular la
    /// próxima comprobación periódica al momento.
    pub fn suscribir_cambios(&self) -> tokio::sync::watch::Receiver<u64> {
        self.cambios.subscribe()
    }

    /// La foto vigente para enseñar.
    pub fn foto(&self) -> FotoAjustes {
        let interior = self.interior.lock().expect("ajustes");
        FotoAjustes {
            ajustes: interior.ajustes.clone(),
            origenes: interior.origenes.clone(),
            desconocidas: interior.desconocidas.keys().cloned().collect(),
            error_archivo: interior.error_archivo.clone(),
            huella: interior.huella.clone(),
            solo_lectura: degradado_escritura(self.ruta.as_deref(), "ajustes"),
            avisos: self.avisos.clone(),
            ruta: self.ruta.clone(),
        }
    }

    /// La URL efectiva del webhook ahora mismo.
    pub fn webhook_efectivo(&self) -> Option<String> {
        let interior = self.interior.lock().expect("ajustes");
        interior
            .ajustes
            .webhook_efectivo(self.semilla_webhook.as_deref())
            .map(str::to_owned)
    }

    /// Si el candidato cambia la URL efectiva o su mando.
    ///
    /// Poner, cambiar o apagar pide reautenticación; el
    /// primer guardado que escribe el mismo valor heredado
    /// también cambia el mando, de variable a archivo, y
    /// por eso también la pide.
    pub fn cambia_webhook(&self, candidato: &Ajustes) -> bool {
        let interior = self.interior.lock().expect("ajustes");
        if interior.ajustes.webhook == candidato.webhook {
            return false;
        }
        // Sin semilla ni URL, escribir el apagado expreso
        // no crea destino de salida: no pide nada. Con
        // semilla, el primer guardado cambia el mando.
        !(interior.ajustes.webhook == WebhookAjuste::SinDecir
            && candidato.webhook == WebhookAjuste::Apagado
            && self.semilla_webhook.is_none())
    }

    /// Guarda solo el idioma sobre el conjunto vigente.
    ///
    /// La cabecera cambia de idioma sin arrastrar el
    /// resto de Ajustes ni el webhook heredado: el
    /// candidato es el conjunto actual con esa clave, y
    /// pasa por la misma atomicidad, huella y degradado.
    pub fn guardar_idioma(&self, idioma: IdiomaAjuste) -> Result<FotoAjustes, AjustesError> {
        let mut candidato = self.actuales();
        candidato.language = idioma;
        self.guardar(candidato, None)
    }

    /// Guarda el conjunto entero y lo aplica en caliente.
    pub fn guardar(
        &self,
        candidato: Ajustes,
        huella_leida: Option<&Huella>,
    ) -> Result<FotoAjustes, AjustesError> {
        validar_ajustes(&candidato)?;
        if let Some(degradado) = degradado_escritura(self.ruta.as_deref(), "ajustes") {
            return Err(AjustesError::SoloLectura(degradado));
        }
        let ruta = self.ruta.as_ref().expect("sin degradado hay ruta");
        let mut interior = self.interior.lock().expect("ajustes");

        // Conflicto por huella contra el disco de ahora: lo
        // que otra pestaña o un editor por SSH escribió no
        // se pisa en silencio.
        let en_disco = huella_en_disco(ruta);
        let esperada = huella_leida.or(interior.huella.as_ref());
        match (&en_disco, esperada) {
            (Some(actual), Some(esperada)) if !actual.coincide_con(esperada) => {
                return Err(AjustesError::Conflicto);
            }
            (Some(_), None) => return Err(AjustesError::Conflicto),
            (None, Some(_)) if interior.huella.is_some() => {
                return Err(AjustesError::Conflicto);
            }
            _ => {}
        }

        if interior.corrupto {
            copiar_corrupto(ruta)?;
        }
        let texto = serializar_ajustes(&candidato, &interior.desconocidas);
        escribir_atomico(ruta, texto.as_bytes())?;

        interior.ajustes = candidato;
        interior.origenes = origenes_de_archivo();
        interior.error_archivo = None;
        interior.corrupto = false;
        interior.huella = huella_en_disco(ruta);
        drop(interior);
        self.cambios.send_modify(|generacion| *generacion += 1);
        Ok(self.foto())
    }
}

fn origenes_por_defecto(semilla: Option<&str>) -> BTreeMap<String, Origen> {
    let mut origenes = BTreeMap::new();
    for clave in [
        "default_auto_update",
        "check_frequency",
        "check_time",
        "webhook_update_available",
        "rollback_window_minutes",
        "rollback_retention_days",
        "language",
    ] {
        origenes.insert(clave.to_owned(), Origen::Default);
    }
    origenes.insert(
        "webhook_url".to_owned(),
        if semilla.is_some() {
            Origen::LegacyEnv
        } else {
            Origen::Default
        },
    );
    origenes
}

fn origenes_de_archivo() -> BTreeMap<String, Origen> {
    let mut origenes = origenes_por_defecto(None);
    for valor in origenes.values_mut() {
        *valor = Origen::File;
    }
    origenes
}

fn leer_ajustes(ruta: &Path, semilla: Option<&str>) -> InteriorAjustes {
    let bytes = match fs::read(ruta) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return InteriorAjustes {
                ajustes: Ajustes::default(),
                origenes: origenes_por_defecto(semilla),
                desconocidas: toml::Table::new(),
                error_archivo: None,
                huella: None,
                corrupto: false,
            };
        }
        Err(_) => {
            return InteriorAjustes {
                ajustes: Ajustes::default(),
                origenes: origenes_por_defecto(semilla),
                desconocidas: toml::Table::new(),
                error_archivo: Some(
                    "no se pudo leer el archivo de ajustes: mandan los valores seguros".to_owned(),
                ),
                huella: None,
                corrupto: true,
            };
        }
    };
    let huella = Some(Huella::de_bytes(
        &bytes,
        fs::metadata(ruta).and_then(|m| m.modified()).ok(),
    ));
    let texto = match String::from_utf8(bytes) {
        Ok(texto) => texto,
        Err(_) => {
            return InteriorAjustes {
                ajustes: Ajustes::default(),
                origenes: origenes_por_defecto(semilla),
                desconocidas: toml::Table::new(),
                error_archivo: Some(
                    "el archivo de ajustes no es texto UTF-8: mandan los valores seguros"
                        .to_owned(),
                ),
                huella,
                corrupto: true,
            };
        }
    };
    let tabla: toml::Table = match texto.parse() {
        Ok(tabla) => tabla,
        Err(_) => {
            return InteriorAjustes {
                ajustes: Ajustes::default(),
                origenes: origenes_por_defecto(semilla),
                desconocidas: toml::Table::new(),
                error_archivo: Some(
                    "el archivo de ajustes no es TOML válido: mandan los valores seguros"
                        .to_owned(),
                ),
                huella,
                corrupto: true,
            };
        }
    };
    match ajustes_desde_tabla(&tabla) {
        Ok((ajustes, presentes)) => {
            let mut origenes = origenes_por_defecto(semilla);
            for clave in presentes {
                origenes.insert(clave, Origen::File);
            }
            if ajustes.webhook != WebhookAjuste::SinDecir {
                origenes.insert("webhook_url".to_owned(), Origen::File);
            }
            let desconocidas = tabla
                .into_iter()
                .filter(|(clave, _)| !CLAVES.contains(&clave.as_str()))
                .collect();
            InteriorAjustes {
                ajustes,
                origenes,
                desconocidas,
                error_archivo: None,
                huella,
                corrupto: false,
            }
        }
        Err(errores) => {
            let claves: Vec<&str> = errores.keys().map(String::as_str).collect();
            InteriorAjustes {
                ajustes: Ajustes::default(),
                origenes: origenes_por_defecto(semilla),
                desconocidas: toml::Table::new(),
                error_archivo: Some(format!(
                    "valores inválidos en el archivo de ajustes ({}): mandan los valores seguros",
                    claves.join(", ")
                )),
                huella,
                corrupto: true,
            }
        }
    }
}

fn ajustes_desde_tabla(
    tabla: &toml::Table,
) -> Result<(Ajustes, Vec<String>), BTreeMap<String, String>> {
    let mut ajustes = Ajustes::default();
    let mut presentes = Vec::new();
    let mut errores = BTreeMap::new();

    if let Some(version) = tabla.get("schema_version") {
        presentes.push("schema_version".to_owned());
        if version.as_integer() != Some(SCHEMA_VERSION) {
            errores.insert(
                "schema_version".to_owned(),
                "versión de esquema no soportada".to_owned(),
            );
        }
    }
    if let Some(valor) = tabla.get("default_auto_update") {
        presentes.push("default_auto_update".to_owned());
        match valor.as_str().and_then(PoliticaDefecto::parse) {
            Some(politica) => ajustes.default_auto_update = politica,
            None => {
                errores.insert(
                    "default_auto_update".to_owned(),
                    "se esperaba none, registry o local".to_owned(),
                );
            }
        }
    }
    if let Some(valor) = tabla.get("check_frequency") {
        presentes.push("check_frequency".to_owned());
        match valor.as_str().and_then(FrecuenciaComprobacion::parse) {
            Some(frecuencia) => ajustes.check_frequency = frecuencia,
            None => {
                errores.insert(
                    "check_frequency".to_owned(),
                    "se esperaba off, hourly, every_6_hours, daily o weekly".to_owned(),
                );
            }
        }
    }
    if let Some(valor) = tabla.get("check_time") {
        presentes.push("check_time".to_owned());
        match valor.as_str().filter(|hora| hora_valida(hora)) {
            Some(hora) => ajustes.check_time = hora.to_owned(),
            None => {
                errores.insert(
                    "check_time".to_owned(),
                    "se esperaba una hora HH:MM de 24 horas".to_owned(),
                );
            }
        }
    }
    if let Some(valor) = tabla.get("webhook_update_available") {
        presentes.push("webhook_update_available".to_owned());
        match valor.as_bool() {
            Some(activo) => ajustes.webhook_update_available = activo,
            None => {
                errores.insert(
                    "webhook_update_available".to_owned(),
                    "se esperaba true o false".to_owned(),
                );
            }
        }
    }
    let url = tabla.get("webhook_url");
    let apagado = tabla.get("webhook_disabled");
    if url.is_some() && apagado.is_some() {
        errores.insert(
            "webhook_url".to_owned(),
            "webhook_url y webhook_disabled no pueden convivir".to_owned(),
        );
    } else if let Some(valor) = url {
        presentes.push("webhook_url".to_owned());
        match valor.as_str().filter(|url| url_webhook_valida(url)) {
            Some(url) => ajustes.webhook = WebhookAjuste::Url(url.to_owned()),
            None => {
                errores.insert(
                    "webhook_url".to_owned(),
                    "se esperaba una URL http o https con host".to_owned(),
                );
            }
        }
    } else if let Some(valor) = apagado {
        presentes.push("webhook_url".to_owned());
        if valor.as_bool() == Some(true) {
            ajustes.webhook = WebhookAjuste::Apagado;
        } else {
            errores.insert(
                "webhook_disabled".to_owned(),
                "se esperaba true para apagar expresamente".to_owned(),
            );
        }
    }
    if let Some(valor) = tabla.get("rollback_window_minutes") {
        presentes.push("rollback_window_minutes".to_owned());
        match valor
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| (1..=60).contains(n))
        {
            Some(n) => ajustes.rollback_window_minutes = n,
            None => {
                errores.insert(
                    "rollback_window_minutes".to_owned(),
                    "se esperaba un entero entre 1 y 60".to_owned(),
                );
            }
        }
    }
    if let Some(valor) = tabla.get("rollback_retention_days") {
        presentes.push("rollback_retention_days".to_owned());
        match valor
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| (1..=90).contains(n))
        {
            Some(n) => ajustes.rollback_retention_days = n,
            None => {
                errores.insert(
                    "rollback_retention_days".to_owned(),
                    "se esperaba un entero entre 1 y 90".to_owned(),
                );
            }
        }
    }

    if let Some(valor) = tabla.get("language") {
        presentes.push("language".to_owned());
        match valor.as_str().and_then(IdiomaAjuste::parse) {
            Some(idioma) => ajustes.language = idioma,
            None => {
                errores.insert(
                    "language".to_owned(),
                    "se esperaba auto, es o en".to_owned(),
                );
            }
        }
    }

    if errores.is_empty() {
        Ok((ajustes, presentes))
    } else {
        Err(errores)
    }
}

fn serializar_ajustes(ajustes: &Ajustes, desconocidas: &toml::Table) -> String {
    let mut tabla = desconocidas.clone();
    tabla.insert(
        "schema_version".to_owned(),
        toml::Value::Integer(SCHEMA_VERSION),
    );
    tabla.insert(
        "default_auto_update".to_owned(),
        toml::Value::String(ajustes.default_auto_update.as_str().to_owned()),
    );
    tabla.insert(
        "check_frequency".to_owned(),
        toml::Value::String(ajustes.check_frequency.as_str().to_owned()),
    );
    tabla.insert(
        "check_time".to_owned(),
        toml::Value::String(ajustes.check_time.clone()),
    );
    tabla.insert(
        "webhook_update_available".to_owned(),
        toml::Value::Boolean(ajustes.webhook_update_available),
    );
    match &ajustes.webhook {
        WebhookAjuste::Url(url) => {
            tabla.insert("webhook_url".to_owned(), toml::Value::String(url.clone()));
        }
        WebhookAjuste::Apagado => {
            tabla.insert("webhook_disabled".to_owned(), toml::Value::Boolean(true));
        }
        WebhookAjuste::SinDecir => {}
    }
    tabla.insert(
        "rollback_window_minutes".to_owned(),
        toml::Value::Integer(i64::from(ajustes.rollback_window_minutes)),
    );
    tabla.insert(
        "rollback_retention_days".to_owned(),
        toml::Value::Integer(i64::from(ajustes.rollback_retention_days)),
    );
    tabla.insert(
        "language".to_owned(),
        toml::Value::String(ajustes.language.as_str().to_owned()),
    );
    toml::to_string(&tabla).expect("la tabla de ajustes serializa")
}

/// Valida un conjunto ya tipado, por clave.
pub fn validar_ajustes(ajustes: &Ajustes) -> Result<(), AjustesError> {
    let mut errores = BTreeMap::new();
    if !hora_valida(&ajustes.check_time) {
        errores.insert(
            "check_time".to_owned(),
            "se esperaba una hora HH:MM de 24 horas".to_owned(),
        );
    }
    if let WebhookAjuste::Url(url) = &ajustes.webhook
        && !url_webhook_valida(url)
    {
        errores.insert(
            "webhook_url".to_owned(),
            "se esperaba una URL http o https con host".to_owned(),
        );
    }
    if !(1..=60).contains(&ajustes.rollback_window_minutes) {
        errores.insert(
            "rollback_window_minutes".to_owned(),
            "se esperaba un entero entre 1 y 60".to_owned(),
        );
    }
    if !(1..=90).contains(&ajustes.rollback_retention_days) {
        errores.insert(
            "rollback_retention_days".to_owned(),
            "se esperaba un entero entre 1 y 90".to_owned(),
        );
    }
    if errores.is_empty() {
        Ok(())
    } else {
        Err(AjustesError::Invalidos(errores))
    }
}

/// Hora HH:MM de 24 horas, con dos dígitos por parte.
pub fn hora_valida(hora: &str) -> bool {
    let Some((horas, minutos)) = hora.split_once(':') else {
        return false;
    };
    horas.len() == 2
        && minutos.len() == 2
        && horas.parse::<u32>().is_ok_and(|h| h < 24)
        && minutos.parse::<u32>().is_ok_and(|m| m < 60)
}

/// URL http o https con host, como la semilla heredada.
pub fn url_webhook_valida(url: &str) -> bool {
    reqwest::Url::parse(url)
        .map(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some_and(|host| !host.is_empty())
        })
        .unwrap_or(false)
}

fn huella_en_disco(ruta: &Path) -> Option<Huella> {
    let bytes = fs::read(ruta).ok()?;
    Some(Huella::de_bytes(
        &bytes,
        fs::metadata(ruta).and_then(|m| m.modified()).ok(),
    ))
}

fn copiar_corrupto(ruta: &Path) -> Result<(), AjustesError> {
    let marca = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let copia = ruta.with_extension(format!("toml.corrupto-{marca}"));
    let bytes = fs::read(ruta)
        .map_err(|_| AjustesError::Escritura("no se pudo copiar el archivo corrupto".to_owned()))?;
    escribir_atomico(&copia, &bytes)
}

/// Escritura atómica con permisos cerrados.
///
/// Temporal en el mismo directorio, `0600`, `fsync`,
/// renombrado y `fsync` del directorio. El directorio se
/// crea `0700` solo si su padre ya existe: sin montaje
/// no se fabrica una casa efímera dentro del contenedor.
pub fn escribir_atomico(ruta: &Path, bytes: &[u8]) -> Result<(), AjustesError> {
    let directorio = ruta
        .parent()
        .ok_or_else(|| AjustesError::Escritura("ruta sin directorio".to_owned()))?;
    if !directorio.exists() {
        let padre = directorio.parent().filter(|padre| padre.exists());
        if padre.is_none() {
            return Err(AjustesError::Escritura(
                "el directorio destino no existe y no se crea una casa entera".to_owned(),
            ));
        }
        fs::create_dir(directorio).map_err(|_| {
            AjustesError::Escritura("no se pudo crear el directorio destino".to_owned())
        })?;
        fijar_permisos(directorio, 0o700);
    }
    let temporal = directorio.join(format!(
        ".{}.tmp-{}",
        ruta.file_name()
            .map(|nombre| nombre.to_string_lossy().into_owned())
            .unwrap_or_else(|| "podpot".to_owned()),
        std::process::id()
    ));
    let resultado = (|| -> Result<(), AjustesError> {
        let mut opciones = fs::OpenOptions::new();
        opciones.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opciones.mode(0o600);
        }
        let mut archivo = opciones.open(&temporal).map_err(|_| {
            AjustesError::Escritura("no se pudo abrir el temporal de guardado".to_owned())
        })?;
        archivo
            .write_all(bytes)
            .and_then(|_| archivo.sync_all())
            .map_err(|_| AjustesError::Escritura("no se pudo escribir el temporal".to_owned()))?;
        drop(archivo);
        fijar_permisos(&temporal, 0o600);
        fs::rename(&temporal, ruta)
            .map_err(|_| AjustesError::Escritura("no se pudo renombrar el temporal".to_owned()))?;
        if let Ok(dir) = fs::File::open(directorio) {
            let _ = dir.sync_all();
        }
        Ok(())
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(&temporal);
    }
    resultado
}

fn fijar_permisos(ruta: &Path, modo: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(ruta, fs::Permissions::from_mode(modo));
    }
    #[cfg(not(unix))]
    let _ = (ruta, modo);
}

fn escribible(ruta: &Path) -> bool {
    let Ok(metadatos) = fs::metadata(ruta) else {
        return false;
    };
    if metadatos.permissions().readonly() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadatos.permissions().mode() & 0o222 != 0
    }
    #[cfg(not(unix))]
    true
}

/// El montaje exacto que falta para un directorio: el
/// despliegue completo monta HOME entero, así que si el
/// directorio cuelga de un HOME reconocible el remedio es
/// ese montaje; si XDG absoluto lo llevó a otro sitio, el
/// remedio es el montaje exacto de ese directorio.
fn montaje_que_falta(directorio: &Path) -> String {
    for cola in [".config/podpot", ".local/state/podpot"] {
        if let Some(home) = directorio
            .to_str()
            .and_then(|ruta| ruta.strip_suffix(cola))
            .map(|home| home.trim_end_matches('/'))
            .filter(|home| !home.is_empty())
        {
            return format!("Volume={home}:{home}");
        }
    }
    format!("Volume={0}:{0}", directorio.display())
}

/// Degradado de escritura para una ruta, si lo hay.
pub fn degradado_escritura(ruta: Option<&Path>, que: &str) -> Option<Degradado> {
    let Some(ruta) = ruta else {
        return Some(Degradado {
            reason: format!("no se pudo resolver dónde guardar {que}: falta HOME o XDG absoluto"),
            missing_mount: "Volume=%h:%h".to_owned(),
        });
    };
    let directorio = ruta.parent().unwrap_or(ruta);
    let montaje = montaje_que_falta(directorio);
    if ruta.exists() && !escribible(ruta) {
        return Some(Degradado {
            reason: format!("el archivo de {que} no se puede escribir"),
            missing_mount: montaje,
        });
    }
    if directorio.exists() {
        if escribible(directorio) {
            None
        } else {
            Some(Degradado {
                reason: format!("el directorio de {que} no se puede escribir"),
                missing_mount: montaje,
            })
        }
    } else if directorio
        .parent()
        .is_some_and(|padre| padre.exists() && escribible(padre))
    {
        None
    } else {
        Some(Degradado {
            reason: format!("el directorio de {que} no es alcanzable"),
            missing_mount: montaje,
        })
    }
}

/// Estado de actualizaciones persistente.
///
/// Esquema versionado con última comprobación, resultado
/// por servicio e imagen anterior y candidata anotadas
/// antes de actualizar; lectura que no tumba el arranque
/// y guardado serializado con huella.
pub struct EstadoActualizaciones {
    ruta: Option<PathBuf>,
    interior: Mutex<InteriorEstado>,
    /// Generación que sube al anotar: el planificador
    /// recalcula desde la última comprobación persistida.
    cambios: tokio::sync::watch::Sender<u64>,
}

struct InteriorEstado {
    tabla: toml::Table,
    error_archivo: Option<String>,
    huella: Option<Huella>,
    corrupto: bool,
}

impl fmt::Debug for EstadoActualizaciones {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EstadoActualizaciones")
            .field("ruta", &self.ruta)
            .finish_non_exhaustive()
    }
}

/// Resumen del estado para enseñar en Ajustes.
#[derive(Debug, Clone, Serialize)]
pub struct ResumenEstado {
    /// Ruta del archivo, si se resolvió.
    pub path: Option<String>,
    /// Solo lectura degradada, si la hay.
    pub read_only: Option<Degradado>,
    /// Error del archivo al leerlo.
    pub file_error: Option<String>,
    /// Servicios con estado anotado.
    pub services: usize,
}

impl EstadoActualizaciones {
    /// Lee el estado si existe; corrupto no tumba nada.
    pub fn cargar(ruta: Option<PathBuf>) -> Self {
        let interior = match &ruta {
            Some(ruta) => leer_estado(ruta),
            None => InteriorEstado {
                tabla: tabla_estado_vacia(),
                error_archivo: None,
                huella: None,
                corrupto: false,
            },
        };
        if let Some(error) = &interior.error_archivo {
            tracing::warn!(
                motivo = error.as_str(),
                "archivo de estado de actualizaciones ilegible"
            );
        }
        let (cambios, _) = tokio::sync::watch::channel(0);
        Self {
            ruta,
            interior: Mutex::new(interior),
            cambios,
        }
    }

    /// Suscripción a anotaciones del estado.
    pub fn suscribir_cambios(&self) -> tokio::sync::watch::Receiver<u64> {
        self.cambios.subscribe()
    }

    /// Si el estado es ilegible: copia previa al guardar
    /// y limpieza bloqueando imágenes mientras tanto.
    pub fn ilegible(&self) -> bool {
        let interior = self.interior.lock().expect("estado");
        interior.corrupto || interior.error_archivo.is_some()
    }

    /// El resumen para la vista de Ajustes.
    pub fn resumen(&self) -> ResumenEstado {
        let interior = self.interior.lock().expect("estado");
        ResumenEstado {
            path: self.ruta.as_ref().map(|ruta| ruta.display().to_string()),
            read_only: degradado_escritura(self.ruta.as_deref(), "estado"),
            file_error: interior.error_archivo.clone(),
            services: interior
                .tabla
                .get("services")
                .and_then(|valor| valor.as_table())
                .map(|tabla| tabla.len())
                .unwrap_or(0),
        }
    }

    /// Guarda la tabla entera con huella y copia si corrupto.
    pub fn guardar_tabla(
        &self,
        tabla: toml::Table,
        huella_leida: Option<&Huella>,
    ) -> Result<(), AjustesError> {
        self.escribir(tabla, huella_leida)
    }

    /// Muta la tabla bajo el mismo candado que comprueba
    /// la huella y escribe: anotar anterior, comprobar y
    /// guardar el digest avisado no se pisan claves entre
    /// sí, y lo desconocido se conserva.
    pub fn mutar<T>(&self, mutador: impl FnOnce(&mut toml::Table) -> T) -> Result<T, AjustesError> {
        if let Some(degradado) = degradado_escritura(self.ruta.as_deref(), "estado") {
            return Err(AjustesError::SoloLectura(degradado));
        }
        let ruta = self.ruta.as_ref().expect("sin degradado hay ruta");
        let mut interior = self.interior.lock().expect("estado");
        let en_disco = huella_en_disco(ruta);
        match (&en_disco, interior.huella.as_ref()) {
            (Some(actual), Some(esperada)) if !actual.coincide_con(esperada) => {
                return Err(AjustesError::Conflicto);
            }
            (Some(_), None) => return Err(AjustesError::Conflicto),
            _ => {}
        }
        if interior.corrupto {
            copiar_corrupto(ruta)?;
        }
        let mut tabla = interior.tabla.clone();
        tabla.insert(
            "schema_version".to_owned(),
            toml::Value::Integer(SCHEMA_VERSION),
        );
        let salida = mutador(&mut tabla);
        let texto = toml::to_string(&tabla)
            .map_err(|_| AjustesError::Escritura("el estado no serializa".to_owned()))?;
        escribir_atomico(ruta, texto.as_bytes())?;
        interior.tabla = tabla;
        interior.error_archivo = None;
        interior.corrupto = false;
        interior.huella = huella_en_disco(ruta);
        drop(interior);
        self.cambios.send_modify(|generacion| *generacion += 1);
        Ok(salida)
    }

    fn escribir(
        &self,
        tabla: toml::Table,
        huella_leida: Option<&Huella>,
    ) -> Result<(), AjustesError> {
        if let Some(degradado) = degradado_escritura(self.ruta.as_deref(), "estado") {
            return Err(AjustesError::SoloLectura(degradado));
        }
        let ruta = self.ruta.as_ref().expect("sin degradado hay ruta");
        let mut interior = self.interior.lock().expect("estado");
        let en_disco = huella_en_disco(ruta);
        let esperada = huella_leida.or(interior.huella.as_ref());
        match (&en_disco, esperada) {
            (Some(actual), Some(esperada)) if !actual.coincide_con(esperada) => {
                return Err(AjustesError::Conflicto);
            }
            (Some(_), None) => return Err(AjustesError::Conflicto),
            _ => {}
        }
        if interior.corrupto {
            copiar_corrupto(ruta)?;
        }
        let texto = toml::to_string(&tabla)
            .map_err(|_| AjustesError::Escritura("el estado no serializa".to_owned()))?;
        escribir_atomico(ruta, texto.as_bytes())?;
        interior.tabla = tabla;
        interior.error_archivo = None;
        interior.corrupto = false;
        interior.huella = huella_en_disco(ruta);
        drop(interior);
        self.cambios.send_modify(|generacion| *generacion += 1);
        Ok(())
    }

    /// La tabla vigente, para quien escriba encima.
    pub fn tabla(&self) -> toml::Table {
        self.interior.lock().expect("estado").tabla.clone()
    }
}

fn tabla_estado_vacia() -> toml::Table {
    let mut tabla = toml::Table::new();
    tabla.insert(
        "schema_version".to_owned(),
        toml::Value::Integer(SCHEMA_VERSION),
    );
    tabla
}

fn leer_estado(ruta: &Path) -> InteriorEstado {
    let bytes = match fs::read(ruta) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return InteriorEstado {
                tabla: tabla_estado_vacia(),
                error_archivo: None,
                huella: None,
                corrupto: false,
            };
        }
        Err(_) => {
            return InteriorEstado {
                tabla: tabla_estado_vacia(),
                error_archivo: Some("no se pudo leer el estado de actualizaciones".to_owned()),
                huella: None,
                corrupto: true,
            };
        }
    };
    let huella = Some(Huella::de_bytes(
        &bytes,
        fs::metadata(ruta).and_then(|m| m.modified()).ok(),
    ));
    let tabla = String::from_utf8(bytes)
        .ok()
        .and_then(|texto| texto.parse::<toml::Table>().ok())
        .filter(|tabla| {
            tabla.get("schema_version").and_then(|v| v.as_integer()) == Some(SCHEMA_VERSION)
        });
    match tabla {
        Some(tabla) => InteriorEstado {
            tabla,
            error_archivo: None,
            huella,
            corrupto: false,
        },
        None => InteriorEstado {
            tabla: tabla_estado_vacia(),
            error_archivo: Some(
                "el estado de actualizaciones no es TOML válido de la versión conocida".to_owned(),
            ),
            huella,
            corrupto: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ruta_en(dir: &tempfile::TempDir, nombre: &str) -> PathBuf {
        dir.path().join("podpot").join(nombre)
    }

    #[test]
    fn guardar_sobrevive_y_conserva_desconocidas() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = ruta_en(&dir, "settings.toml");
        fs::create_dir_all(ruta.parent().expect("padre")).expect("directorio");
        fs::write(&ruta, "schema_version = 1\nclave_futura = 7\n").expect("fixture");

        let ajustes = AjustesEnCasa::cargar(Some(ruta.clone()), None, Vec::new());
        let foto = ajustes.foto();
        assert_eq!(foto.desconocidas, ["clave_futura"]);

        let mut candidato = foto.ajustes.clone();
        candidato.default_auto_update = PoliticaDefecto::Registry;
        candidato.webhook = WebhookAjuste::Url("https://example.test/hook".to_owned());
        let guardada = ajustes
            .guardar(candidato, foto.huella.as_ref())
            .expect("guardar");
        assert_eq!(guardada.origenes["webhook_url"], Origen::File);

        let releido = AjustesEnCasa::cargar(Some(ruta.clone()), None, Vec::new());
        let foto = releido.foto();
        assert_eq!(foto.ajustes.default_auto_update, PoliticaDefecto::Registry);
        assert_eq!(
            foto.ajustes.webhook,
            WebhookAjuste::Url("https://example.test/hook".to_owned())
        );
        assert_eq!(foto.desconocidas, ["clave_futura"]);
        let texto = fs::read_to_string(&ruta).expect("archivo");
        assert!(texto.contains("clave_futura = 7"), "{texto}");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = fs::metadata(&ruta).expect("metadatos").permissions().mode() & 0o777;
            assert_eq!(modo, 0o600);
        }
    }

    #[test]
    fn corrupto_no_se_sobrescribe_sin_copia() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = ruta_en(&dir, "settings.toml");
        fs::create_dir_all(ruta.parent().expect("padre")).expect("directorio");
        fs::write(&ruta, "esto no es = = toml").expect("fixture");

        let ajustes = AjustesEnCasa::cargar(Some(ruta.clone()), None, Vec::new());
        let foto = ajustes.foto();
        assert!(foto.error_archivo.is_some());
        assert_eq!(foto.ajustes, Ajustes::default());

        ajustes
            .guardar(Ajustes::default(), foto.huella.as_ref())
            .expect("guardar sobre corrupto con copia");
        let copias: Vec<_> = fs::read_dir(ruta.parent().expect("padre"))
            .expect("directorio")
            .filter_map(|entrada| entrada.ok())
            .filter(|entrada| entrada.file_name().to_string_lossy().contains("corrupto-"))
            .collect();
        assert_eq!(copias.len(), 1);
        assert_eq!(
            fs::read_to_string(copias[0].path()).expect("copia"),
            "esto no es = = toml"
        );
    }

    #[test]
    fn invalido_se_rechaza_entero_y_conflicto_bloquea() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = ruta_en(&dir, "settings.toml");
        let ajustes = AjustesEnCasa::cargar(Some(ruta.clone()), None, Vec::new());
        let candidato = Ajustes {
            check_time: "25:99".to_owned(),
            rollback_window_minutes: 0,
            ..Ajustes::default()
        };
        match ajustes.guardar(candidato, None) {
            Err(AjustesError::Invalidos(errores)) => {
                assert!(errores.contains_key("check_time"));
                assert!(errores.contains_key("rollback_window_minutes"));
            }
            otro => panic!("se esperaba rechazo por clave: {otro:?}"),
        }
        assert!(!ruta.exists(), "nada se escribió");

        let foto = ajustes
            .guardar(Ajustes::default(), None)
            .expect("primer guardado");
        fs::write(&ruta, "schema_version = 1\n").expect("cambio de fuera");
        match ajustes.guardar(Ajustes::default(), foto.huella.as_ref()) {
            Err(AjustesError::Conflicto) => {}
            otro => panic!("se esperaba conflicto: {otro:?}"),
        }
    }

    #[test]
    fn la_semilla_heredada_manda_hasta_que_ajustes_dice() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = ruta_en(&dir, "settings.toml");
        let semilla = Some("https://example.test/heredado".to_owned());
        let ajustes = AjustesEnCasa::cargar(Some(ruta.clone()), semilla.clone(), Vec::new());
        assert_eq!(
            ajustes.webhook_efectivo().as_deref(),
            Some("https://example.test/heredado")
        );
        assert_eq!(ajustes.foto().origenes["webhook_url"], Origen::LegacyEnv);

        let candidato = Ajustes {
            webhook: WebhookAjuste::Apagado,
            ..Ajustes::default()
        };
        assert!(ajustes.cambia_webhook(&candidato));
        ajustes.guardar(candidato, None).expect("apagar");
        assert_eq!(ajustes.webhook_efectivo(), None);

        let releido = AjustesEnCasa::cargar(Some(ruta), semilla, Vec::new());
        assert_eq!(releido.webhook_efectivo(), None);
        assert_eq!(releido.foto().origenes["webhook_url"], Origen::File);
    }

    #[test]
    fn idioma_sobrevive_y_valor_invalido_manda_seguro() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = ruta_en(&dir, "settings.toml");
        let ajustes = AjustesEnCasa::cargar(Some(ruta.clone()), None, Vec::new());
        assert_eq!(ajustes.foto().ajustes.language, IdiomaAjuste::Auto);
        assert_eq!(ajustes.foto().origenes["language"], Origen::Default);

        let foto = ajustes
            .guardar_idioma(IdiomaAjuste::En)
            .expect("guardar idioma");
        assert_eq!(foto.origenes["language"], Origen::File);
        let releido = AjustesEnCasa::cargar(Some(ruta.clone()), None, Vec::new());
        assert_eq!(releido.foto().ajustes.language, IdiomaAjuste::En);
        assert!(
            fs::read_to_string(&ruta)
                .expect("archivo")
                .contains("language = \"en\"")
        );

        fs::write(&ruta, "schema_version = 1\nlanguage = \"fr\"\n").expect("inválido");
        let releido = AjustesEnCasa::cargar(Some(ruta), None, Vec::new());
        assert_eq!(releido.foto().ajustes, Ajustes::default());
        assert!(releido.foto().error_archivo.is_some());
    }

    #[test]
    fn sin_ruta_es_solo_lectura_con_montaje() {
        let ajustes = AjustesEnCasa::cargar(None, None, Vec::new());
        let foto = ajustes.foto();
        let degradado = foto.solo_lectura.expect("degradado");
        assert_eq!(degradado.missing_mount, "Volume=%h:%h");
        match ajustes.guardar(Ajustes::default(), None) {
            Err(AjustesError::SoloLectura(_)) => {}
            otro => panic!("se esperaba solo lectura: {otro:?}"),
        }
    }

    #[test]
    fn sin_home_alcanzable_el_remedio_es_el_montaje_de_home() {
        // El despliegue completo monta HOME entero: el
        // degradado nombra ese montaje, no el subdirectorio
        // mínimo que el ejemplo ya no trae.
        let ruta = Path::new("/no-existe-podpot/.config/podpot/settings.toml");
        let degradado = degradado_escritura(Some(ruta), "ajustes").expect("degradado");
        assert_eq!(
            degradado.missing_mount,
            "Volume=/no-existe-podpot:/no-existe-podpot"
        );
        // XDG absoluto fuera de HOME: el remedio sigue
        // siendo el montaje exacto de ese directorio.
        let ruta = Path::new("/no-existe-podpot/xdg/podpot/settings.toml");
        let degradado = degradado_escritura(Some(ruta), "ajustes").expect("degradado");
        assert_eq!(
            degradado.missing_mount,
            "Volume=/no-existe-podpot/xdg/podpot:/no-existe-podpot/xdg/podpot"
        );
    }

    #[test]
    fn el_estado_vacio_guarda_y_relee() {
        let dir = tempfile::tempdir().expect("temporal");
        let ruta = ruta_en(&dir, "update-state.toml");
        let estado = EstadoActualizaciones::cargar(Some(ruta.clone()));
        assert_eq!(estado.resumen().services, 0);
        estado
            .guardar_tabla(estado.tabla(), None)
            .expect("guardar estado vacío");
        let releido = EstadoActualizaciones::cargar(Some(ruta));
        assert!(releido.resumen().file_error.is_none());
        assert_eq!(releido.tabla()["schema_version"].as_integer(), Some(1));
    }
}

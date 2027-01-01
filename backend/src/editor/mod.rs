//! El guardado seguro de Quadlets como texto entero.
//!
//! El pipeline que la fase 2 pone debajo del editor: abrir devuelve
//! el texto con su huella, guardar valida con el generador en
//! contexto antes de tocar el archivo, copia la versión anterior
//! fuera de la raíz, bloquea el conflicto en disco enseñando lo que
//! hay, escribe atómicamente y recarga sin reiniciar. Restaurar una
//! copia pasa por el mismo camino. Un archivo referenciado resuelto
//! contra el modelo usa la misma red sin generador ni recarga, sobre
//! la ruta real de su destino.
//!
//! Es la única vía de escritura de Quadlets: la tipada con su guarda
//! canónica murió cuando el editor llegó al panel.

pub mod copias;
pub mod etiqueta;
pub mod generador;
pub mod politica;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::modelo::ReferenciadoResuelto;
use crate::quadlet::{Quadlet, QuadletError, QuadletKind, store};
use crate::systemd::{SystemdClient, SystemdError};
use copias::CopiaInfo;
use generador::{EstadoGenerador, ValidadorQuadlet};

/// El límite de edición: 1 MiB de contenido.
pub const LIMITE_EDICION: u64 = 1024 * 1024;

/// El límite de copia previa al borrar: 64 MiB de bytes.
///
/// Borrar no es editar: un archivo mayor que el límite de edición o
/// no UTF-8 también se retira con su copia de bytes. La valla existe
/// para que un archivo desbocado no llene el disco de copias; por
/// encima, el borrado se bloquea con el motivo y se retira a mano.
pub const LIMITE_COPIA_BORRADO: u64 = 64 * 1024 * 1024;

/// La huella de un contenido en disco: tamaño, fecha y resumen.
///
/// El conflicto se juzga por tamaño y resumen: el mismo contenido
/// reescrito no es conflicto y un cambio con la misma fecha sí lo es.
/// La fecha viaja para enseñarla, no para juzgar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Huella {
    /// El tamaño en bytes.
    pub size: u64,
    /// La fecha de modificación en segundos, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub modified_at: Option<u64>,
    /// El resumen del contenido en hexadecimal.
    pub digest: String,
}

impl Huella {
    /// La huella de un contenido con su fecha si se conoce.
    pub fn de(contenido: &str, modificado: Option<SystemTime>) -> Self {
        Self::de_bytes(contenido.as_bytes(), modificado)
    }

    /// La huella de unos bytes con su fecha si se conoce.
    pub fn de_bytes(contenido: &[u8], modificado: Option<SystemTime>) -> Self {
        Self {
            size: contenido.len() as u64,
            modified_at: modificado
                .and_then(|fecha| fecha.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|duracion| duracion.as_secs()),
            digest: resumen(contenido),
        }
    }

    /// Si dos huellas dicen el mismo contenido.
    pub fn coincide_con(&self, otra: &Huella) -> bool {
        self.size == otra.size && self.digest == otra.digest
    }
}

/// El resumen de un contenido: FNV-1a de 128 bits en hexadecimal.
///
/// Determinista entre arranques y suficiente para detectar el cambio
/// ajeno accidental, que es el conflicto que se caza. No es una firma
/// y no se presenta como tal.
pub fn resumen(bytes: &[u8]) -> String {
    const BASE: u128 = 144_066_263_297_769_815_596_495_629_667_062_367_629;
    const PRIMO: u128 = 309_485_009_821_345_068_724_781_371;

    let mut valor = BASE;
    for byte in bytes {
        valor ^= u128::from(*byte);
        valor = valor.wrapping_mul(PRIMO);
    }
    format!("{valor:032x}")
}

/// El detalle de una escritura de política parcial.
#[derive(Debug)]
pub struct ParcialPoliticaDetalle {
    /// El archivo cuya escritura falló.
    pub fallo: String,
    /// Por qué falló, sin rutas del despliegue.
    pub motivo: String,
    /// Archivos escritos y restaurados.
    pub restaurados: Vec<String>,
    /// Archivos escritos que no se pudieron restaurar.
    pub no_restaurados: Vec<String>,
    /// Las copias previas creadas, por archivo.
    pub copias: Vec<(String, String)>,
}

/// Todo lo que puede pasar en el pipeline de guardado seguro.
#[derive(Debug, thiserror::Error)]
pub enum EditorError {
    /// La identidad gobernada o la escritura de la casa falló.
    #[error(transparent)]
    Quadlet(#[from] QuadletError),

    /// El archivo cambió en disco desde que se abrió.
    #[error("el archivo cambió en disco desde que se abrió")]
    Conflicto {
        /// El contenido actual en disco, para enseñar la diferencia.
        actual: String,
        /// La huella actual, para reintentar sobre ella.
        huella: Box<Huella>,
    },

    /// El generador rechazó el candidato.
    #[error("el generador Quadlet rechazó el contenido")]
    NoValida {
        /// La salida recortada del generador.
        salida: String,
        /// El archivo del conjunto que no validó, si se sabe.
        file_name: Option<String>,
    },

    /// No hay generador que juzgue: no se guarda.
    #[error("{motivo}")]
    GeneradorNoAlcanzable {
        /// Por qué no está alcanzable y qué montar.
        motivo: String,
        /// La ruta declarada que falta, si se declaró.
        ruta: Option<PathBuf>,
        /// Las rutas buscadas.
        buscadas: Vec<PathBuf>,
    },

    /// Sin copia previa posible no hay guardado.
    #[error("{motivo}")]
    CopiaImposible {
        /// Por qué no se pudo copiar.
        motivo: String,
    },

    /// La recarga falló con el archivo ya guardado.
    #[error("el archivo quedó guardado pero la recarga de systemd falló: {causa}")]
    RecargaFallida {
        /// La copia previa para restaurar, si la hubo.
        copia: Option<String>,
        /// La huella del contenido ya guardado.
        huella: Box<Huella>,
        /// El fallo de systemd.
        #[source]
        causa: Box<SystemdError>,
    },

    /// El contenido no cabe en el límite de edición.
    #[error("el contenido ocupa {tamano} bytes y el límite de edición es {limite}")]
    ContenidoDemasiadoGrande {
        /// El tamaño que no cabe.
        tamano: u64,
        /// El límite de edición.
        limite: u64,
    },

    /// Lo que hay en la raíz no es un archivo regular gobernable.
    #[error("{file_name} no es un archivo regular en la raíz de Quadlets")]
    NoEsArchivoRegular {
        /// El nombre pedido.
        file_name: String,
    },

    /// El archivo no es texto UTF-8.
    #[error("{file_name} no es texto UTF-8")]
    NoUtf8 {
        /// El nombre pedido.
        file_name: String,
    },

    /// La copia pedida no existe o no es de este archivo.
    #[error("la copia previa no existe para este archivo")]
    CopiaNoEncontrada,

    /// La copia existe pero no se puede restaurar como texto.
    #[error("{motivo}")]
    CopiaInvalida {
        /// Por qué la copia no vale.
        motivo: String,
    },

    /// La tripleta entidad, clave y valor no declara ningún
    /// referenciado: no se lee nada.
    #[error("ningún archivo descubierto declara ese referenciado")]
    ReferenciaNoEncontrada,

    /// El referenciado está declarado pero no es editable.
    #[error("{motivo}")]
    ReferenciaNoEditable {
        /// Por qué no es editable, en lenguaje llano.
        motivo: String,
        /// Ruta resuelta, si se pudo expandir.
        ruta: Option<String>,
        /// Montaje exacto que falta, si procede.
        montaje: Option<String>,
    },

    /// Mover o renombrar se bloquea antes de tocar disco: nombre
    /// destino inválido, etiqueta ambigua o membresía que ya no es
    /// la del plan.
    #[error("{motivo}")]
    BloqueoEtiqueta {
        /// El archivo que bloquea, si es uno concreto.
        file_name: Option<String>,
        /// Por qué se bloquea, en lenguaje llano.
        motivo: String,
    },

    /// Un archivo del conjunto cambió desde el plan: no se escribe
    /// ninguno y se nombra el que entró en conflicto.
    #[error("{file_name} cambió en disco desde el plan: no se escribió ningún archivo")]
    ConflictoConjunto {
        /// El archivo en conflicto.
        file_name: String,
        /// Por qué no casa con el plan.
        motivo: String,
        /// Su huella actual, para volver a pedir el plan.
        huella: Box<Huella>,
    },

    /// La escritura múltiple falló a mitad: lo escrito se restauró
    /// —o se intentó— y el parcial se dice con su lista exacta.
    #[error(
        "la escritura quedó parcial al fallar {fallo}: restaurados {restaurados:?},          sin restaurar {no_restaurados:?}"
    )]
    ParcialEtiqueta {
        /// El archivo cuya escritura falló.
        fallo: String,
        /// Por qué falló, sin rutas del despliegue.
        motivo: String,
        /// Archivos escritos y restaurados a su contenido anterior.
        restaurados: Vec<String>,
        /// Archivos escritos que no se pudieron restaurar.
        no_restaurados: Vec<String>,
        /// Las copias previas creadas, por archivo.
        copias: Vec<(String, String)>,
    },

    /// Cambiar la política se bloquea antes de tocar
    /// disco: clave ambigua, archivo inválido o
    /// membresía que ya no es la del plan.
    #[error("{motivo}")]
    BloqueoPolitica {
        /// El archivo que bloquea, si es uno concreto.
        file_name: Option<String>,
        /// Por qué se bloquea, en lenguaje llano.
        motivo: String,
    },

    /// La escritura de política falló a mitad en modo
    /// estricto: lo escrito se restauró —o se intentó—
    /// y el parcial se dice con su lista exacta. En
    /// caja para que el error entero no pese en cada
    /// `Result`.
    #[error(
        "la escritura de política quedó parcial al fallar {}: restaurados {:?}, sin restaurar {:?}",
        .0.fallo, .0.restaurados, .0.no_restaurados
    )]
    ParcialPolitica(Box<ParcialPoliticaDetalle>),

    /// La recarga falló con los archivos del conjunto ya escritos.
    #[error("los archivos quedaron escritos pero la recarga de systemd falló: {causa}")]
    RecargaFallidaConjunto {
        /// Las copias previas para restaurar, por archivo.
        copias: Vec<(String, String)>,
        /// El fallo de systemd.
        #[source]
        causa: Box<SystemdError>,
    },

    /// Borrar se bloquea antes de tocar nada: referencia que lo usa,
    /// protección, membresía que ya no es la del plan o nombre de
    /// volumen que no casa. El detalle dice quién y por qué.
    #[error("{motivo}")]
    BloqueoBorrado {
        /// El archivo que bloquea, si es uno concreto.
        file_name: Option<String>,
        /// Por qué se bloquea, en lenguaje llano.
        motivo: String,
        /// Quién usa el recurso bloqueado, si el bloqueo es por uso.
        usados: Vec<UsoQueBloquea>,
    },

    /// Borrar archivos falló a mitad: lo borrado y lo que queda se
    /// listan con sus copias y si la recarga llegó a pedirse. En
    /// caja para que el error entero no pese en cada `Result`.
    #[error("el borrado quedó parcial: {0:?}")]
    ParcialBorrado(Box<ParcialDeBorrado>),

    /// La recarga falló con los archivos ya borrados.
    #[error("los archivos quedaron borrados pero la recarga de systemd falló: {causa}")]
    RecargaFallidaBorrado {
        /// Archivos ya borrados.
        borrados: Vec<String>,
        /// Las copias previas, por archivo.
        copias: Vec<(String, String)>,
        /// El fallo de systemd.
        #[source]
        causa: Box<SystemdError>,
    },
}

/// El detalle de un borrado de archivos que quedó a mitad.
#[derive(Debug)]
pub struct ParcialDeBorrado {
    /// El archivo cuyo borrado falló.
    pub fallo: String,
    /// Por qué falló, sin rutas del despliegue.
    pub motivo: String,
    /// Archivos ya borrados.
    pub borrados: Vec<String>,
    /// Archivos que quedan en disco.
    pub quedan: Vec<String>,
    /// Las copias previas creadas, por archivo.
    pub copias: Vec<(String, String)>,
    /// Si la recarga se pidió para que systemd olvide lo borrado.
    pub recargada: bool,
}

/// Quién usa un recurso cuyo borrado se bloquea.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsoQueBloquea {
    /// Archivo del servicio o recurso que lo usa.
    pub entity_id: String,
    /// Tarjeta de ese servicio, si es un servicio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_name: Option<String>,
    /// Si enlaza por nombre crudo, sin dependencia systemd.
    pub by_name: bool,
}

/// Un Quadlet abierto para editar.
#[derive(Debug, Clone, Serialize)]
pub struct Abierto {
    /// El nombre del archivo.
    pub file_name: String,
    /// El tipo gobernado.
    pub kind: String,
    /// El texto entero del archivo.
    pub content: String,
    /// Su huella en disco.
    pub fingerprint: Huella,
    /// Sus copias previas, la más nueva primero.
    pub backups: Vec<CopiaInfo>,
    /// El estado del generador.
    pub generator: EstadoGenerador,
    /// Si es la Quadlet propia declarada de podpot: se edita validada
    /// sin aplicar hasta el siguiente reinicio. Lo rellena la API,
    /// que es quien conoce la identidad declarada.
    pub protected: bool,
}

/// El resultado de un guardado que llegó a término.
#[derive(Debug, Clone, Serialize)]
pub struct Guardado {
    /// El nombre del archivo.
    pub file_name: String,
    /// La huella del contenido guardado.
    pub fingerprint: Huella,
    /// La copia previa creada, si hubo cambio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_id: Option<String>,
    /// Si se pidió la recarga de systemd.
    pub reloaded: bool,
    /// Si el contenido ya era el que había: ni copia ni recarga.
    pub unchanged: bool,
}

/// Un archivo del plan de mover o renombrar, con su huella.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivoDelPlan {
    /// El nombre del archivo que se tocaría.
    pub file_name: String,
    /// Su huella al pedir el plan: ejecutar la exige intacta.
    pub fingerprint: Huella,
}

/// El plan exacto de mover o renombrar, antes de tocar nada.
///
/// La API rellena si el destino ya existe y qué servicios tiene,
/// porque eso sale del modelo; el pipeline pone archivos, huellas
/// y estado del generador, que salen del disco.
#[derive(Debug, Clone, Serialize)]
pub struct PlanDeEtiqueta {
    /// Tarjeta de origen, o nulo si el servicio va sin etiqueta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_card: Option<String>,
    /// Tarjeta destino, o nulo si va a tarjeta propia.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_card: Option<String>,
    /// Si el destino ya es una tarjeta con servicios: se unen a
    /// ella sabiéndolo, nunca en silencio.
    pub destination_exists: bool,
    /// Los servicios que ya tiene el destino, si existe.
    pub destination_services: Vec<String>,
    /// La lista exacta de archivos que se tocarían, con huella.
    pub files: Vec<ArchivoDelPlan>,
    /// Si ya está en el destino: ejecutar sería sin-cambios.
    pub unchanged: bool,
    /// El estado del generador: sin él, ejecutar se bloquea.
    pub generator: EstadoGenerador,
}

/// Un archivo ya movido o renombrado.
#[derive(Debug, Clone, Serialize)]
pub struct ArchivoMovido {
    /// El nombre del archivo.
    pub file_name: String,
    /// La huella del contenido ya escrito.
    pub fingerprint: Huella,
    /// La copia previa creada, si hubo cambio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_id: Option<String>,
}

/// El resultado de mover o renombrar que llegó a término.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoEtiqueta {
    /// Tarjeta de origen, o nulo si iba sin etiqueta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_card: Option<String>,
    /// Tarjeta destino, o nulo si quedó en tarjeta propia.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_card: Option<String>,
    /// Si el destino ya existía y los servicios se unieron a él.
    pub destination_existed: bool,
    /// Los archivos tocados, con su huella y su copia.
    pub files: Vec<ArchivoMovido>,
    /// Si se pidió la única recarga de systemd.
    pub reloaded: bool,
    /// Si ya estaba en el destino: ni copia ni recarga.
    pub unchanged: bool,
}

/// Un candidato de política leído de disco, para el
/// plan exacto.
#[derive(Debug, Clone, Serialize)]
pub struct CandidatoPoliticaInfo {
    /// El nombre del archivo.
    pub file_name: String,
    /// Su política declarada normalizada de origen.
    pub current_policy: String,
    /// Su huella al pedir el plan.
    pub fingerprint: Huella,
    /// Si ejecutar cambiaría el archivo.
    pub changes: bool,
}

/// Un archivo del resultado de cambiar la política.
#[derive(Debug, Clone, Serialize)]
pub struct ArchivoPoliticaResultado {
    /// El nombre del archivo.
    pub file_name: String,
    /// `changed`, `unchanged` o `failed`.
    pub status: String,
    /// La huella tras ejecutar, si se conoce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<Huella>,
    /// La copia previa creada, si cambió.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_id: Option<String>,
    /// Por qué falló, si falló.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// El resultado de cambiar la política que llegó a
/// término, entero o parcial por elemento.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoPolitica {
    /// Resultado por archivo, en orden del plan.
    pub files: Vec<ArchivoPoliticaResultado>,
    /// Si se pidió la única recarga de systemd.
    pub reloaded: bool,
    /// Si nada cambió: ni copia ni recarga.
    pub unchanged: bool,
    /// Si algún elemento falló y el resto se aplicó.
    pub partial: bool,
}

/// Un candidato de política con su contenido.
struct CandidatoPolitica {
    file_name: String,
    actual: String,
    huella: Huella,
    nuevo: String,
    origen: String,
}

/// Un archivo ya borrado por capas, con su copia previa.
#[derive(Debug, Clone, Serialize)]
pub struct ArchivoBorrado {
    /// El nombre del archivo borrado.
    pub file_name: String,
    /// La copia previa creada antes de borrarlo.
    pub backup_id: String,
}

/// El resultado de borrar los archivos de un plan que llegó a término.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoArchivosBorrados {
    /// Los archivos borrados, con su copia.
    pub files: Vec<ArchivoBorrado>,
    /// Si se pidió la única recarga de systemd.
    pub reloaded: bool,
}

/// Un candidato del conjunto: lo que hay, lo que habría y su huella.
struct CandidatoEtiqueta {
    file_name: String,
    actual: String,
    huella: Huella,
    nuevo: String,
}

/// Un archivo referenciado abierto para editar.
#[derive(Debug, Clone, Serialize)]
pub struct ReferenciadoAbierto {
    /// Entidad que lo declara.
    pub entity_id: String,
    /// Clave que lo declara.
    pub key: String,
    /// Valor declarado exacto.
    pub value: String,
    /// Ruta resuelta declarada.
    pub path: String,
    /// Ruta real del destino, siguiendo enlaces.
    pub real_path: String,
    /// Si la ruta declarada es un enlace a otra ruta real.
    pub symlink: bool,
    /// El texto entero del archivo.
    pub content: String,
    /// Su huella en disco.
    pub fingerprint: Huella,
    /// Sus copias previas, la más nueva primero.
    pub backups: Vec<CopiaInfo>,
    /// Tarjetas cuyos servicios usan el mismo destino.
    pub affected_cards: Vec<String>,
    /// Servicios que usan el mismo destino.
    pub affected_services: Vec<String>,
}

/// El resultado de guardar o restaurar un referenciado.
#[derive(Debug, Clone, Serialize)]
pub struct GuardadoReferenciado {
    /// Entidad que lo declara.
    pub entity_id: String,
    /// Clave que lo declara.
    pub key: String,
    /// Valor declarado exacto.
    pub value: String,
    /// Ruta resuelta declarada.
    pub path: String,
    /// Ruta real del destino, siguiendo enlaces.
    pub real_path: String,
    /// Si la ruta declarada es un enlace a otra ruta real.
    pub symlink: bool,
    /// La huella del contenido guardado.
    pub fingerprint: Huella,
    /// La copia previa creada, si hubo cambio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_id: Option<String>,
    /// Siempre falso: guardar un referenciado no recarga systemd.
    pub reloaded: bool,
    /// Si el contenido ya era el que había: ni copia ni escritura.
    pub unchanged: bool,
    /// Tarjetas cuyos servicios usan el mismo destino.
    pub affected_cards: Vec<String>,
    /// Servicios que usan el mismo destino.
    pub affected_services: Vec<String>,
}

/// El pipeline con sus piezas: raíz, copias, generador y systemd.
pub struct GuardadoSeguro<'a> {
    raiz: &'a Path,
    copias: Option<&'a Path>,
    generador: &'a dyn ValidadorQuadlet,
    systemd: &'a dyn SystemdClient,
    /// Solo en tests: el archivo cuya escritura debe fallar, para
    /// medir el parcial restaurado sin trucos de permisos.
    #[cfg(test)]
    fallo_al_escribir: Option<String>,
    /// Solo en tests: el archivo cuyo borrado debe fallar, para
    /// medir el parcial por capas sin trucos de permisos.
    #[cfg(test)]
    fallo_al_borrar: Option<String>,
}

impl<'a> GuardadoSeguro<'a> {
    /// Compone el pipeline desde el estado de la aplicación.
    pub fn new(
        raiz: &'a Path,
        copias: Option<&'a Path>,
        generador: &'a dyn ValidadorQuadlet,
        systemd: &'a dyn SystemdClient,
    ) -> Self {
        Self {
            raiz,
            copias,
            generador,
            systemd,
            #[cfg(test)]
            fallo_al_escribir: None,
            #[cfg(test)]
            fallo_al_borrar: None,
        }
    }

    /// Abre un Quadlet descubierto: texto, huella, copias y estado
    /// del generador.
    ///
    /// Un archivo con contenido inválido para el modelo se abre
    /// igual, que es el que más necesita arreglo. Lo que no se abre
    /// es lo que no es identidad gobernada, enlace, directorio, no
    /// UTF-8 o mayor que el límite de edición, cada uno con su
    /// código.
    pub async fn abrir(&self, file_name: &str) -> Result<Abierto, EditorError> {
        let quadlet = Quadlet::from_file_name(file_name)?;
        let (contenido, huella) = self.leer_actual(file_name).await?;
        let copias = match self.copias {
            Some(dir) => copias::listar(dir, &self.raiz.join(file_name))
                .await
                .unwrap_or_else(|error| {
                    tracing::warn!(
                        error = %error,
                        "no se pudieron listar las copias previas al abrir"
                    );
                    Vec::new()
                }),
            None => Vec::new(),
        };

        Ok(Abierto {
            file_name: file_name.to_owned(),
            kind: quadlet.kind.extension().to_owned(),
            content: contenido,
            fingerprint: huella,
            backups: copias,
            generator: self.generador.estado(),
            protected: false,
        })
    }

    /// Las copias previas de un archivo, la más nueva primero.
    pub async fn listar_copias(&self, file_name: &str) -> Result<Vec<CopiaInfo>, EditorError> {
        Quadlet::from_file_name(file_name)?;
        match self.copias {
            Some(dir) => copias::listar(dir, &self.raiz.join(file_name)).await,
            None => Ok(Vec::new()),
        }
    }

    /// Guarda un contenido sobre un archivo que existe.
    ///
    /// El orden es el contrato: huella contra disco, validación en
    /// contexto, huella otra vez, copia previa, huella antes del
    /// rename, atómico con permisos conservados, recarga sin
    /// reiniciar y poda. Guardar el mismo contenido es un
    /// sin-cambios dicho como tal.
    pub async fn guardar(
        &self,
        file_name: &str,
        contenido: &str,
        base: &Huella,
        actor: &str,
    ) -> Result<Guardado, EditorError> {
        Quadlet::from_file_name(file_name)?;
        comprobar_tamano(contenido.len() as u64)?;

        let (actual, huella_actual) = self.leer_actual(file_name).await?;
        if !base.coincide_con(&huella_actual) {
            return Err(EditorError::Conflicto {
                actual,
                huella: Box::new(huella_actual),
            });
        }
        if contenido == actual {
            return Ok(Guardado {
                file_name: file_name.to_owned(),
                fingerprint: huella_actual,
                backup_id: None,
                reloaded: false,
                unchanged: true,
            });
        }

        self.generador
            .validar(self.raiz, file_name, contenido)
            .await?;

        let (actual, huella_actual) = self.leer_actual(file_name).await?;
        if !base.coincide_con(&huella_actual) {
            return Err(EditorError::Conflicto {
                actual,
                huella: Box::new(huella_actual),
            });
        }

        let dir_copias = self.dir_copias()?;
        let copia = copias::crear(
            dir_copias,
            &self.raiz.join(file_name),
            file_name,
            &actual,
            &huella_actual,
            actor,
        )
        .await?;

        let (actual, huella_actual) = self.leer_actual(file_name).await?;
        if !base.coincide_con(&huella_actual) {
            return Err(EditorError::Conflicto {
                actual,
                huella: Box::new(huella_actual),
            });
        }

        store::reescribir(self.raiz, file_name, contenido).await?;
        let huella = self.huella_tras_guardar(file_name, contenido).await;

        if let Err(error) = copias::podar(dir_copias, &self.raiz.join(file_name), &copia.id).await {
            tracing::warn!(
                error = %error,
                "no se pudieron podar las copias previas tras guardar"
            );
        }

        self.recargar(file_name, huella, Some(copia.id)).await
    }

    /// Crea un archivo nuevo por el pipeline, sin pisar.
    ///
    /// Valida en contexto y escribe con nacimiento cerrado; no hay
    /// versión anterior que copiar, así que no exige directorio de
    /// copias. Sin generador alcanzable también se bloquea.
    pub async fn crear(&self, file_name: &str, contenido: &str) -> Result<Guardado, EditorError> {
        Quadlet::from_file_name(file_name)?;
        comprobar_tamano(contenido.len() as u64)?;

        if store::existe(self.raiz, file_name).await? {
            return Err(QuadletError::Duplicate {
                file_name: file_name.to_owned(),
            }
            .into());
        }

        self.generador
            .validar(self.raiz, file_name, contenido)
            .await?;

        store::escribir(self.raiz, file_name, contenido).await?;
        let huella = self.huella_tras_guardar(file_name, contenido).await;

        self.recargar(file_name, huella, None).await
    }

    /// Restaura una copia previa por el mismo pipeline que guardar.
    pub async fn restaurar(
        &self,
        file_name: &str,
        copia_id: &str,
        base: &Huella,
        actor: &str,
    ) -> Result<Guardado, EditorError> {
        Quadlet::from_file_name(file_name)?;
        let dir_copias = self.dir_copias()?;
        let (contenido, _copia) =
            copias::leer(dir_copias, copia_id, &self.raiz.join(file_name)).await?;

        self.guardar(file_name, &contenido, base, actor).await
    }

    /// Abre un referenciado ya resuelto contra el modelo.
    ///
    /// La resolución manda: si el modelo no lo marcó editable, aquí
    /// no se reinterpreta. El texto sale del destino real, con su
    /// huella y sus copias.
    pub async fn abrir_referenciado(
        &self,
        resuelto: &ReferenciadoResuelto,
    ) -> Result<ReferenciadoAbierto, EditorError> {
        let destino = destino_editable(resuelto)?;
        let (contenido, huella) = leer_destino(&destino).await?;
        let copias = match self.copias {
            Some(dir) => copias::listar(dir, &destino).await.unwrap_or_else(|error| {
                tracing::warn!(
                    error = %error,
                    "no se pudieron listar las copias previas al abrir un referenciado"
                );
                Vec::new()
            }),
            None => Vec::new(),
        };
        let referencia = &resuelto.referencia;
        Ok(ReferenciadoAbierto {
            entity_id: resuelto.entity_id.clone(),
            key: referencia.key.clone(),
            value: referencia.value.clone(),
            path: referencia.file_path.clone().unwrap_or_default(),
            real_path: destino.display().to_string(),
            symlink: referencia.file_path.as_deref()
                != Some(destino.display().to_string().as_str()),
            content: contenido,
            fingerprint: huella,
            backups: copias,
            affected_cards: resuelto.affected_cards.clone(),
            affected_services: resuelto.affected_services.clone(),
        })
    }

    /// Las copias previas de un referenciado editable.
    pub async fn listar_copias_referenciado(
        &self,
        resuelto: &ReferenciadoResuelto,
    ) -> Result<Vec<CopiaInfo>, EditorError> {
        let destino = destino_editable(resuelto)?;
        match self.copias {
            Some(dir) => copias::listar(dir, &destino).await,
            None => Ok(Vec::new()),
        }
    }

    /// Guarda un referenciado con la misma red y sin generador.
    ///
    /// Huella contra el destino real, conflicto bloqueante, copia
    /// previa asociada a la ruta real, atómico sobre el destino con
    /// sus permisos y poda. Ni validación ni `daemon-reload`: la
    /// marca pendiente sale de la fecha nueva al reconstruir.
    pub async fn guardar_referenciado(
        &self,
        resuelto: &ReferenciadoResuelto,
        contenido: &str,
        base: &Huella,
        actor: &str,
    ) -> Result<GuardadoReferenciado, EditorError> {
        comprobar_tamano(contenido.len() as u64)?;
        let destino = destino_editable(resuelto)?;
        let referencia = &resuelto.referencia;
        let componer = |fingerprint: Huella, backup_id: Option<String>, unchanged: bool| {
            GuardadoReferenciado {
                entity_id: resuelto.entity_id.clone(),
                key: referencia.key.clone(),
                value: referencia.value.clone(),
                path: referencia.file_path.clone().unwrap_or_default(),
                real_path: destino.display().to_string(),
                symlink: referencia.file_path.as_deref()
                    != Some(destino.display().to_string().as_str()),
                fingerprint,
                backup_id,
                reloaded: false,
                unchanged,
                affected_cards: resuelto.affected_cards.clone(),
                affected_services: resuelto.affected_services.clone(),
            }
        };

        let (actual, huella_actual) = leer_destino(&destino).await?;
        if !base.coincide_con(&huella_actual) {
            return Err(EditorError::Conflicto {
                actual,
                huella: Box::new(huella_actual),
            });
        }
        if contenido == actual {
            return Ok(componer(huella_actual, None, true));
        }

        let dir_copias = self.dir_copias()?;
        let nombre = destino
            .file_name()
            .and_then(|nombre| nombre.to_str())
            .unwrap_or("referenciado")
            .to_owned();
        let copia = copias::crear(
            dir_copias,
            &destino,
            &nombre,
            &actual,
            &huella_actual,
            actor,
        )
        .await?;

        let (actual, huella_actual) = leer_destino(&destino).await?;
        if !base.coincide_con(&huella_actual) {
            return Err(EditorError::Conflicto {
                actual,
                huella: Box::new(huella_actual),
            });
        }

        store::reescribir_ruta(&destino, contenido)
            .await
            .map_err(|causa| EditorError::ReferenciaNoEditable {
                motivo: format!("no se pudo escribir {}: {causa}", destino.display()),
                ruta: referencia.file_path.clone(),
                montaje: None,
            })?;
        let modificado = tokio::fs::metadata(&destino)
            .await
            .ok()
            .and_then(|metadatos| metadatos.modified().ok());
        let huella = Huella::de(contenido, modificado);

        if let Err(error) = copias::podar(dir_copias, &destino, &copia.id).await {
            tracing::warn!(
                error = %error,
                "no se pudieron podar las copias previas tras guardar un referenciado"
            );
        }

        Ok(componer(huella, Some(copia.id), false))
    }

    /// Restaura una copia de un referenciado por el mismo camino.
    pub async fn restaurar_referenciado(
        &self,
        resuelto: &ReferenciadoResuelto,
        copia_id: &str,
        base: &Huella,
        actor: &str,
    ) -> Result<GuardadoReferenciado, EditorError> {
        let destino = destino_editable(resuelto)?;
        let dir_copias = self.dir_copias()?;
        let (contenido, _copia) = copias::leer(dir_copias, copia_id, &destino).await?;
        self.guardar_referenciado(resuelto, &contenido, base, actor)
            .await
    }

    /// El plan exacto de mover o renombrar, sin tocar disco.
    ///
    /// Resuelve cada archivo contra su etiqueta real: si la
    /// membresía ya no es la que el modelo enseñó, si un archivo no
    /// es `.container` o si su etiqueta no se puede reescribir sin
    /// ambigüedad, el plan se bloquea nombrando el archivo y el
    /// motivo. El destino que ya existe lo rellena la API desde el
    /// modelo.
    pub async fn plan_etiqueta(
        &self,
        archivos: &[String],
        origen_esperado: Option<&str>,
        destino: Option<&str>,
    ) -> Result<PlanDeEtiqueta, EditorError> {
        let candidatos = self
            .candidatos_etiqueta(archivos, origen_esperado, destino)
            .await?;
        Ok(PlanDeEtiqueta {
            source_card: origen_esperado.map(str::to_owned),
            destination_card: destino.map(str::to_owned),
            destination_exists: false,
            destination_services: Vec::new(),
            files: candidatos
                .iter()
                .map(|candidato| ArchivoDelPlan {
                    file_name: candidato.file_name.clone(),
                    fingerprint: candidato.huella.clone(),
                })
                .collect(),
            unchanged: candidatos
                .iter()
                .all(|candidato| candidato.nuevo == candidato.actual),
            generator: self.generador.estado(),
        })
    }

    /// Ejecuta mover o renombrar exigiendo el plan enseñado.
    ///
    /// El orden es el contrato: membresía y huellas del plan contra
    /// disco, validación del conjunto en un mismo contexto, huellas
    /// otra vez, copias de todos, huellas antes de escribir,
    /// escritura atómica de todos y una sola recarga sin reiniciar.
    /// Si un candidato entra en conflicto o no valida, no se escribe
    /// ninguno. Si la escritura falla a mitad, lo escrito se
    /// restaura y el parcial se dice con su lista.
    pub async fn ejecutar_etiqueta(
        &self,
        plan: &[ArchivoDelPlan],
        origen_esperado: Option<&str>,
        destino: Option<&str>,
        actor: &str,
    ) -> Result<ResultadoEtiqueta, EditorError> {
        let archivos: Vec<String> = plan
            .iter()
            .map(|archivo| archivo.file_name.clone())
            .collect();
        let candidatos = self
            .candidatos_etiqueta(&archivos, origen_esperado, destino)
            .await?;

        // La lista ejecutada es la lista confirmada: cada huella del
        // plan tiene que seguir en disco tal cual se enseñó.
        for (del_plan, candidato) in plan.iter().zip(&candidatos) {
            if !del_plan.fingerprint.coincide_con(&candidato.huella) {
                return Err(EditorError::ConflictoConjunto {
                    file_name: candidato.file_name.clone(),
                    motivo: "el archivo cambió en disco desde el plan".to_owned(),
                    huella: Box::new(candidato.huella.clone()),
                });
            }
        }

        let componer =
            |files: Vec<ArchivoMovido>, reloaded: bool, unchanged: bool| ResultadoEtiqueta {
                source_card: origen_esperado.map(str::to_owned),
                destination_card: destino.map(str::to_owned),
                destination_existed: false,
                files,
                reloaded,
                unchanged,
            };

        if candidatos
            .iter()
            .all(|candidato| candidato.nuevo == candidato.actual)
        {
            return Ok(componer(
                candidatos
                    .iter()
                    .map(|candidato| ArchivoMovido {
                        file_name: candidato.file_name.clone(),
                        fingerprint: candidato.huella.clone(),
                        backup_id: None,
                    })
                    .collect(),
                false,
                true,
            ));
        }

        // Validación del conjunto: todos los candidatos sustituidos
        // en el mismo contexto, que es el estado que va a existir.
        let conjunto: Vec<(String, String)> = candidatos
            .iter()
            .map(|candidato| (candidato.file_name.clone(), candidato.nuevo.clone()))
            .collect();
        self.generador
            .validar_conjunto(self.raiz, &conjunto)
            .await?;

        self.comprobar_huellas(&candidatos).await?;

        // Copias de todos antes de escribir ninguno: sin copia de
        // uno no hay escritura de ninguno.
        let dir_copias = self.dir_copias()?;
        let mut copias: Vec<(String, String)> = Vec::new();
        for candidato in &candidatos {
            let copia = copias::crear(
                dir_copias,
                &self.raiz.join(&candidato.file_name),
                &candidato.file_name,
                &candidato.actual,
                &candidato.huella,
                actor,
            )
            .await?;
            copias.push((candidato.file_name.clone(), copia.id));
        }

        self.comprobar_huellas(&candidatos).await?;

        // Escritura de todos. Si una falla a mitad, lo ya escrito se
        // restaura desde su contenido anterior y el parcial se dice
        // con la lista exacta de restaurados y no restaurados.
        let mut escritos: Vec<&CandidatoEtiqueta> = Vec::new();
        for candidato in &candidatos {
            #[cfg(test)]
            let resultado =
                if self.fallo_al_escribir.as_deref() == Some(candidato.file_name.as_str()) {
                    Err(QuadletError::WriteFailed {
                        file_name: candidato.file_name.clone(),
                        causa: std::io::Error::new(
                            std::io::ErrorKind::PermissionDenied,
                            "fallo de escritura programado en el test",
                        ),
                    })
                } else {
                    store::reescribir(self.raiz, &candidato.file_name, &candidato.nuevo).await
                };
            #[cfg(not(test))]
            let resultado =
                store::reescribir(self.raiz, &candidato.file_name, &candidato.nuevo).await;
            match resultado {
                Ok(()) => escritos.push(candidato),
                Err(causa) => {
                    let mut restaurados = Vec::new();
                    let mut no_restaurados = Vec::new();
                    for escrito in &escritos {
                        match store::reescribir(self.raiz, &escrito.file_name, &escrito.actual)
                            .await
                        {
                            Ok(()) => restaurados.push(escrito.file_name.clone()),
                            Err(error) => {
                                tracing::error!(
                                    fichero = %escrito.file_name,
                                    error = %error,
                                    "no se pudo restaurar un archivo del parcial"
                                );
                                no_restaurados.push(escrito.file_name.clone());
                            }
                        }
                    }
                    tracing::error!(
                        fichero = %candidato.file_name,
                        error = %causa,
                        "la escritura del conjunto falló a mitad"
                    );
                    return Err(EditorError::ParcialEtiqueta {
                        fallo: candidato.file_name.clone(),
                        motivo: "no se pudo escribir el archivo".to_owned(),
                        restaurados,
                        no_restaurados,
                        copias,
                    });
                }
            }
        }

        let mut files = Vec::new();
        for (candidato, (_, copia)) in candidatos.iter().zip(&copias) {
            files.push(ArchivoMovido {
                file_name: candidato.file_name.clone(),
                fingerprint: self
                    .huella_tras_guardar(&candidato.file_name, &candidato.nuevo)
                    .await,
                backup_id: Some(copia.clone()),
            });
            if let Err(error) =
                copias::podar(dir_copias, &self.raiz.join(&candidato.file_name), copia).await
            {
                tracing::warn!(
                    error = %error,
                    "no se pudieron podar las copias previas tras mover o renombrar"
                );
            }
        }

        match self.systemd.reload().await {
            Ok(()) => Ok(componer(files, true, false)),
            Err(causa) => Err(EditorError::RecargaFallidaConjunto {
                copias,
                causa: Box::new(causa),
            }),
        }
    }

    /// Un candidato de política leído de disco, sin
    /// tocar nada: origen, huella y si cambiaría.
    pub async fn candidato_politica(
        &self,
        file_name: &str,
        destino: crate::ajustes::PoliticaDefecto,
    ) -> Result<CandidatoPoliticaInfo, EditorError> {
        let candidato = self.leer_candidato_politica(file_name, destino).await?;
        Ok(CandidatoPoliticaInfo {
            file_name: candidato.file_name,
            current_policy: candidato.origen,
            fingerprint: candidato.huella,
            changes: candidato.nuevo != candidato.actual,
        })
    }

    /// Lee y reescribe un candidato de política.
    async fn leer_candidato_politica(
        &self,
        file_name: &str,
        destino: crate::ajustes::PoliticaDefecto,
    ) -> Result<CandidatoPolitica, EditorError> {
        let quadlet = Quadlet::from_file_name(file_name)?;
        if quadlet.kind != QuadletKind::Container {
            return Err(EditorError::BloqueoPolitica {
                file_name: Some(file_name.to_owned()),
                motivo: "solo un servicio .container lleva política AutoUpdate=".to_owned(),
            });
        }
        let (actual, huella) = self.leer_actual(file_name).await?;
        let reescrita = politica::reescribir_politica(&actual, destino).map_err(|motivo| {
            EditorError::BloqueoPolitica {
                file_name: Some(file_name.to_owned()),
                motivo,
            }
        })?;
        comprobar_tamano(reescrita.contenido.len() as u64)?;
        Ok(CandidatoPolitica {
            file_name: file_name.to_owned(),
            actual,
            huella,
            nuevo: reescrita.contenido,
            origen: reescrita.origen,
        })
    }

    /// Ejecuta cambiar la política exigiendo el plan
    /// enseñado.
    ///
    /// En modo estricto —interruptor de servicio o
    /// tarjeta— cualquier conflicto o bloqueo para
    /// todo sin escribir, y un fallo de escritura a
    /// mitad restaura lo escrito. En modo parcial
    /// —aplicar el defecto a existentes— lo bloqueado,
    /// cambiado o que falla al copiar o escribir se
    /// dice por elemento y el resto se aplica. En los
    /// dos: validación del conjunto con el generador,
    /// copias de los que cambian antes de escribir
    /// ninguno, una sola recarga y ningún reinicio.
    pub async fn ejecutar_politica(
        &self,
        plan: &[ArchivoDelPlan],
        destino: crate::ajustes::PoliticaDefecto,
        actor: &str,
        parcial: bool,
    ) -> Result<ResultadoPolitica, EditorError> {
        let mut resultados: Vec<ArchivoPoliticaResultado> = Vec::new();
        let mut candidatos: Vec<CandidatoPolitica> = Vec::new();
        for del_plan in plan {
            match self
                .leer_candidato_politica(&del_plan.file_name, destino)
                .await
            {
                Ok(candidato) if del_plan.fingerprint.coincide_con(&candidato.huella) => {
                    candidatos.push(candidato);
                }
                Ok(candidato) => {
                    if !parcial {
                        return Err(EditorError::ConflictoConjunto {
                            file_name: candidato.file_name.clone(),
                            motivo: "el archivo cambió en disco desde el plan".to_owned(),
                            huella: Box::new(candidato.huella.clone()),
                        });
                    }
                    resultados.push(ArchivoPoliticaResultado {
                        file_name: candidato.file_name,
                        status: "failed".to_owned(),
                        fingerprint: Some(candidato.huella),
                        backup_id: None,
                        message: Some(
                            "el archivo cambió en disco desde el plan: vuelve a pedir el plan"
                                .to_owned(),
                        ),
                    });
                }
                Err(error) => {
                    if !parcial {
                        return Err(error);
                    }
                    resultados.push(ArchivoPoliticaResultado {
                        file_name: del_plan.file_name.clone(),
                        status: "failed".to_owned(),
                        fingerprint: None,
                        backup_id: None,
                        message: Some(error.to_string()),
                    });
                }
            }
        }

        let cambiantes: Vec<&CandidatoPolitica> = candidatos
            .iter()
            .filter(|candidato| candidato.nuevo != candidato.actual)
            .collect();
        if cambiantes.is_empty() {
            for candidato in &candidatos {
                resultados.push(ArchivoPoliticaResultado {
                    file_name: candidato.file_name.clone(),
                    status: "unchanged".to_owned(),
                    fingerprint: Some(candidato.huella.clone()),
                    backup_id: None,
                    message: None,
                });
            }
            ordenar_resultados_politica(plan, &mut resultados);
            return Ok(ResultadoPolitica {
                partial: resultados.iter().any(|r| r.status == "failed"),
                unchanged: !resultados.iter().any(|r| r.status == "failed"),
                files: resultados,
                reloaded: false,
            });
        }

        // Validación del conjunto que va a existir.
        let conjunto: Vec<(String, String)> = cambiantes
            .iter()
            .map(|candidato| (candidato.file_name.clone(), candidato.nuevo.clone()))
            .collect();
        self.generador
            .validar_conjunto(self.raiz, &conjunto)
            .await?;

        // Huellas otra vez tras validar, en estricto
        // para todo y en parcial por elemento.
        let mut viables: Vec<&CandidatoPolitica> = Vec::new();
        for candidato in &candidatos {
            if candidato.nuevo == candidato.actual {
                resultados.push(ArchivoPoliticaResultado {
                    file_name: candidato.file_name.clone(),
                    status: "unchanged".to_owned(),
                    fingerprint: Some(candidato.huella.clone()),
                    backup_id: None,
                    message: None,
                });
                continue;
            }
            let (_, huella_actual) = self.leer_actual(&candidato.file_name).await?;
            if candidato.huella.coincide_con(&huella_actual) {
                viables.push(candidato);
            } else if !parcial {
                return Err(EditorError::ConflictoConjunto {
                    file_name: candidato.file_name.clone(),
                    motivo: "el archivo cambió en disco desde el plan".to_owned(),
                    huella: Box::new(huella_actual),
                });
            } else {
                resultados.push(ArchivoPoliticaResultado {
                    file_name: candidato.file_name.clone(),
                    status: "failed".to_owned(),
                    fingerprint: Some(huella_actual),
                    backup_id: None,
                    message: Some(
                        "el archivo cambió en disco desde el plan: vuelve a pedir el plan"
                            .to_owned(),
                    ),
                });
            }
        }

        // Copias de todos los que cambian antes de
        // escribir ninguno; en parcial, sin copia de
        // uno ese no se escribe y el resto sí.
        let dir_copias = self.dir_copias()?;
        let mut con_copia: Vec<(&CandidatoPolitica, String)> = Vec::new();
        for candidato in viables {
            match copias::crear(
                dir_copias,
                &self.raiz.join(&candidato.file_name),
                &candidato.file_name,
                &candidato.actual,
                &candidato.huella,
                actor,
            )
            .await
            {
                Ok(copia) => con_copia.push((candidato, copia.id)),
                Err(error) => {
                    if !parcial {
                        return Err(error);
                    }
                    resultados.push(ArchivoPoliticaResultado {
                        file_name: candidato.file_name.clone(),
                        status: "failed".to_owned(),
                        fingerprint: Some(candidato.huella.clone()),
                        backup_id: None,
                        message: Some(error.to_string()),
                    });
                }
            }
        }

        // Huellas antes de escribir, otra vez.
        let mut escribibles: Vec<(&CandidatoPolitica, String)> = Vec::new();
        for (candidato, copia) in con_copia {
            let (_, huella_actual) = self.leer_actual(&candidato.file_name).await?;
            if candidato.huella.coincide_con(&huella_actual) {
                escribibles.push((candidato, copia));
            } else if !parcial {
                return Err(EditorError::ConflictoConjunto {
                    file_name: candidato.file_name.clone(),
                    motivo: "el archivo cambió en disco desde el plan".to_owned(),
                    huella: Box::new(huella_actual),
                });
            } else {
                resultados.push(ArchivoPoliticaResultado {
                    file_name: candidato.file_name.clone(),
                    status: "failed".to_owned(),
                    fingerprint: Some(huella_actual),
                    backup_id: Some(copia),
                    message: Some(
                        "el archivo cambió en disco desde el plan: vuelve a pedir el plan"
                            .to_owned(),
                    ),
                });
            }
        }

        let copias_todas: Vec<(String, String)> = escribibles
            .iter()
            .map(|(candidato, copia)| (candidato.file_name.clone(), copia.clone()))
            .collect();
        let mut escritos: Vec<&CandidatoPolitica> = Vec::new();
        for (candidato, copia) in &escribibles {
            #[cfg(test)]
            let resultado =
                if self.fallo_al_escribir.as_deref() == Some(candidato.file_name.as_str()) {
                    Err(QuadletError::WriteFailed {
                        file_name: candidato.file_name.clone(),
                        causa: std::io::Error::new(
                            std::io::ErrorKind::PermissionDenied,
                            "fallo de escritura programado en el test",
                        ),
                    })
                } else {
                    store::reescribir(self.raiz, &candidato.file_name, &candidato.nuevo).await
                };
            #[cfg(not(test))]
            let resultado =
                store::reescribir(self.raiz, &candidato.file_name, &candidato.nuevo).await;
            match resultado {
                Ok(()) => {
                    escritos.push(candidato);
                    resultados.push(ArchivoPoliticaResultado {
                        file_name: candidato.file_name.clone(),
                        status: "changed".to_owned(),
                        fingerprint: Some(
                            self.huella_tras_guardar(&candidato.file_name, &candidato.nuevo)
                                .await,
                        ),
                        backup_id: Some(copia.clone()),
                        message: None,
                    });
                    if let Err(error) =
                        copias::podar(dir_copias, &self.raiz.join(&candidato.file_name), copia)
                            .await
                    {
                        tracing::warn!(
                            error = %error,
                            "no se pudieron podar las copias previas tras cambiar la política"
                        );
                    }
                }
                Err(causa) => {
                    if parcial {
                        resultados.push(ArchivoPoliticaResultado {
                            file_name: candidato.file_name.clone(),
                            status: "failed".to_owned(),
                            fingerprint: Some(candidato.huella.clone()),
                            backup_id: Some(copia.clone()),
                            message: Some("no se pudo escribir el archivo".to_owned()),
                        });
                        tracing::error!(
                            fichero = %candidato.file_name,
                            error = %causa,
                            "la escritura de política falló en un elemento del parcial"
                        );
                        continue;
                    }
                    let mut restaurados = Vec::new();
                    let mut no_restaurados = Vec::new();
                    for escrito in &escritos {
                        match store::reescribir(self.raiz, &escrito.file_name, &escrito.actual)
                            .await
                        {
                            Ok(()) => restaurados.push(escrito.file_name.clone()),
                            Err(error) => {
                                tracing::error!(
                                    fichero = %escrito.file_name,
                                    error = %error,
                                    "no se pudo restaurar un archivo del parcial de política"
                                );
                                no_restaurados.push(escrito.file_name.clone());
                            }
                        }
                    }
                    tracing::error!(
                        fichero = %candidato.file_name,
                        error = %causa,
                        "la escritura de política falló a mitad"
                    );
                    return Err(EditorError::ParcialPolitica(Box::new(
                        ParcialPoliticaDetalle {
                            fallo: candidato.file_name.clone(),
                            motivo: "no se pudo escribir el archivo".to_owned(),
                            restaurados,
                            no_restaurados,
                            copias: copias_todas,
                        },
                    )));
                }
            }
        }

        ordenar_resultados_politica(plan, &mut resultados);
        let hay_fallos = resultados.iter().any(|r| r.status == "failed");
        if escritos.is_empty() {
            return Ok(ResultadoPolitica {
                files: resultados,
                reloaded: false,
                unchanged: !hay_fallos,
                partial: hay_fallos,
            });
        }
        match self.systemd.reload().await {
            Ok(()) => Ok(ResultadoPolitica {
                files: resultados,
                reloaded: true,
                unchanged: false,
                partial: hay_fallos,
            }),
            Err(causa) => Err(EditorError::RecargaFallidaConjunto {
                copias: copias_todas,
                causa: Box::new(causa),
            }),
        }
    }

    /// Las huellas de los archivos de un plan de borrado, sin tocar
    /// disco, y si la copia previa sería posible.
    ///
    /// Lee bytes, no texto: un archivo no UTF-8 o mayor que el
    /// límite de edición también se puede borrar con su copia. Lo
    /// que bloquea aquí es no ser archivo regular, no existir o
    /// pasar del límite de copia de borrado, cada uno con su error.
    pub async fn huellas_borrado(
        &self,
        archivos: &[String],
    ) -> Result<Vec<ArchivoDelPlan>, EditorError> {
        // La copia tiene que ser posible antes de enseñar el plan
        // como ejecutable: sin directorio utilizable no se borra.
        self.dir_copias()?;
        let mut plan = Vec::new();
        for file_name in archivos {
            let (_bytes, huella) = self.leer_bytes_actual(file_name).await?;
            plan.push(ArchivoDelPlan {
                file_name: file_name.clone(),
                fingerprint: huella,
            });
        }
        Ok(plan)
    }

    /// Borra los archivos de un plan enseñado, con copia de todos
    /// antes de borrar ninguno y una sola recarga.
    ///
    /// El orden es el contrato de la capa de archivos: huellas del
    /// plan contra disco, copias de todos, huellas otra vez, borrado
    /// en orden fijo y recarga. Si un borrado falla a mitad, la
    /// recarga se intenta igualmente para que systemd olvide lo ya
    /// borrado y el parcial lista borrados, quedan y copias. Parar
    /// unidades y borrar el objeto real son capas de quien llama:
    /// aquí solo vive el archivo.
    pub async fn borrar_archivos(
        &self,
        plan: &[ArchivoDelPlan],
        actor: &str,
    ) -> Result<ResultadoArchivosBorrados, EditorError> {
        if plan.is_empty() {
            return Err(EditorError::BloqueoBorrado {
                file_name: None,
                motivo: "no hay ningún archivo que borrar".to_owned(),
                usados: Vec::new(),
            });
        }

        let mut contenidos: Vec<(String, Vec<u8>, Huella)> = Vec::new();
        for del_plan in plan {
            let (bytes, huella) = self.leer_bytes_actual(&del_plan.file_name).await?;
            if !del_plan.fingerprint.coincide_con(&huella) {
                return Err(EditorError::ConflictoConjunto {
                    file_name: del_plan.file_name.clone(),
                    motivo: "el archivo cambió en disco desde el plan".to_owned(),
                    huella: Box::new(huella),
                });
            }
            contenidos.push((del_plan.file_name.clone(), bytes, huella));
        }

        let dir_copias = self.dir_copias()?;
        let mut copias: Vec<(String, String)> = Vec::new();
        for (file_name, bytes, huella) in &contenidos {
            let copia = copias::crear_bytes(
                dir_copias,
                &self.raiz.join(file_name),
                file_name,
                bytes,
                huella,
                actor,
            )
            .await?;
            copias.push((file_name.clone(), copia.id));
        }

        // Huellas otra vez antes de borrar: la lista ejecutada es la
        // confirmada, no una foto que envejeció copiando.
        for (file_name, _bytes, huella) in &contenidos {
            let (_bytes, actual) = self.leer_bytes_actual(file_name).await?;
            if !huella.coincide_con(&actual) {
                return Err(EditorError::ConflictoConjunto {
                    file_name: file_name.clone(),
                    motivo: "el archivo cambió en disco desde el plan".to_owned(),
                    huella: Box::new(actual),
                });
            }
        }

        let mut borrados: Vec<String> = Vec::new();
        for (indice, (file_name, _bytes, _huella)) in contenidos.iter().enumerate() {
            #[cfg(test)]
            let resultado = if self.fallo_al_borrar.as_deref() == Some(file_name.as_str()) {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "fallo de borrado programado en el test",
                ))
            } else {
                tokio::fs::remove_file(self.raiz.join(file_name)).await
            };
            #[cfg(not(test))]
            let resultado = tokio::fs::remove_file(self.raiz.join(file_name)).await;

            if let Err(causa) = resultado {
                tracing::error!(
                    fichero = %file_name,
                    error = %causa,
                    "el borrado de archivos falló a mitad"
                );
                let quedan: Vec<String> = contenidos[indice..]
                    .iter()
                    .map(|(nombre, _, _)| nombre.clone())
                    .collect();
                // systemd tiene que olvidar lo ya borrado aunque el
                // resto quede: la recarga se intenta y se dice.
                let recargada = if borrados.is_empty() {
                    false
                } else {
                    self.systemd.reload().await.is_ok()
                };
                return Err(EditorError::ParcialBorrado(Box::new(ParcialDeBorrado {
                    fallo: file_name.clone(),
                    motivo: "no se pudo borrar el archivo".to_owned(),
                    borrados,
                    quedan,
                    copias,
                    recargada,
                })));
            }
            borrados.push(file_name.clone());
        }

        for (file_name, copia) in &copias {
            if let Err(error) = copias::podar(dir_copias, &self.raiz.join(file_name), copia).await {
                tracing::warn!(
                    error = %error,
                    "no se pudieron podar las copias previas tras borrar"
                );
            }
        }

        match self.systemd.reload().await {
            Ok(()) => Ok(ResultadoArchivosBorrados {
                files: copias
                    .into_iter()
                    .map(|(file_name, backup_id)| ArchivoBorrado {
                        file_name,
                        backup_id,
                    })
                    .collect(),
                reloaded: true,
            }),
            Err(causa) => Err(EditorError::RecargaFallidaBorrado {
                borrados,
                copias,
                causa: Box::new(causa),
            }),
        }
    }

    /// Lee los bytes actuales con su huella, sin seguir enlaces y
    /// sin exigir texto: la lectura del borrado, no la del editor.
    async fn leer_bytes_actual(&self, file_name: &str) -> Result<(Vec<u8>, Huella), EditorError> {
        let quadlet = Quadlet::from_file_name(file_name)?;
        let _ = quadlet;
        let ruta = self.raiz.join(file_name);
        let metadatos = tokio::fs::symlink_metadata(&ruta).await.map_err(|causa| {
            if causa.kind() == std::io::ErrorKind::NotFound {
                EditorError::from(QuadletError::NotFound {
                    file_name: file_name.to_owned(),
                })
            } else {
                EditorError::from(QuadletError::ReadFailed {
                    file_name: file_name.to_owned(),
                    causa,
                })
            }
        })?;

        if !metadatos.is_file() {
            return Err(EditorError::NoEsArchivoRegular {
                file_name: file_name.to_owned(),
            });
        }
        if metadatos.len() > LIMITE_COPIA_BORRADO {
            return Err(EditorError::BloqueoBorrado {
                file_name: Some(file_name.to_owned()),
                motivo: format!(
                    "{file_name} ocupa {} bytes y la copia previa al borrar                      admite hasta {LIMITE_COPIA_BORRADO}: retíralo a mano",
                    metadatos.len()
                ),
                usados: Vec::new(),
            });
        }

        let bytes = tokio::fs::read(&ruta).await.map_err(|causa| {
            EditorError::from(QuadletError::ReadFailed {
                file_name: file_name.to_owned(),
                causa,
            })
        })?;
        if bytes.len() as u64 > LIMITE_COPIA_BORRADO {
            return Err(EditorError::BloqueoBorrado {
                file_name: Some(file_name.to_owned()),
                motivo: format!("{file_name} creció por encima del límite de copia al borrar"),
                usados: Vec::new(),
            });
        }
        let huella = Huella::de_bytes(&bytes, metadatos.modified().ok());

        Ok((bytes, huella))
    }

    /// Los candidatos del conjunto leídos de disco y reescritos.
    ///
    /// Cada archivo tiene que ser `.container`, llevar la etiqueta
    /// de origen esperada y dejarse reescribir sin ambigüedad; el
    /// primer bloqueo nombra su archivo y no se sigue.
    async fn candidatos_etiqueta(
        &self,
        archivos: &[String],
        origen_esperado: Option<&str>,
        destino: Option<&str>,
    ) -> Result<Vec<CandidatoEtiqueta>, EditorError> {
        if archivos.is_empty() {
            return Err(EditorError::BloqueoEtiqueta {
                file_name: None,
                motivo: "no hay ningún servicio que mover o renombrar".to_owned(),
            });
        }
        if let Some(nombre) = destino
            && !crate::quadlet::stem_valido(nombre)
        {
            return Err(EditorError::BloqueoEtiqueta {
                file_name: None,
                motivo: "el nombre de tarjeta no es válido: empieza por letra o dígito \
                         y sigue con letras, dígitos, guión, guión bajo o punto, hasta \
                         200 caracteres"
                    .to_owned(),
            });
        }
        let mut candidatos = Vec::new();
        for file_name in archivos {
            let quadlet = Quadlet::from_file_name(file_name)?;
            if quadlet.kind != QuadletKind::Container {
                return Err(EditorError::BloqueoEtiqueta {
                    file_name: Some(file_name.clone()),
                    motivo: "solo un servicio .container lleva tarjeta por etiqueta".to_owned(),
                });
            }
            let (actual, huella) = self.leer_actual(file_name).await?;
            let reescrita = etiqueta::reescribir_etiqueta(&actual, destino).map_err(|motivo| {
                EditorError::BloqueoEtiqueta {
                    file_name: Some(file_name.clone()),
                    motivo,
                }
            })?;
            if reescrita.origen.as_deref() != origen_esperado {
                return Err(EditorError::ConflictoConjunto {
                    file_name: file_name.clone(),
                    motivo: "su etiqueta ya no es la de la tarjeta de origen del plan".to_owned(),
                    huella: Box::new(huella),
                });
            }
            comprobar_tamano(reescrita.contenido.len() as u64)?;
            candidatos.push(CandidatoEtiqueta {
                file_name: file_name.clone(),
                actual,
                huella,
                nuevo: reescrita.contenido,
            });
        }
        Ok(candidatos)
    }

    /// Cada huella del conjunto sigue en disco, o el conflicto
    /// nombra el archivo que cambió y no se escribe ninguno.
    async fn comprobar_huellas(&self, candidatos: &[CandidatoEtiqueta]) -> Result<(), EditorError> {
        for candidato in candidatos {
            let (_, huella_actual) = self.leer_actual(&candidato.file_name).await?;
            if !candidato.huella.coincide_con(&huella_actual) {
                return Err(EditorError::ConflictoConjunto {
                    file_name: candidato.file_name.clone(),
                    motivo: "el archivo cambió en disco desde el plan".to_owned(),
                    huella: Box::new(huella_actual),
                });
            }
        }
        Ok(())
    }

    /// El directorio de copias utilizable, o el bloqueo con motivo.
    ///
    /// Sin resolver no hay guardado, y dentro de la raíz tampoco: la
    /// copia se descubriría como Quadlet o como archivo suelto. La
    /// configuración ya lo comprueba léxicamente; aquí se vuelve a
    /// comprobar contra el disco por si un enlace lo mete dentro.
    fn dir_copias(&self) -> Result<&Path, EditorError> {
        let Some(dir) = self.copias else {
            return Err(EditorError::CopiaImposible {
                motivo: "sin directorio de copias resuelto no se guarda: declarar \
                         PODPOT_BACKUP_DIR o dar un HOME al despliegue"
                    .to_owned(),
            });
        };

        if dentro_de(dir, self.raiz) {
            return Err(EditorError::CopiaImposible {
                motivo: "el directorio de copias está dentro de la raíz de Quadlets: \
                         las copias tienen que vivir fuera"
                    .to_owned(),
            });
        }

        Ok(dir)
    }

    /// Pide la recarga y compone el resultado, o el error que dice
    /// que el archivo quedó guardado.
    async fn recargar(
        &self,
        file_name: &str,
        huella: Huella,
        copia: Option<String>,
    ) -> Result<Guardado, EditorError> {
        match self.systemd.reload().await {
            Ok(()) => Ok(Guardado {
                file_name: file_name.to_owned(),
                fingerprint: huella,
                backup_id: copia,
                reloaded: true,
                unchanged: false,
            }),
            Err(causa) => Err(EditorError::RecargaFallida {
                copia,
                huella: Box::new(huella),
                causa: Box::new(causa),
            }),
        }
    }

    /// La huella tras guardar, releyendo la fecha del disco.
    async fn huella_tras_guardar(&self, file_name: &str, contenido: &str) -> Huella {
        let modificado = tokio::fs::symlink_metadata(self.raiz.join(file_name))
            .await
            .ok()
            .and_then(|metadatos| metadatos.modified().ok());
        Huella::de(contenido, modificado)
    }

    /// Lee el archivo actual con su huella, sin seguir enlaces.
    async fn leer_actual(&self, file_name: &str) -> Result<(String, Huella), EditorError> {
        let ruta = self.raiz.join(file_name);
        let metadatos = tokio::fs::symlink_metadata(&ruta).await.map_err(|causa| {
            if causa.kind() == std::io::ErrorKind::NotFound {
                EditorError::from(QuadletError::NotFound {
                    file_name: file_name.to_owned(),
                })
            } else {
                EditorError::from(QuadletError::ReadFailed {
                    file_name: file_name.to_owned(),
                    causa,
                })
            }
        })?;

        if !metadatos.is_file() {
            return Err(EditorError::NoEsArchivoRegular {
                file_name: file_name.to_owned(),
            });
        }
        comprobar_tamano(metadatos.len())?;

        let bytes = tokio::fs::read(&ruta).await.map_err(|causa| {
            EditorError::from(QuadletError::ReadFailed {
                file_name: file_name.to_owned(),
                causa,
            })
        })?;
        comprobar_tamano(bytes.len() as u64)?;

        let contenido = String::from_utf8(bytes).map_err(|_| EditorError::NoUtf8 {
            file_name: file_name.to_owned(),
        })?;
        let huella = Huella::de(&contenido, metadatos.modified().ok());

        Ok((contenido, huella))
    }
}

/// El destino real editable de un referenciado resuelto, o su
/// bloqueo con motivo, ruta y montaje.
///
/// Vuelve a canonicalizar la ruta declarada y exige que siga siendo
/// el destino que el modelo resolvió: si un enlace cambió de destino
/// entre reconstruir y abrir, se dice y se vuelve a abrir, no se
/// escribe sobre un archivo que nadie enseñó.
fn destino_editable(resuelto: &ReferenciadoResuelto) -> Result<PathBuf, EditorError> {
    let referencia = &resuelto.referencia;
    if !referencia.editable {
        return Err(EditorError::ReferenciaNoEditable {
            motivo: referencia
                .unavailable_reason
                .clone()
                .unwrap_or_else(|| "el archivo referenciado no es editable".to_owned()),
            ruta: referencia.file_path.clone(),
            montaje: referencia.missing_mount.clone(),
        });
    }
    let (Some(declarada), Some(esperado)) = (&referencia.file_path, &referencia.real_path) else {
        return Err(EditorError::ReferenciaNoEditable {
            motivo: "el archivo referenciado no tiene ruta resuelta".to_owned(),
            ruta: referencia.file_path.clone(),
            montaje: referencia.missing_mount.clone(),
        });
    };
    let real =
        Path::new(declarada)
            .canonicalize()
            .map_err(|causa| EditorError::ReferenciaNoEditable {
                motivo: format!("ya no se puede resolver {declarada}: {causa}"),
                ruta: Some(declarada.clone()),
                montaje: None,
            })?;
    if real.display().to_string() != *esperado {
        return Err(EditorError::ReferenciaNoEditable {
            motivo: format!(
                "el destino de {declarada} cambió a {} desde que se resolvió: vuelve a abrirlo",
                real.display()
            ),
            ruta: Some(declarada.clone()),
            montaje: None,
        });
    }
    Ok(real)
}

/// Lee el destino real de un referenciado con su huella.
///
/// Exige archivo regular antes de abrir —un FIFO no se abre ni a
/// esperar— y acota tamaño y UTF-8 como el resto del editor.
async fn leer_destino(destino: &Path) -> Result<(String, Huella), EditorError> {
    let nombre = destino.display().to_string();
    let metadatos =
        tokio::fs::metadata(destino)
            .await
            .map_err(|causa| EditorError::ReferenciaNoEditable {
                motivo: format!("ya no se puede mirar {nombre}: {causa}"),
                ruta: Some(nombre.clone()),
                montaje: None,
            })?;
    if !metadatos.is_file() {
        return Err(EditorError::NoEsArchivoRegular { file_name: nombre });
    }
    comprobar_tamano(metadatos.len())?;

    let bytes =
        tokio::fs::read(destino)
            .await
            .map_err(|causa| EditorError::ReferenciaNoEditable {
                motivo: format!("no se pudo leer {nombre}: {causa}"),
                ruta: Some(nombre.clone()),
                montaje: None,
            })?;
    comprobar_tamano(bytes.len() as u64)?;

    let contenido =
        String::from_utf8(bytes).map_err(|_| EditorError::NoUtf8 { file_name: nombre })?;
    let huella = Huella::de(&contenido, metadatos.modified().ok());
    Ok((contenido, huella))
}

/// El contenido cabe en el límite de edición, o su error con cifras.
fn comprobar_tamano(tamano: u64) -> Result<(), EditorError> {
    if tamano > LIMITE_EDICION {
        return Err(EditorError::ContenidoDemasiadoGrande {
            tamano,
            limite: LIMITE_EDICION,
        });
    }
    Ok(())
}

/// Si una ruta está dentro de otra, léxicamente y contra el disco.
///
/// Las dos rutas son absolutas por configuración; cuando las dos
/// existen se comparan canonicalizadas, que es lo que caza el enlace
/// que mete las copias dentro de la raíz.
/// Ordena los resultados de política como el plan
/// confirmado, no como se resolvieron.
fn ordenar_resultados_politica(
    plan: &[ArchivoDelPlan],
    resultados: &mut [ArchivoPoliticaResultado],
) {
    resultados.sort_by_key(|resultado| {
        plan.iter()
            .position(|del_plan| del_plan.file_name == resultado.file_name)
            .unwrap_or(usize::MAX)
    });
}

fn dentro_de(ruta: &Path, raiz: &Path) -> bool {
    if ruta == raiz || ruta.starts_with(raiz) {
        return true;
    }
    match (ruta.canonicalize(), raiz.canonicalize()) {
        (Ok(ruta), Ok(raiz)) => ruta == raiz || ruta.starts_with(&raiz),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use super::generador::fake::FakeGenerador;
    use super::{EditorError, GuardadoSeguro, Huella, ParcialDeBorrado, resumen};
    use crate::modelo::{Referencia, ReferenciadoResuelto};
    use crate::systemd::fake::FakeSystemd;

    const WEB: &str = "[Container]\nImage=docker.io/library/nginx:1.27\nLabel=podpot.stack=web\n";
    const WEB_NUEVA: &str =
        "[Container]\nImage=docker.io/library/nginx:1.28\nLabel=podpot.stack=web\n";

    /// Un entorno de pipeline con raíz, copias y dobles.
    struct Entorno {
        _dir: tempfile::TempDir,
        raiz: PathBuf,
        copias: PathBuf,
        generador: Arc<FakeGenerador>,
        systemd: Arc<FakeSystemd>,
    }

    impl Entorno {
        fn con_generador(generador: FakeGenerador) -> Self {
            let dir = tempfile::tempdir().expect("temporal");
            let raiz = dir.path().join("quadlets");
            std::fs::create_dir(&raiz).expect("raíz");
            std::fs::write(raiz.join("web.container"), WEB).expect("web");
            std::fs::write(raiz.join("web-data.volume"), "[Volume]\n").expect("volumen vecino");

            Self {
                copias: dir.path().join("copias"),
                raiz,
                _dir: dir,
                generador: Arc::new(generador),
                systemd: Arc::new(FakeSystemd::demo()),
            }
        }

        fn pipeline(&self) -> GuardadoSeguro<'_> {
            GuardadoSeguro::new(
                &self.raiz,
                Some(&self.copias),
                self.generador.as_ref(),
                self.systemd.as_ref(),
            )
        }

        fn contenido(&self, file_name: &str) -> String {
            std::fs::read_to_string(self.raiz.join(file_name)).expect("leer")
        }
    }

    /// El resumen es determinista y distingue contenidos.
    #[test]
    fn el_resumen_es_determinista() {
        assert_eq!(resumen(b""), "6c62272e07bb014262b821756295c58d");
        assert_eq!(resumen(WEB.as_bytes()), resumen(WEB.as_bytes()));
        assert_ne!(resumen(WEB.as_bytes()), resumen(WEB_NUEVA.as_bytes()));
    }

    /// Candidato válido: guarda, copia, recarga y no reinicia.
    #[tokio::test]
    async fn valido_guarda_copia_recarga_y_no_reinicia() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");
        assert_eq!(abierto.content, WEB);
        assert!(abierto.generator.available);

        let guardado = entorno
            .pipeline()
            .guardar(
                "web.container",
                WEB_NUEVA,
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect("guardar");

        assert!(guardado.reloaded);
        assert!(!guardado.unchanged);
        assert!(guardado.backup_id.is_some());
        assert_eq!(entorno.contenido("web.container"), WEB_NUEVA);
        assert_eq!(entorno.systemd.recargas(), 1);
        assert!(
            entorno.systemd.acciones_ejecutadas().is_empty(),
            "guardar no reinicia nada"
        );
        assert_eq!(entorno.generador.llamadas(), 1);
        // La validación es en contexto: el vecino estaba en la raíz.
        assert_eq!(
            entorno.generador.contextos()[0],
            vec!["web-data.volume", "web.container"]
        );

        let copias = entorno
            .pipeline()
            .listar_copias("web.container")
            .await
            .expect("copias");
        assert_eq!(copias.len(), 1);
        assert_eq!(copias[0].actor, "usuario-1");
    }

    /// Candidato rechazado: ni archivo, ni copia, ni recarga, y la
    /// salida del generador viaja.
    #[tokio::test]
    async fn rechazado_no_toca_nada_y_ensena_la_salida() {
        let entorno = Entorno::con_generador(FakeGenerador::rechaza("error: clave inventada"));
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");

        let error = entorno
            .pipeline()
            .guardar(
                "web.container",
                WEB_NUEVA,
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect_err("el generador rechaza");

        match error {
            EditorError::NoValida { salida, .. } => assert_eq!(salida, "error: clave inventada"),
            otro => panic!("error inesperado: {otro}"),
        }
        assert_eq!(entorno.contenido("web.container"), WEB);
        assert_eq!(entorno.systemd.recargas(), 0);
        assert!(
            entorno
                .pipeline()
                .listar_copias("web.container")
                .await
                .expect("copias")
                .is_empty()
        );
    }

    /// Sin generador: abrir sí; guardar, crear y restaurar no, sin
    /// tocar el disco.
    #[tokio::test]
    async fn sin_generador_abrir_si_y_guardar_no() {
        let entorno = Entorno::con_generador(FakeGenerador::no_alcanzable());
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");
        assert!(!abierto.generator.available);
        assert!(!abierto.generator.searched_paths.is_empty());

        let error = entorno
            .pipeline()
            .guardar(
                "web.container",
                WEB_NUEVA,
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect_err("sin generador no se guarda");
        assert!(matches!(error, EditorError::GeneradorNoAlcanzable { .. }));
        assert_eq!(entorno.contenido("web.container"), WEB);

        let error = entorno
            .pipeline()
            .crear("nuevo.container", WEB)
            .await
            .expect_err("sin generador no se crea");
        assert!(matches!(error, EditorError::GeneradorNoAlcanzable { .. }));
        assert!(!entorno.raiz.join("nuevo.container").exists());
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Huella vieja: conflicto con el contenido actual y sin tocar.
    #[tokio::test]
    async fn conflicto_con_huella_vieja() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");
        // Alguien guarda por fuera mientras el editor estaba abierto.
        std::fs::write(entorno.raiz.join("web.container"), WEB_NUEVA).expect("cambio ajeno");

        let error = entorno
            .pipeline()
            .guardar("web.container", WEB, &abierto.fingerprint, "usuario-1")
            .await
            .expect_err("conflicto");

        match error {
            EditorError::Conflicto { actual, huella } => {
                assert_eq!(actual, WEB_NUEVA);
                assert!(huella.coincide_con(&Huella::de(WEB_NUEVA, None)));
            }
            otro => panic!("error inesperado: {otro}"),
        }
        assert_eq!(entorno.contenido("web.container"), WEB_NUEVA);
        assert_eq!(entorno.generador.llamadas(), 0);
    }

    /// El mismo contenido reescrito no es conflicto, y guardar lo
    /// mismo se dice sin-cambios sin copia ni recarga.
    #[tokio::test]
    async fn mismo_contenido_no_es_conflicto_ni_cambio() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");
        std::fs::write(entorno.raiz.join("web.container"), WEB).expect("reescritura");

        let guardado = entorno
            .pipeline()
            .guardar("web.container", WEB, &abierto.fingerprint, "usuario-1")
            .await
            .expect("sin cambios");

        assert!(guardado.unchanged);
        assert!(!guardado.reloaded);
        assert_eq!(entorno.systemd.recargas(), 0);
        assert_eq!(entorno.generador.llamadas(), 0);
    }

    /// Restaurar vuelve el contenido, copia lo sustituido, valida y
    /// recarga; con huella vieja es conflicto.
    #[tokio::test]
    async fn restaurar_pasa_por_el_pipeline() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");
        let guardado = entorno
            .pipeline()
            .guardar(
                "web.container",
                WEB_NUEVA,
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect("guardar");
        let copia = guardado.backup_id.expect("copia");

        // Con la huella de antes del guardado, restaurar es conflicto.
        let error = entorno
            .pipeline()
            .restaurar("web.container", &copia, &abierto.fingerprint, "usuario-1")
            .await
            .expect_err("conflicto al restaurar");
        assert!(matches!(error, EditorError::Conflicto { .. }));

        let restaurado = entorno
            .pipeline()
            .restaurar("web.container", &copia, &guardado.fingerprint, "usuario-1")
            .await
            .expect("restaurar");

        assert!(restaurado.reloaded);
        assert_eq!(entorno.contenido("web.container"), WEB);
        assert_eq!(entorno.systemd.recargas(), 2);
        // Lo sustituido también quedó copiado: hay dos copias.
        assert_eq!(
            entorno
                .pipeline()
                .listar_copias("web.container")
                .await
                .expect("copias")
                .len(),
            2
        );
    }

    /// Sin directorio de copias escribible, guardar se bloquea.
    #[tokio::test]
    async fn sin_copia_posible_no_se_guarda() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");

        // Un archivo donde debería ir el directorio de copias.
        let bloqueo = entorno.raiz.parent().expect("padre").join("bloqueo");
        std::fs::write(&bloqueo, "no soy un directorio").expect("bloqueo");
        let pipeline = GuardadoSeguro::new(
            &entorno.raiz,
            Some(&bloqueo),
            entorno.generador.as_ref(),
            entorno.systemd.as_ref(),
        );

        let error = pipeline
            .guardar(
                "web.container",
                WEB_NUEVA,
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect_err("sin copia no hay guardado");
        assert!(matches!(error, EditorError::CopiaImposible { .. }));
        assert_eq!(entorno.contenido("web.container"), WEB);
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Recarga fallida tras guardar: el archivo se queda, el error lo
    /// dice y la copia queda listada.
    #[tokio::test]
    async fn recarga_fallida_deja_archivo_y_copia() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        entorno.systemd.fallar_recarga();
        let abierto = entorno
            .pipeline()
            .abrir("web.container")
            .await
            .expect("abrir");

        let error = entorno
            .pipeline()
            .guardar(
                "web.container",
                WEB_NUEVA,
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect_err("la recarga falla");

        match error {
            EditorError::RecargaFallida { copia, huella, .. } => {
                assert!(copia.is_some());
                assert!(huella.coincide_con(&Huella::de(WEB_NUEVA, None)));
            }
            otro => panic!("error inesperado: {otro}"),
        }
        assert_eq!(entorno.contenido("web.container"), WEB_NUEVA);
        assert_eq!(
            entorno
                .pipeline()
                .listar_copias("web.container")
                .await
                .expect("copias")
                .len(),
            1
        );
    }

    /// Un referenciado resuelto a mano para el pipeline.
    fn resuelto(declarada: &std::path::Path, real: &std::path::Path) -> ReferenciadoResuelto {
        ReferenciadoResuelto {
            entity_id: "web.container".to_owned(),
            referencia: Referencia {
                key: "AuthFile".to_owned(),
                value: declarada.display().to_string(),
                kind: "filesystem".to_owned(),
                resolution: "accessible".to_owned(),
                target_id: None,
                target_name: Some(declarada.display().to_string()),
                by_name: false,
                file_path: Some(declarada.display().to_string()),
                real_path: Some(real.display().to_string()),
                editable: true,
                unavailable_reason: None,
                missing_mount: None,
                size: None,
                modified_at: None,
            },
            affected_cards: vec!["web".to_owned()],
            affected_services: vec!["web.container".to_owned()],
        }
    }

    /// Secreto tras enlace: se guarda el destino con sus permisos,
    /// sin generador ni recarga, con copia y restauración; el enlace
    /// sigue siendo enlace y el conflicto bloquea.
    #[cfg(unix)]
    #[tokio::test]
    async fn referenciado_tras_enlace_se_guarda_en_el_destino() {
        use std::os::unix::fs::PermissionsExt;

        let entorno = Entorno::con_generador(FakeGenerador::no_alcanzable());
        let destino = entorno.raiz.parent().expect("padre").join("secreto.json");
        std::fs::write(&destino, "{\"clave\":\"vieja\"}\n").expect("secreto");
        std::fs::set_permissions(&destino, std::fs::Permissions::from_mode(0o640))
            .expect("permisos");
        let enlace = entorno.raiz.parent().expect("padre").join("auth.json");
        std::os::unix::fs::symlink(&destino, &enlace).expect("enlace");
        let real = destino.canonicalize().expect("real");
        let resuelto = resuelto(&enlace, &real);

        let abierto = entorno
            .pipeline()
            .abrir_referenciado(&resuelto)
            .await
            .expect("abrir referenciado");
        assert!(abierto.symlink);
        assert_eq!(abierto.real_path, real.display().to_string());
        assert_eq!(abierto.affected_cards, vec!["web".to_owned()]);

        // Conflicto: huella que no casa, sin tocar el destino.
        let error = entorno
            .pipeline()
            .guardar_referenciado(
                &resuelto,
                "{\"clave\":\"nueva\"}\n",
                &Huella::de("otra cosa", None),
                "usuario-1",
            )
            .await
            .expect_err("conflicto");
        assert!(matches!(error, EditorError::Conflicto { .. }));
        assert_eq!(
            std::fs::read_to_string(&destino).expect("leer"),
            "{\"clave\":\"vieja\"}\n"
        );

        let guardado = entorno
            .pipeline()
            .guardar_referenciado(
                &resuelto,
                "{\"clave\":\"nueva\"}\n",
                &abierto.fingerprint,
                "usuario-1",
            )
            .await
            .expect("guardar sin generador");
        assert!(!guardado.reloaded);
        assert!(guardado.backup_id.is_some());
        assert_eq!(
            std::fs::read_to_string(&destino).expect("leer"),
            "{\"clave\":\"nueva\"}\n"
        );
        assert!(
            std::fs::symlink_metadata(&enlace)
                .expect("enlace")
                .file_type()
                .is_symlink(),
            "el enlace sigue siendo enlace"
        );
        assert_eq!(
            std::fs::metadata(&destino)
                .expect("destino")
                .permissions()
                .mode()
                & 0o777,
            0o640,
            "los permisos del destino se conservan"
        );
        assert_eq!(entorno.systemd.recargas(), 0, "sin daemon-reload inventado");
        assert_eq!(
            entorno.generador.llamadas(),
            0,
            "sin validación de generador"
        );

        let copias = entorno
            .pipeline()
            .listar_copias_referenciado(&resuelto)
            .await
            .expect("copias");
        assert_eq!(copias.len(), 1);
        let restaurado = entorno
            .pipeline()
            .restaurar_referenciado(&resuelto, &copias[0].id, &guardado.fingerprint, "usuario-1")
            .await
            .expect("restaurar");
        assert!(!restaurado.reloaded);
        assert_eq!(
            std::fs::read_to_string(&destino).expect("leer"),
            "{\"clave\":\"vieja\"}\n"
        );
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Crear por el pipeline valida, no pisa y recarga.
    #[tokio::test]
    async fn crear_valida_y_no_pisa() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());

        let creado = entorno
            .pipeline()
            .crear("nuevo.container", WEB)
            .await
            .expect("crear");
        assert!(creado.reloaded);
        assert_eq!(entorno.contenido("nuevo.container"), WEB);

        let error = entorno
            .pipeline()
            .crear("nuevo.container", WEB_NUEVA)
            .await
            .expect_err("no se pisa");
        assert!(matches!(
            error,
            EditorError::Quadlet(crate::quadlet::QuadletError::Duplicate { .. })
        ));
        assert_eq!(entorno.contenido("nuevo.container"), WEB);
    }

    const DB: &str = "[Container]\nImage=postgres\nLabel=podpot.stack=web\n";
    const SOLO: &str = "[Container]\nImage=alpine\n# sin etiqueta\n";

    impl Entorno {
        fn escribir(&self, file_name: &str, contenido: &str) {
            std::fs::write(self.raiz.join(file_name), contenido).expect("escribir");
        }

        fn pipeline_con_fallo(&self, file_name: &str) -> GuardadoSeguro<'_> {
            let mut pipeline = self.pipeline();
            pipeline.fallo_al_escribir = Some(file_name.to_owned());
            pipeline
        }
    }

    /// Mover un servicio reescribe solo su etiqueta, copia antes,
    /// recarga una vez y no reinicia nada.
    #[tokio::test]
    async fn mover_reescribe_solo_la_etiqueta_y_no_reinicia() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let archivos = vec!["web.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect("plan");
        assert_eq!(plan.files.len(), 1);
        assert!(!plan.unchanged);
        assert_eq!(
            entorno.contenido("web.container"),
            WEB,
            "el plan no escribe"
        );

        let resultado = entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("atareao"), "usuario-1")
            .await
            .expect("ejecutar");
        assert!(resultado.reloaded);
        assert_eq!(
            entorno.contenido("web.container"),
            WEB.replace("podpot.stack=web", "podpot.stack=atareao")
        );
        assert_eq!(entorno.systemd.recargas(), 1);
        assert_eq!(entorno.systemd.acciones(), 0, "mover no reinicia");
        assert_eq!(
            entorno.generador.conjuntos(),
            vec![vec!["web.container".to_owned()]]
        );
        let copias = entorno
            .pipeline()
            .listar_copias("web.container")
            .await
            .expect("copias");
        assert_eq!(copias.len(), 1);
    }

    /// Sin etiqueta gana la suya; quitarla lo deja en tarjeta propia.
    #[tokio::test]
    async fn sin_etiqueta_gana_la_suya_y_quitarla_deja_propia() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        entorno.escribir("solo.container", SOLO);
        let archivos = vec!["solo.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, None, Some("web"))
            .await
            .expect("plan");
        entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, None, Some("web"), "usuario-1")
            .await
            .expect("poner etiqueta");
        assert_eq!(
            entorno.contenido("solo.container"),
            "[Container]\nImage=alpine\n# sin etiqueta\nLabel=podpot.stack=web\n"
        );

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), None)
            .await
            .expect("plan de vuelta");
        entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), None, "usuario-1")
            .await
            .expect("quitar etiqueta");
        assert_eq!(entorno.contenido("solo.container"), SOLO);
        assert_eq!(entorno.systemd.recargas(), 2);
        assert_eq!(entorno.systemd.acciones(), 0);
    }

    /// Renombrar la tarjeta entera valida el conjunto de una vez,
    /// copia todos y recarga una sola vez.
    #[tokio::test]
    async fn renombrar_valida_el_conjunto_y_recarga_una_vez() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        entorno.escribir("db.container", DB);
        let archivos = vec!["web.container".to_owned(), "db.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect("plan");
        let resultado = entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("atareao"), "usuario-1")
            .await
            .expect("ejecutar");
        assert_eq!(resultado.files.len(), 2);
        assert!(
            resultado
                .files
                .iter()
                .all(|archivo| archivo.backup_id.is_some())
        );
        assert_eq!(
            entorno.contenido("db.container"),
            DB.replace("podpot.stack=web", "podpot.stack=atareao")
        );
        assert_eq!(entorno.systemd.recargas(), 1, "una sola recarga");
        assert_eq!(entorno.systemd.acciones(), 0, "renombrar no reinicia");
        assert_eq!(
            entorno.generador.conjuntos(),
            vec![vec!["web.container".to_owned(), "db.container".to_owned()]]
        );
    }

    /// Un candidato rechazado deja todos intactos y se nombra.
    #[tokio::test]
    async fn un_rechazado_deja_todos_intactos() {
        let entorno =
            Entorno::con_generador(FakeGenerador::rechaza_en("db.container", "error: db"));
        entorno.escribir("db.container", DB);
        let archivos = vec!["web.container".to_owned(), "db.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect("plan");
        let error = entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("atareao"), "usuario-1")
            .await
            .expect_err("rechaza");
        match error {
            EditorError::NoValida { file_name, .. } => {
                assert_eq!(file_name.as_deref(), Some("db.container"));
            }
            otro => panic!("se esperaba rechazo del generador: {otro:?}"),
        }
        assert_eq!(entorno.contenido("web.container"), WEB);
        assert_eq!(entorno.contenido("db.container"), DB);
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Un archivo cambiado desde el plan bloquea el conjunto entero
    /// y se nombra el que entró en conflicto.
    #[tokio::test]
    async fn conflicto_desde_el_plan_no_escribe_ninguno() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        entorno.escribir("db.container", DB);
        let archivos = vec!["web.container".to_owned(), "db.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect("plan");
        entorno.escribir("db.container", &DB.replace("postgres", "postgres:17"));

        let error = entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("atareao"), "usuario-1")
            .await
            .expect_err("conflicto");
        match error {
            EditorError::ConflictoConjunto { file_name, .. } => {
                assert_eq!(file_name, "db.container");
            }
            otro => panic!("se esperaba conflicto de conjunto: {otro:?}"),
        }
        assert_eq!(
            entorno.contenido("web.container"),
            WEB,
            "ninguno se escribió"
        );
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Sin generador el plan se enseña y ejecutar se bloquea sin
    /// tocar disco, como todo guardado de Quadlet.
    #[tokio::test]
    async fn sin_generador_no_se_mueve() {
        let entorno = Entorno::con_generador(FakeGenerador::no_alcanzable());
        let archivos = vec!["web.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect("plan");
        assert!(!plan.generator.available);
        let error = entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("atareao"), "usuario-1")
            .await
            .expect_err("sin generador");
        assert!(matches!(error, EditorError::GeneradorNoAlcanzable { .. }));
        assert_eq!(entorno.contenido("web.container"), WEB);
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Fallo de escritura a mitad: lo escrito se restaura y el
    /// parcial se dice con su lista.
    #[tokio::test]
    async fn parcial_restaura_lo_escrito_y_lo_dice() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        entorno.escribir("db.container", DB);
        let archivos = vec!["web.container".to_owned(), "db.container".to_owned()];

        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect("plan");
        let error = entorno
            .pipeline_con_fallo("db.container")
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("atareao"), "usuario-1")
            .await
            .expect_err("parcial");
        match error {
            EditorError::ParcialEtiqueta {
                fallo,
                restaurados,
                no_restaurados,
                copias,
                ..
            } => {
                assert_eq!(fallo, "db.container");
                assert_eq!(restaurados, vec!["web.container".to_owned()]);
                assert!(no_restaurados.is_empty());
                assert_eq!(copias.len(), 2);
            }
            otro => panic!("se esperaba parcial: {otro:?}"),
        }
        assert_eq!(entorno.contenido("web.container"), WEB, "restaurado");
        assert_eq!(entorno.contenido("db.container"), DB);
        assert_eq!(entorno.systemd.recargas(), 0);
    }

    /// Nombre inválido y etiqueta repetida bloquean el plan sin
    /// tocar disco; el mismo destino es sin-cambios.
    #[tokio::test]
    async fn bloqueos_del_plan_y_sin_cambios() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        let archivos = vec!["web.container".to_owned()];

        let error = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("con espacios"))
            .await
            .expect_err("nombre inválido");
        assert!(matches!(error, EditorError::BloqueoEtiqueta { .. }));

        entorno.escribir(
            "web.container",
            "[Container]\nLabel=podpot.stack=web\nLabel=podpot.stack=otra\n",
        );
        let error = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("atareao"))
            .await
            .expect_err("repetida");
        match error {
            EditorError::BloqueoEtiqueta { file_name, motivo } => {
                assert_eq!(file_name.as_deref(), Some("web.container"));
                assert!(motivo.contains("se repite"), "{motivo}");
            }
            otro => panic!("se esperaba bloqueo: {otro:?}"),
        }

        entorno.escribir("web.container", WEB);
        let plan = entorno
            .pipeline()
            .plan_etiqueta(&archivos, Some("web"), Some("web"))
            .await
            .expect("plan sin cambios");
        assert!(plan.unchanged);
        let resultado = entorno
            .pipeline()
            .ejecutar_etiqueta(&plan.files, Some("web"), Some("web"), "usuario-1")
            .await
            .expect("sin cambios");
        assert!(resultado.unchanged);
        assert!(!resultado.reloaded);
        assert_eq!(entorno.systemd.recargas(), 0);
        assert_eq!(entorno.generador.llamadas(), 0, "sin cambios no valida");
    }
    /// Borrar archivos: copia de todos antes, una recarga y el
    /// parcial a mitad lista borrados y quedan con sus copias.
    #[tokio::test]
    async fn borrar_archivos_copia_recarga_y_parcial_dicho() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        entorno.escribir("db.container", "[Container]\nImage=db\n");
        let archivos = vec!["web.container".to_owned(), "db.container".to_owned()];
        let plan = entorno
            .pipeline()
            .huellas_borrado(&archivos)
            .await
            .expect("huellas");

        let mut pipeline = entorno.pipeline();
        pipeline.fallo_al_borrar = Some("db.container".to_owned());
        let error = pipeline
            .borrar_archivos(&plan, "usuario-1")
            .await
            .expect_err("parcial");
        match error {
            EditorError::ParcialBorrado(parcial) => {
                let ParcialDeBorrado {
                    fallo,
                    borrados,
                    quedan,
                    copias,
                    recargada,
                    ..
                } = *parcial;
                assert_eq!(fallo, "db.container");
                assert_eq!(borrados, ["web.container"]);
                assert_eq!(quedan, ["db.container"]);
                assert_eq!(copias.len(), 2, "copia de todos antes de borrar ninguno");
                assert!(recargada, "systemd olvida lo ya borrado");
            }
            otro => panic!("se esperaba parcial de borrado: {otro:?}"),
        }
        assert!(!entorno.raiz.join("web.container").exists());
        assert!(entorno.raiz.join("db.container").exists());
        assert_eq!(entorno.systemd.recargas(), 1);
    }

    /// Un archivo no UTF-8 también se borra con su copia de bytes:
    /// el límite de edición no lo convierte en imposible de retirar.
    #[tokio::test]
    async fn borrar_no_utf8_con_copia_de_bytes() {
        let entorno = Entorno::con_generador(FakeGenerador::valida());
        std::fs::write(
            entorno.raiz.join("raro.container"),
            [0xff, 0xfe, 0x00, 0x01],
        )
        .expect("fixture binario");
        let archivos = vec!["raro.container".to_owned()];
        let plan = entorno
            .pipeline()
            .huellas_borrado(&archivos)
            .await
            .expect("huellas de bytes");

        let resultado = entorno
            .pipeline()
            .borrar_archivos(&plan, "usuario-1")
            .await
            .expect("borra");
        assert!(resultado.reloaded);
        assert!(!entorno.raiz.join("raro.container").exists());
        let copia = std::fs::read(
            entorno
                .copias
                .join(format!("{}.bak", resultado.files[0].backup_id)),
        )
        .expect("copia de bytes");
        assert_eq!(copia, [0xff, 0xfe, 0x00, 0x01]);
    }
}

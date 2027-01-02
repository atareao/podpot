//! La limpieza protegida por referencias.
//!
//! Elegibilidad pura contra la foto de una sola lectura:
//! instantánea del modelo, inventario que la produjo y
//! bloqueos del descubrimiento. Lo referenciado por un
//! Quadlet queda fuera corra o no corra, lo que un
//! contenedor existente usa también, y ante la duda se
//! protege o se bloquea el plan entero dicho. Sin foto
//! completa no hay lista exacta que valga.
//!
//! La imagen anterior anotada y la candidata de una
//! actualización por podpot también quedan fuera, por
//! identificador y digest; estado ilegible bloquea las
//! categorías de imágenes dicho, sin bloquear el resto.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::modelo::{AvisoFoto, BloqueoFoto, FotoParaLimpieza, Referencia, imagen_coincide};
use crate::podman::{ClaseObjeto, Inventario};

/// El espacio de un elemento: estimado, desconocido o no aplicable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Espacio {
    /// `estimated`, `unknown` o `not_applicable`.
    pub kind: String,
    /// Bytes estimados, si la API los dio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

impl Espacio {
    fn estimado(bytes: Option<u64>) -> Self {
        match bytes {
            Some(bytes) => Self {
                kind: "estimated".to_owned(),
                bytes: Some(bytes),
            },
            None => Self {
                kind: "unknown".to_owned(),
                bytes: None,
            },
        }
    }

    fn no_aplicable() -> Self {
        Self {
            kind: "not_applicable".to_owned(),
            bytes: None,
        }
    }
}

/// Un huérfano ofrecido, con su motivo y su espacio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ElementoLimpieza {
    /// Identidad de selección dentro de su categoría.
    pub id: String,
    /// Categoría: `containers`, `images`, `build_cache`,
    /// `networks` o `volumes`.
    pub category: String,
    /// Nombre visible para reconocerlo.
    pub name: String,
    /// Identificador de objeto, si aplica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_id: Option<String>,
    /// Estado real, si aplica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Imagen asociada, si aplica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Etiquetas de repositorio de una imagen.
    pub tags: Vec<String>,
    /// Digests de repositorio de una imagen.
    pub digests: Vec<String>,
    /// Fecha de creación en milisegundos, si la API la dio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at_ms: Option<i64>,
    /// Por qué es huérfano, en lenguaje llano.
    pub reason: String,
    /// Espacio estimado, desconocido o no aplicable.
    pub space: Espacio,
    /// Si exige escribir su nombre para confirmar.
    pub requires_typed_name: bool,
}

impl ElementoLimpieza {
    /// La clase de borrado y el nombre o id a retirar.
    pub fn destino_de_borrado(&self) -> (ClaseObjeto, String) {
        match self.category.as_str() {
            "containers" => (ClaseObjeto::Contenedor, self.id.clone()),
            "networks" => (ClaseObjeto::Red, self.id.clone()),
            "volumes" => (ClaseObjeto::Volumen, self.id.clone()),
            _ => (ClaseObjeto::Imagen, self.id.clone()),
        }
    }
}

/// Una categoría del plan, en orden fijo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoriaLimpieza {
    /// Identidad estable de la categoría.
    pub id: String,
    /// Huérfanos ofrecidos, lista exacta.
    pub items: Vec<ElementoLimpieza>,
    /// Total estimado si algún elemento lo trae.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_bytes: Option<u64>,
    /// Cuántos elementos tienen espacio desconocido.
    pub unknown_count: usize,
    /// Cuántos objetos de la clase no se ofrecen por
    /// protegidos o no elegibles: lo que se respeta.
    pub protected_count: usize,
}

/// El plan exacto de limpieza, antes de tocar nada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanLimpieza {
    /// Cuándo se construyó la foto, en segundos.
    pub generated_at: u64,
    /// Si se puede ejecutar selección alguna.
    pub executable: bool,
    /// Bloqueos de foto incompleta: con alguno, no se ofrece nada.
    pub blockers: Vec<BloqueoFoto>,
    /// Categorías en orden fijo.
    pub categories: Vec<CategoriaLimpieza>,
    /// Bloqueos solo de imágenes: estado ilegible.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub image_blockers: Vec<BloqueoFoto>,
    /// Avisos que se enseñan sin bloquear.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<AvisoFoto>,
}

/// Lo que el estado de actualizaciones protege: anterior
/// y candidata por identificador y digest, y si el
/// estado es ilegible y las imágenes se bloquean.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProteccionActualizaciones {
    /// Identificadores de imagen protegidos.
    pub ids: BTreeSet<String>,
    /// Digests de repositorio protegidos.
    pub digests: BTreeSet<String>,
    /// Estado ilegible: imágenes bloqueadas.
    pub ilegible: bool,
}

impl PlanLimpieza {
    /// Busca un elemento elegible por categoría e identidad.
    pub fn elemento(&self, categoria: &str, id: &str) -> Option<&ElementoLimpieza> {
        self.categories
            .iter()
            .find(|c| c.id == categoria)
            .and_then(|c| c.items.iter().find(|item| item.id == id))
    }
}

/// Categorías en el orden que se enseñan y ejecutan.
pub const CATEGORIAS: [&str; 5] = ["containers", "images", "build_cache", "networks", "volumes"];

fn bloqueo(code: &str, message: String, file_name: Option<String>) -> BloqueoFoto {
    BloqueoFoto {
        code: code.to_owned(),
        message,
        file_name,
        key: None,
        argument: None,
        reason: None,
    }
}

fn categoria(
    id: &str,
    mut items: Vec<ElementoLimpieza>,
    protected_count: usize,
) -> CategoriaLimpieza {
    items.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    let mut total: Option<u64> = None;
    let mut unknown_count = 0usize;
    for item in &items {
        match item.space.kind.as_str() {
            "estimated" => {
                if let Some(bytes) = item.space.bytes {
                    total = Some(total.unwrap_or_default().saturating_add(bytes));
                }
            }
            "unknown" => unknown_count += 1,
            _ => {}
        }
    }
    CategoriaLimpieza {
        id: id.to_owned(),
        items,
        estimated_bytes: total,
        unknown_count,
        protected_count,
    }
}

fn duplicados<'a>(valores: impl Iterator<Item = &'a str>) -> bool {
    let mut vistos: BTreeSet<&str> = BTreeSet::new();
    for valor in valores {
        if valor.is_empty() || !vistos.insert(valor) {
            return true;
        }
    }
    false
}

fn parte_mount(valor: &str, clave: &str) -> Option<String> {
    valor.split(',').find_map(|parte| {
        parte
            .trim()
            .strip_prefix(clave)
            .map(|resto| resto.trim().to_owned())
    })
}

fn es_red_de_sistema(nombre: &str, driver: Option<&str>) -> bool {
    matches!(nombre, "podman" | "bridge" | "host" | "none" | "default")
        || matches!(driver, Some("host" | "none" | "null"))
}

/// Calcula el plan contra la foto entera.
///
/// Con bloqueos, las categorías van vacías: no se ofrece
/// una lista a medias que luego haya que desdecir.
pub fn calcular_plan(foto: &FotoParaLimpieza) -> PlanLimpieza {
    calcular_plan_con_proteccion(foto, &ProteccionActualizaciones::default())
}

/// Calcula el plan protegiendo además anterior y
/// candidata anotadas; estado ilegible vacía imágenes y
/// caché con bloqueo dicho y deja el resto ofrecible.
pub fn calcular_plan_con_proteccion(
    foto: &FotoParaLimpieza,
    proteccion: &ProteccionActualizaciones,
) -> PlanLimpieza {
    let instantanea = &foto.instantanea;
    let mut blockers = foto.bloqueos.clone();

    for (nombre, capa) in [
        ("archivos", &instantanea.layers.files),
        ("systemd", &instantanea.layers.systemd),
        ("Podman", &instantanea.layers.podman),
    ] {
        if capa.status != "ok" {
            blockers.push(bloqueo(
                "layer_unavailable",
                format!(
                    "la capa {nombre} está degradada: sin foto completa no hay lista exacta de huérfanos"
                ),
                None,
            ));
        }
    }

    let inventario_vacio = Inventario::default();
    let inventario = foto.inventario.as_ref().unwrap_or(&inventario_vacio);
    if foto.inventario.is_none() && instantanea.layers.podman.status == "ok" {
        blockers.push(bloqueo(
            "layer_unavailable",
            "Podman no entregó inventario: sin foto completa no hay lista exacta".to_owned(),
            None,
        ));
    }

    if duplicados(inventario.contenedores.iter().map(|c| c.id.as_str()))
        || duplicados(inventario.contenedores.iter().map(|c| c.nombre.as_str()))
        || duplicados(inventario.volumenes.iter().map(|v| v.nombre.as_str()))
        || duplicados(inventario.redes.iter().map(|r| r.nombre.as_str()))
        || duplicados(inventario.imagenes.iter().map(|i| i.id.as_str()))
    {
        blockers.push(bloqueo(
            "duplicate_identity",
            "el inventario trae identidades duplicadas o vacías: no se elige en silencio qué objeto es cuál".to_owned(),
            None,
        ));
    }

    for contenedor in &inventario.contenedores {
        if !contenedor.uso_conocido
            || (contenedor.imagen_id.is_none() && contenedor.imagen.is_none())
        {
            blockers.push(bloqueo(
                "unknown_container_use",
                format!(
                    "el contenedor {} no trae montajes, redes o imagen utilizables en el listado: no se puede afirmar qué usa",
                    contenedor.nombre
                ),
                None,
            ));
        }
    }

    // Referencias y discrepancias que impiden afirmar.
    let mut referencias: Vec<(&str, &Referencia)> = Vec::new();
    for servicio in &instantanea.services {
        for referencia in &servicio.references {
            referencias.push((servicio.id.as_str(), referencia));
        }
        for discrepancia in &servicio.discrepancies {
            if matches!(
                discrepancia.code.as_str(),
                "name_conflict" | "ambiguous_reference" | "unsupported_reference" | "invalid_file"
            ) {
                blockers.push(bloqueo(
                    &discrepancia.code,
                    discrepancia.message.clone(),
                    Some(servicio.id.clone()),
                ));
            }
        }
    }
    for recurso in &instantanea.resources {
        for referencia in &recurso.references {
            referencias.push((recurso.id.as_str(), referencia));
        }
        for discrepancia in &recurso.discrepancies {
            if matches!(
                discrepancia.code.as_str(),
                "name_conflict" | "ambiguous_reference" | "unsupported_reference" | "invalid_file"
            ) {
                blockers.push(bloqueo(
                    &discrepancia.code,
                    discrepancia.message.clone(),
                    Some(recurso.id.clone()),
                ));
            }
        }
    }
    for (sujeto, referencia) in &referencias {
        let nombra_objeto = matches!(
            referencia.key.as_str(),
            "Network" | "Volume" | "Image" | "Pod" | "Mount"
        );
        if nombra_objeto
            && matches!(
                referencia.resolution.as_str(),
                "broken" | "ambiguous" | "unsupported"
            )
        {
            blockers.push(bloqueo(
                "broken_reference",
                format!(
                    "{sujeto} declara {}={} con resolución {}: ante la duda se protege y el plan bloquea",
                    referencia.key, referencia.value, referencia.resolution
                ),
                Some((*sujeto).to_owned()),
            ));
        }
        if referencia.key == "Network"
            && (referencia.value.starts_with("container:") || referencia.value.starts_with("ns:"))
        {
            blockers.push(bloqueo(
                "unmodelled_reference",
                format!(
                    "{sujeto} declara Network={}: comparte red con otro contenedor y el modelo no lo resuelve para limpiar",
                    referencia.value
                ),
                Some((*sujeto).to_owned()),
            ));
        }
    }

    // Conjunto protegido.
    let mut contenedores_protegidos: BTreeSet<String> = BTreeSet::new();
    let mut volumenes_protegidos: BTreeSet<String> = BTreeSet::new();
    let mut redes_protegidas: BTreeSet<String> = BTreeSet::new();
    let mut imagenes_protegidas: BTreeSet<String> = BTreeSet::new();

    let proteger_imagen_declarada = |declarada: &str, protegidas: &mut BTreeSet<String>| {
        if declarada.ends_with(".image") || declarada.ends_with(".build") {
            return;
        }
        for real in &inventario.imagenes {
            if imagen_coincide(real, declarada) {
                protegidas.insert(real.id.clone());
            }
        }
    };

    for servicio in &instantanea.services {
        if let Some(id) = &servicio.podman.id {
            contenedores_protegidos.insert(id.clone());
        }
        if let Some(nombre) = &servicio.podman.expected_name {
            for contenedor in &inventario.contenedores {
                if &contenedor.nombre == nombre {
                    contenedores_protegidos.insert(contenedor.id.clone());
                }
            }
        }
        if let Some(imagen) = &servicio.image {
            proteger_imagen_declarada(imagen, &mut imagenes_protegidas);
        }
    }
    for recurso in &instantanea.resources {
        match recurso.kind.as_str() {
            "volume" => {
                if let Some(nombre) = &recurso.podman.expected_name {
                    volumenes_protegidos.insert(nombre.clone());
                }
            }
            "network" => {
                if let Some(nombre) = &recurso.podman.expected_name {
                    redes_protegidas.insert(nombre.clone());
                }
            }
            _ => {}
        }
        if let Some(imagen) = &recurso.image {
            proteger_imagen_declarada(imagen, &mut imagenes_protegidas);
        }
        if let Some(id) = &recurso.podman.id
            && (recurso.kind == "image" || recurso.kind == "build")
        {
            imagenes_protegidas.insert(id.clone());
        }
    }
    for (_, referencia) in &referencias {
        match referencia.key.as_str() {
            "Network" => {
                if referencia.resolution != "system"
                    && let Some(nombre) = &referencia.target_name
                    && !nombre.ends_with(".network")
                {
                    redes_protegidas.insert(nombre.clone());
                }
            }
            "Volume" => {
                if let Some(nombre) = &referencia.target_name
                    && !nombre.ends_with(".volume")
                    && !nombre.starts_with('/')
                    && !nombre.starts_with('.')
                    && !nombre.starts_with('~')
                    && !nombre.starts_with('%')
                {
                    volumenes_protegidos.insert(nombre.clone());
                }
            }
            "Image" => {
                if let Some(nombre) = &referencia.target_name {
                    proteger_imagen_declarada(nombre, &mut imagenes_protegidas);
                }
            }
            "Mount" => {
                let tipo = parte_mount(&referencia.value, "type=").unwrap_or_default();
                let fuente = parte_mount(&referencia.value, "source=")
                    .or_else(|| parte_mount(&referencia.value, "src="));
                if let Some(fuente) = fuente {
                    if tipo == "volume" && !fuente.ends_with(".volume") {
                        volumenes_protegidos.insert(fuente);
                    } else if tipo == "image" {
                        proteger_imagen_declarada(&fuente, &mut imagenes_protegidas);
                    }
                }
            }
            _ => {}
        }
    }
    for externo in &instantanea.externals {
        if !externo.used_by.is_empty() {
            match externo.kind.as_str() {
                "volume" => {
                    volumenes_protegidos.insert(externo.name.clone());
                }
                "network" => {
                    redes_protegidas.insert(externo.name.clone());
                }
                "image" => {
                    if let Some(id) = &externo.object_id {
                        imagenes_protegidas.insert(id.clone());
                    }
                }
                "container" => {
                    if let Some(id) = &externo.object_id {
                        contenedores_protegidos.insert(id.clone());
                    }
                }
                _ => {}
            }
        }
    }
    for contenedor in &inventario.contenedores {
        if contenedor.es_infra || contenedor.etiquetas.contains_key("PODMAN_SYSTEMD_UNIT") {
            contenedores_protegidos.insert(contenedor.id.clone());
        }
        if let Some(imagen_id) = &contenedor.imagen_id {
            imagenes_protegidas.insert(imagen_id.clone());
        } else if let Some(imagen) = &contenedor.imagen {
            proteger_imagen_declarada(imagen, &mut imagenes_protegidas);
        }
        for volumen in &contenedor.volumenes_usados {
            volumenes_protegidos.insert(volumen.clone());
        }
        for red in &contenedor.redes_usadas {
            redes_protegidas.insert(red.clone());
        }
    }
    for imagen in &inventario.imagenes {
        if let Some(padre) = &imagen.padre_id
            && !padre.is_empty()
        {
            imagenes_protegidas.insert(padre.clone());
        }
        if imagen.solo_lectura || imagen.contenedores.is_some_and(|n| n > 0) {
            imagenes_protegidas.insert(imagen.id.clone());
        }
    }
    for imagen in &inventario.imagenes {
        if proteccion.ids.contains(&imagen.id)
            || proteccion.digests.contains(&imagen.id)
            || imagen
                .digests
                .iter()
                .any(|digest| proteccion.digests.contains(digest))
        {
            imagenes_protegidas.insert(imagen.id.clone());
        }
    }
    for red in &inventario.redes {
        if es_red_de_sistema(&red.nombre, red.driver.as_deref()) || !red.contenedores.is_empty() {
            redes_protegidas.insert(red.nombre.clone());
        }
    }

    let bloqueado = !blockers.is_empty();

    let contenedores: Vec<ElementoLimpieza> = if bloqueado {
        Vec::new()
    } else {
        inventario
            .contenedores
            .iter()
            .filter(|c| {
                !contenedores_protegidos.contains(&c.id)
                    && matches!(
                        c.estado.as_str(),
                        "exited" | "stopped" | "created" | "configured"
                    )
            })
            .map(|c| ElementoLimpieza {
                id: c.id.clone(),
                category: "containers".to_owned(),
                name: c.nombre.clone(),
                object_id: Some(c.id.clone()),
                state: Some(c.estado.clone()),
                image: c.imagen.clone(),
                tags: Vec::new(),
                digests: Vec::new(),
                created_at_ms: c.creado_en_ms,
                reason: "contenedor parado que ninguna unidad ni archivo reclama".to_owned(),
                space: Espacio::no_aplicable(),
                requires_typed_name: false,
            })
            .collect()
    };
    let imagenes_bloqueadas = bloqueado || proteccion.ilegible;
    let imagenes: Vec<ElementoLimpieza> = if imagenes_bloqueadas {
        Vec::new()
    } else {
        inventario
            .imagenes
            .iter()
            .filter(|i| !i.etiquetas_repo.is_empty() && !imagenes_protegidas.contains(&i.id))
            .map(|i| ElementoLimpieza {
                id: i.id.clone(),
                category: "images".to_owned(),
                name: i
                    .etiquetas_repo
                    .first()
                    .cloned()
                    .unwrap_or_else(|| i.id.clone()),
                object_id: Some(i.id.clone()),
                state: None,
                image: i.etiquetas_repo.first().cloned(),
                tags: i.etiquetas_repo.clone(),
                digests: i.digests.clone(),
                created_at_ms: i.creado_en_ms,
                reason: "imagen etiquetada que ningún archivo referencia ni contenedor usa"
                    .to_owned(),
                space: Espacio::estimado(i.tamano_bytes),
                requires_typed_name: false,
            })
            .collect()
    };
    let cache: Vec<ElementoLimpieza> = if imagenes_bloqueadas {
        Vec::new()
    } else {
        inventario
            .imagenes
            .iter()
            .filter(|i| i.etiquetas_repo.is_empty() && !imagenes_protegidas.contains(&i.id))
            .map(|i| ElementoLimpieza {
                id: i.id.clone(),
                category: "build_cache".to_owned(),
                name: i.id.chars().take(19).collect(),
                object_id: Some(i.id.clone()),
                state: None,
                image: None,
                tags: Vec::new(),
                digests: i.digests.clone(),
                created_at_ms: i.creado_en_ms,
                reason: "imagen intermedia sin etiqueta, sin referencia ni contenedor que la use"
                    .to_owned(),
                space: Espacio::estimado(i.tamano_bytes),
                requires_typed_name: false,
            })
            .collect()
    };
    let redes: Vec<ElementoLimpieza> = if bloqueado {
        Vec::new()
    } else {
        inventario
            .redes
            .iter()
            .filter(|r| !redes_protegidas.contains(&r.nombre))
            .map(|r| ElementoLimpieza {
                id: r.nombre.clone(),
                category: "networks".to_owned(),
                name: r.nombre.clone(),
                object_id: r.id.clone(),
                state: None,
                image: None,
                tags: Vec::new(),
                digests: Vec::new(),
                created_at_ms: r.creado_en_ms,
                reason: "red que ningún archivo menciona ni contenedor usa".to_owned(),
                space: Espacio::no_aplicable(),
                requires_typed_name: false,
            })
            .collect()
    };
    let volumenes: Vec<ElementoLimpieza> = if bloqueado {
        Vec::new()
    } else {
        inventario
            .volumenes
            .iter()
            .filter(|v| !volumenes_protegidos.contains(&v.nombre))
            .map(|v| ElementoLimpieza {
                id: v.nombre.clone(),
                category: "volumes".to_owned(),
                name: v.nombre.clone(),
                object_id: None,
                state: None,
                image: None,
                tags: Vec::new(),
                digests: Vec::new(),
                created_at_ms: v.creado_en_ms,
                reason: "volumen que ningún archivo menciona ni contenedor usa".to_owned(),
                space: Espacio::estimado(v.tamano_bytes),
                requires_typed_name: true,
            })
            .collect()
    };

    let etiquetadas = inventario
        .imagenes
        .iter()
        .filter(|i| !i.etiquetas_repo.is_empty())
        .count();
    let sin_etiqueta = inventario.imagenes.len().saturating_sub(etiquetadas);
    let categories = vec![
        categoria(
            "containers",
            contenedores.clone(),
            inventario
                .contenedores
                .len()
                .saturating_sub(contenedores.len()),
        ),
        categoria(
            "images",
            imagenes.clone(),
            etiquetadas.saturating_sub(imagenes.len()),
        ),
        categoria(
            "build_cache",
            cache.clone(),
            sin_etiqueta.saturating_sub(cache.len()),
        ),
        categoria(
            "networks",
            redes.clone(),
            inventario.redes.len().saturating_sub(redes.len()),
        ),
        categoria(
            "volumes",
            volumenes.clone(),
            inventario.volumenes.len().saturating_sub(volumenes.len()),
        ),
    ];

    // Deduplica bloqueos idénticos sin perder orden.
    let mut vistos: BTreeMap<(String, String, Option<String>), ()> = BTreeMap::new();
    blockers.retain(|b| {
        vistos
            .insert((b.code.clone(), b.message.clone(), b.file_name.clone()), ())
            .is_none()
    });

    // Deduplica avisos idénticos sin perder orden.
    let mut warnings: Vec<AvisoFoto> = Vec::new();
    for aviso in &foto.avisos {
        if !warnings.contains(aviso) {
            warnings.push(aviso.clone());
        }
    }

    let image_blockers = if proteccion.ilegible {
        vec![bloqueo(
            "update_state_unreadable",
            "el estado de actualizaciones es ilegible: no se ofrecen imágenes ni caché hasta resolverlo, porque la anterior guardada podría estar entre ellas".to_owned(),
            None,
        )]
    } else {
        Vec::new()
    };
    PlanLimpieza {
        generated_at: instantanea.generated_at,
        executable: blockers.is_empty(),
        blockers,
        categories,
        image_blockers,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::{
        CambioPendiente, CapaArchivo, CapaPodman, CapaSystemd, Capas, InstantaneaModelo, Recurso,
        SaludCapa, Servicio,
    };
    use crate::podman::{ContenedorReal, ImagenReal, RedReal, VolumenReal};

    fn capa_ok() -> SaludCapa {
        SaludCapa {
            status: "ok".to_owned(),
            message: None,
        }
    }

    fn archivo(id: &str, kind: &str) -> CapaArchivo {
        CapaArchivo {
            file_name: id.to_owned(),
            path: format!("/quadlets/{id}"),
            kind: kind.to_owned(),
            valid: true,
            errors: Vec::new(),
            size: None,
            modified_at: None,
        }
    }

    fn systemd(unidad: &str) -> CapaSystemd {
        CapaSystemd {
            expected_unit: unidad.to_owned(),
            loaded: Some(true),
            active_state: Some("inactive".to_owned()),
            sub_state: None,
            unit_file_state: None,
            load_state: None,
            origin_matches: Some(true),
            started_at: None,
        }
    }

    fn podman_capa(expected: Option<&str>, id: Option<&str>) -> CapaPodman {
        CapaPodman {
            expected_name: expected.map(str::to_owned),
            present: Some(id.is_some()),
            id: id.map(str::to_owned),
            name: expected.map(str::to_owned),
            state: None,
            image: None,
            image_digest: None,
        }
    }

    fn referencia(key: &str, value: &str, target: &str) -> Referencia {
        Referencia {
            key: key.to_owned(),
            value: value.to_owned(),
            kind: "external_object".to_owned(),
            resolution: "external".to_owned(),
            target_id: None,
            target_name: Some(target.to_owned()),
            by_name: true,
            file_path: None,
            real_path: None,
            editable: false,
            unavailable_reason: None,
            missing_mount: None,
            size: None,
            modified_at: None,
        }
    }

    fn servicio(id: &str, imagen: Option<&str>, referencias: Vec<Referencia>) -> Servicio {
        Servicio {
            id: id.to_owned(),
            name: id.to_owned(),
            card_id: format!("own:{id}"),
            card_name: id.to_owned(),
            protected: false,
            state: "stopped".to_owned(),
            blocked: false,
            image: imagen.map(str::to_owned),
            auto_update: None,
            auto_update_policy: Default::default(),
            update_available: false,
            update_reverted: false,
            rollback: crate::modelo::EstadoVueltaAtras::default(),
            observation: crate::modelo::EstadoObservacion::default(),
            log_driver: None,
            file: archivo(id, "container"),
            systemd: systemd("web.service"),
            podman: podman_capa(Some("systemd-web"), None),
            references: referencias,
            dependencies: Vec::new(),
            pending_change: CambioPendiente {
                status: "none".to_owned(),
                affected_cards: Vec::new(),
                affected_services: Vec::new(),
            },
            discrepancies: Vec::new(),
        }
    }

    fn foto(
        servicios: Vec<Servicio>,
        recursos: Vec<Recurso>,
        inventario: Inventario,
    ) -> FotoParaLimpieza {
        FotoParaLimpieza {
            instantanea: InstantaneaModelo {
                generated_at: 1_700_000_000,
                root: "/quadlets".to_owned(),
                layers: Capas {
                    files: capa_ok(),
                    systemd: capa_ok(),
                    podman: capa_ok(),
                },
                cards: Vec::new(),
                services: servicios,
                resources: recursos,
                externals: Vec::new(),
                unsupported_files: Vec::new(),
                discrepancies: Vec::new(),
                self_identity: crate::despliegue::IdentidadResuelta::solo_declarada(None),
            },
            inventario: Some(inventario),
            bloqueos: Vec::new(),
            avisos: Vec::new(),
        }
    }

    fn imagen(id: &str, tag: Option<&str>) -> ImagenReal {
        ImagenReal {
            id: id.to_owned(),
            etiquetas_repo: tag.map(|t| vec![t.to_owned()]).unwrap_or_default(),
            tamano_bytes: Some(1024),
            creado_en_ms: Some(1_700_000_000_000),
            ..Default::default()
        }
    }

    fn ids(plan: &PlanLimpieza, categoria: &str) -> Vec<String> {
        plan.categories
            .iter()
            .find(|c| c.id == categoria)
            .map(|c| c.items.iter().map(|i| i.id.clone()).collect())
            .unwrap_or_default()
    }

    #[test]
    fn referencia_por_nombre_e_imagen_de_parada_protegen() {
        let inventario = Inventario {
            volumenes: vec![
                VolumenReal {
                    nombre: "datos".to_owned(),
                    ..Default::default()
                },
                VolumenReal {
                    nombre: "huerfano".to_owned(),
                    ..Default::default()
                },
            ],
            redes: vec![RedReal {
                nombre: "app".to_owned(),
                ..Default::default()
            }],
            imagenes: vec![
                imagen("sha256:actual", Some("nginx:latest")),
                imagen("sha256:vieja", Some("nginx:1.26")),
                imagen("sha256:cache", None),
            ],
            ..Default::default()
        };
        let plan = calcular_plan(&foto(
            vec![servicio(
                "web.container",
                Some("nginx"),
                vec![
                    referencia("Volume", "datos:/data", "datos"),
                    referencia("Network", "app", "app"),
                ],
            )],
            Vec::new(),
            inventario,
        ));
        assert!(plan.executable, "{:?}", plan.blockers);
        assert_eq!(ids(&plan, "volumes"), ["huerfano"]);
        assert!(ids(&plan, "networks").is_empty());
        assert_eq!(ids(&plan, "images"), ["sha256:vieja"]);
        assert_eq!(ids(&plan, "build_cache"), ["sha256:cache"]);
        let vieja = plan.elemento("images", "sha256:vieja").expect("vieja");
        assert_eq!(vieja.name, "nginx:1.26");
        assert_eq!(vieja.space.kind, "estimated");
    }

    #[test]
    fn volumen_referenciado_no_se_ofrece_aunque_nadie_corra() {
        let recurso = Recurso {
            id: "datos.volume".to_owned(),
            name: "datos".to_owned(),
            kind: "volume".to_owned(),
            state: "created".to_owned(),
            blocked: false,
            shared: false,
            shared_with: Vec::new(),
            used_by: Vec::new(),
            image: Some("alpine:latest".to_owned()),
            file: archivo("datos.volume", "volume"),
            systemd: systemd("datos-volume.service"),
            podman: podman_capa(Some("systemd-datos"), None),
            references: Vec::new(),
            pending_change: CambioPendiente {
                status: "none".to_owned(),
                affected_cards: Vec::new(),
                affected_services: Vec::new(),
            },
            discrepancies: Vec::new(),
        };
        let inventario = Inventario {
            volumenes: vec![VolumenReal {
                nombre: "systemd-datos".to_owned(),
                ..Default::default()
            }],
            imagenes: vec![imagen("sha256:init", Some("alpine:latest"))],
            ..Default::default()
        };
        let plan = calcular_plan(&foto(Vec::new(), vec![recurso], inventario));
        assert!(ids(&plan, "volumes").is_empty());
        assert!(ids(&plan, "images").is_empty());
    }

    #[test]
    fn capa_degradada_y_uso_desconocido_bloquean_entero() {
        let mut foto = foto(
            Vec::new(),
            Vec::new(),
            Inventario {
                contenedores: vec![ContenedorReal {
                    id: "c1".to_owned(),
                    nombre: "suelto".to_owned(),
                    estado: "exited".to_owned(),
                    imagen_id: Some("sha256:x".to_owned()),
                    uso_conocido: false,
                    ..Default::default()
                }],
                ..Default::default()
            },
        );
        let plan = calcular_plan(&foto);
        assert!(!plan.executable);
        assert!(ids(&plan, "containers").is_empty());

        foto.instantanea.layers.podman.status = "degraded".to_owned();
        let plan = calcular_plan(&foto);
        assert!(!plan.executable);
        assert!(plan.blockers.iter().any(|b| b.code == "layer_unavailable"));
    }

    #[test]
    fn contenedor_parado_suelto_se_ofrece_y_en_marcha_no() {
        let inventario = Inventario {
            contenedores: vec![
                ContenedorReal {
                    id: "c-parado".to_owned(),
                    nombre: "parado".to_owned(),
                    estado: "exited".to_owned(),
                    imagen_id: Some("sha256:x".to_owned()),
                    uso_conocido: true,
                    ..Default::default()
                },
                ContenedorReal {
                    id: "c-vivo".to_owned(),
                    nombre: "vivo".to_owned(),
                    estado: "running".to_owned(),
                    imagen_id: Some("sha256:x".to_owned()),
                    uso_conocido: true,
                    ..Default::default()
                },
            ],
            imagenes: vec![imagen("sha256:x", Some("app:latest"))],
            ..Default::default()
        };
        let plan = calcular_plan(&foto(Vec::new(), Vec::new(), inventario));
        assert_eq!(ids(&plan, "containers"), ["c-parado"]);
        assert!(ids(&plan, "images").is_empty());
    }
    #[test]
    fn anterior_y_candidata_protegidas_y_estado_ilegible_bloquea_imagenes() {
        let mut candidata = imagen("sha256:candidata", Some("nginx:rc"));
        candidata.digests = vec!["docker.io/library/nginx@sha256:cand".to_owned()];
        let inventario = Inventario {
            volumenes: vec![VolumenReal {
                nombre: "huerfano".to_owned(),
                ..Default::default()
            }],
            imagenes: vec![
                imagen("sha256:anterior", Some("nginx:1.26")),
                candidata,
                imagen("sha256:libre", Some("redis:7")),
                imagen("sha256:cache", None),
            ],
            ..Default::default()
        };
        let foto = foto(Vec::new(), Vec::new(), inventario);
        let proteccion = ProteccionActualizaciones {
            ids: ["sha256:anterior".to_owned()].into_iter().collect(),
            digests: ["docker.io/library/nginx@sha256:cand".to_owned()]
                .into_iter()
                .collect(),
            ilegible: false,
        };
        let plan = calcular_plan_con_proteccion(&foto, &proteccion);
        assert_eq!(ids(&plan, "images"), ["sha256:libre"]);
        assert_eq!(ids(&plan, "build_cache"), ["sha256:cache"]);

        let ilegible = ProteccionActualizaciones {
            ilegible: true,
            ..ProteccionActualizaciones::default()
        };
        let plan = calcular_plan_con_proteccion(&foto, &ilegible);
        assert!(plan.executable, "el resto sigue ofrecible");
        assert!(ids(&plan, "images").is_empty());
        assert!(ids(&plan, "build_cache").is_empty());
        assert_eq!(ids(&plan, "volumes"), ["huerfano"]);
        assert_eq!(plan.image_blockers[0].code, "update_state_unreadable");
    }

    #[test]
    fn aviso_sys_admin_no_bloquea_y_no_se_repite() {
        let mut foto = foto(Vec::new(), Vec::new(), Inventario::default());
        let aviso = AvisoFoto {
            code: "podman_args_sys_admin".to_owned(),
            message: "aviso".to_owned(),
            file_name: "web.container".to_owned(),
            key: "PodmanArgs".to_owned(),
            argument: "--cap-add".to_owned(),
            reason: "sys_admin_capability".to_owned(),
        };
        foto.avisos = vec![aviso.clone(), aviso];
        let plan = calcular_plan(&foto);
        assert!(plan.executable, "{:?}", plan.blockers);
        assert_eq!(plan.warnings.len(), 1);
        assert_eq!(plan.warnings[0].code, "podman_args_sys_admin");
    }
}

# Tasks

## 1. Especificación

- [x] 1.1 Change `phase1-discovery-parsing` con proposal, design, tasks y deltas de `descubrimiento` y `config` escritos antes que el código

## 2. Parseo conservador

- [x] 2.1 `backend/src/quadlet/parse.rs`: gramática INI básica, secciones, claves repetidas con reinicio por valor vacío, comentarios y contenido no modelado conservado sin interpretar
- [x] 2.2 Claves del modelo: etiqueta `podpot.stack` solo en `[Container]`, imagen, nombres personalizados, referencias declaradas, `AutoUpdate=`, `LogDriver=` y dependencias de `[Unit]`
- [x] 2.3 Errores de parseo como dato: gramática rota, sección principal ausente y etiqueta repetida con valores distintos; clave desconocida tolerada

## 3. Descubrimiento en la raíz

- [x] 3.1 `backend/src/quadlet/discovery.rs`: escaneo solo del primer nivel, sin recursión ni drop-ins, orden determinista y huella por archivo
- [x] 3.2 Clasificación: cinco tipos soportados, `.pod`/`.kube`/`.artifact` no soportados visibles, plantillas e instancias excluidas, resto ignorado incluido `groups.toml`
- [x] 3.3 Errores por archivo: ilegible, no UTF-8, nombre inválido y entrada que no es archivo regular con nombre de Quadlet
- [x] 3.4 Semántica de directorio en `backend/src/config.rs`: explícito ausente no arranca; por defecto ausente arranca con descubrimiento vacío y error visible

## 4. Tests y cierre

- [x] 4.1 Tests de parseo y descubrimiento con fixtures: cinco tipos, inválidos con error, excluidos, sin recursión ni drop-ins, etiqueta, referencias y nombres personalizados
- [x] 4.2 rustfmt 1.97 `--check`, clippy `--locked --all-targets -- -D warnings`, tests por bloques evitando el bloque lento `auth::oidc::` y `git diff --check` en verde
- [x] 4.3 `plans/PLAN-033.md` creado y actualizado con el estado del PR
- [ ] 4.4 `openspec validate phase1-discovery-parsing --strict` si la herramienta existe
- [x] 4.5 Archivar el change fundiendo los deltas en `openspec/specs/`

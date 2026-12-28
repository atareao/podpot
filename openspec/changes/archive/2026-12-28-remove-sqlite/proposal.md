# Proposal

## Why

SQLite sostiene el arranque sin guardar nada que el producto necesite: solo
registros de creaciones y operaciones, una tabla de ajustes muerta y una tabla
de acciones sin uso productivo. La decisión de migración cerrada con la
especificación nueva es retirarla entera: ajustes en HOME, auditoría en el
journal y estado derivado de archivos, systemd y Podman. Además desaparece la
clase de error en la que crear, editar o borrar tocaba el archivo y la
respuesta decía fallo de persistencia porque el registro en base falló después.

Este es el PR 2 de la fase 0 del plan `plans/PLAN-032.md`.

## What Changes

- Retirar `backend/src/db.rs`, las migraciones y la dependencia `sqlx`.
- `AppState`, `lib.rs` y `main.rs` sin pool; el apagado ya no libera pool.
- `DATABASE_URL` deja de ser requisito: si sigue definida, el arranque falla
  nombrándola y pidiendo retirarla, sin publicar su valor.
- Crear, editar, borrar y las acciones de unidad registran eventos
  estructurados de tracing con actor `sub` si hay sesión, archivo o unidad,
  acción y resultado. Nunca contenido editado, secretos ni email o grupos.
- `Containerfile` y `.justfile` sin migraciones, directorio de datos, volumen
  de estado ni recetas de base de datos.
- Los datos viejos de SQLite no se migran ni se tocan; la nota de migración
  del PR 7 dirá que el volumen viejo puede archivarse o borrarse a mano.

## Capabilities

### New Capabilities

(ninguna)

### Modified Capabilities

- `persistencia`: se retira la capacidad entera.
- `config`: `DATABASE_URL` pasa de obligatoria a error de configuración
  retirada.
- `api-shell`: el apagado ordenado ya no libera pool.
- `quadlet-creation` y `quadlet-edition`: el registro pasa de la persistencia
  propia al journal.
- `deploy`: la imagen y el despliegue no llevan base ni volumen de estado.

## Impact

- Cambio rompiente de despliegue: un despliegue viejo que conserve
  `DATABASE_URL` no arranca hasta retirarla. Va en notas de release; mientras
  la mayor sea 0, sube minor.
- Sin vista de últimas acciones en el panel: eso es fase 3. En fase 0 el
  journal es el registro.
- Solo sale SQLite: nada de modelo nuevo, OIDC ni cerradura de exposición.

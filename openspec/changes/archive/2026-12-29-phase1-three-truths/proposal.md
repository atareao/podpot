# Proposal

## Why

El PR 1 de la fase 1 dejó la capa de intención en backend: la raíz se
escanea y los cinco tipos se parsean con errores visibles, pero nadie
une todavía ese archivo con la unidad que systemd cargó ni con el
objeto que Podman tiene de verdad. El panel sigue enseñando una sola
verdad, la de systemd, agrupada por prefijo y `groups.toml`.

Este es el PR 2 de la fase 1 del plan `plans/PLAN-033.md`: el modelo
completo en backend y su API nueva, conviviendo con la vieja. El panel
no cambia todavía; eso es el PR 3. Sin este PR, el panel nuevo no
tendría tarjetas, recursos, externos ni discrepancias que enseñar.

## What Changes

- Modelo de dominio nuevo en `backend/src/modelo/`: tarjetas por
  `Label=podpot.stack=<nombre>` con tarjeta propia sin etiqueta,
  servicios, recursos sin dueña con quién los usa y marca de
  compartido, externos sin Quadlet, referencias resueltas y
  discrepancias explicadas en lenguaje llano.
- Las tres verdades unidas por archivo: intención descubierta, unidad
  systemd resuelta por sufijo o `ServiceName=` con procedencia que debe
  casar con el archivo, y objeto Podman resuelto por nombre por
  defecto o personalizado (`ContainerName=`, `VolumeName=`,
  `NetworkName=`).
- Inventario de Podman por su API en `backend/src/podman/`:
  contenedores, volúmenes, redes e imágenes por el socket ya
  configurado, con doble de pruebas. Solo inventario: sin consumo ni
  terminal.
- Referencias por archivo, por nombre crudo marcada *por nombre*, a
  archivo del sistema, a imagen de registro, no soportadas (`Pod=`) y
  ambiguas en conflicto. Conflicto de nombre real entre dos archivos
  enseñado y bloqueante en el modelo.
- Discrepancias de esta fase: pendiente de daemon-reload, unidad
  fallida con contenedor vivo, unidad activa con contenedor ausente,
  recurso declarado no creado, referencia por nombre sin dependencia,
  referencia no soportada, referencia rota, referencia no accesible
  desde podpot, `LogDriver` no journald y conflicto de nombre real.
- Capas degradables: sin bus de systemd o sin socket de Podman, la
  instantánea se sirve con la capa marcada como no disponible y sin
  inventar estados; no es un 500.
- API nueva `GET /api/v1/model` y `GET /api/v1/model/stream` tras el
  mismo gate y las mismas guardas SSE que el resto. La API vieja de
  unidades sigue viva para el panel actual hasta el PR 6.
- La tarjeta propia se marca en el modelo cuando el archivo o la
  unidad casan con la identidad declarada.
- Sin vigilante de archivos nuevo: la instantánea se reconstruye al
  pedirla, tras acciones y escrituras conocidas de podpot y cuando el
  canal de systemd avisa de cambios de unidad.

## Capabilities

### New Capabilities

- `modelo`: tarjetas, recursos, externos, referencias, tres verdades,
  discrepancias y capas degradables servidos como instantánea.

### Modified Capabilities

- `systemd-dbus`: lectura de unidades para el modelo con estado de
  carga y procedencia, sin sustituir el cliente actual.
- `api-shell`: rutas del modelo y su canal SSE dentro de la envoltura
  y las guardas existentes.
- `unidades-en-vivo`: el canal del modelo empuja instantáneas
  reconstruidas; el canal viejo sigue hasta el PR 6.

## Impact

- Backend: módulos nuevos `modelo` y `podman`, `api/modelo.rs`, lecturas
  nuevas en `systemd`, estado compartido con el inventario y los avisos
  del modelo, fan-out avisando también al canal del modelo.
- Frontend: intacto. Creación, edición y logs actuales: intactos.
- Sin dependencias nuevas: el inventario reutiliza `hyper` e
  `hyperlocal`, ya presentes por los registros.

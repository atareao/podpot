# Proposal

## Why

Una tarjeta no tiene hoy forma de actualizar sus imágenes
desde el panel: Build construye sin aplicar, y descargar de
un registro o de un `.image` exige salir a la terminal. Es
el PR 5 de la fase 3, sobre los trabajos de acción del PR 2,
el molde de plan en dos llamadas del Down y la vía de Build
del PR 4. Sin Update, la paridad de acciones con dockrs
queda coja: Down y Build son dos tercios del ciclo.

## What Changes

- Plan de Update resuelto contra el modelo, en dos llamadas
  como Down y Build: por servicio, imagen declarada y su vía
  —registro, `.image`, `.build` o local sin registro—,
  estado y si corre, identificador resuelto actual si se
  conoce y bloqueos por servicio con su motivo, incluido el
  `AuthFile=` que el pull por API no hereda. Las fuentes
  compartidas se deduplican con las tarjetas afectadas
  listadas. Ejecutar devuelve las listas confirmadas y el
  servidor vuelve a resolver: si la membresía cambió desde
  el plan, bloquea sin ejecutar y dice qué cambió.
- Ejecución como trabajo de acción en orden fijo: primero
  descargas y builds en secuencia —registro por un puerto
  nuevo de pull sobre la API de Podman, `.image` y `.build`
  reiniciando su unidad por D-Bus con plazo largo—, después
  comparación del identificador resuelto y reinicio solo de
  los servicios que corrían y cuya imagen cambió. Si nada
  cambió, nada se reinicia; una tarjeta parada se queda
  parada; un pull o build fallido nombra el servicio, no
  reinicia ese contenedor y no detiene el resto. La imagen
  vieja queda en disco como huérfana para la limpieza de la
  fase 4, y el resultado lo dice.
- Resultado por servicio: sin cambio, actualizado y
  reiniciado, descargado sin reiniciar por estar parado,
  fallido o no comprobable. Digest no comprobable no
  reinicia y se dice como tal, sin fingir sin cambio.
- Acción de descargar o refrescar en la ficha del `.image`
  por la misma vía, con aviso de compartido y sin reiniciar
  servicios: aplicar es Update de la tarjeta o Restart.
- Update en tarjeta y ficha. La propia se permite con aviso
  expreso de corte; si corre y podría reiniciarse, pide
  reautenticación reciente antes de nacer el trabajo.
- La unidad del `.image` referenciado entra en el hub de
  logs de la tarjeta, con el mismo gesto que el `.build` en
  el PR 4. Registro por elemento en el journal y salida
  mezclada en el flujo, como el resto de acciones.

## Capabilities

### New Capabilities

- Ninguna: Update nace dentro del modelo, la interfaz, la
  superficie API y los registros que ya existen.

### Modified Capabilities

- `modelo`: Update resuelto contra el grafo, fuentes
  deduplicadas, digest antes y después y reinicio solo de
  lo que corría y cambió.
- `ui`: botón Update en tarjeta y ficha, diálogo de
  confirmación con la lista exacta y aviso de corte en la
  propia, y acción de descargar en la ficha del `.image`.
- `api-shell`: rutas de plan y ejecución de Update de
  tarjeta y de entidad `.image`, con trabajo `202` al
  ejecutar y reautenticación en la propia en marcha.
- `registros`: la unidad del `.image` referenciado entra en
  el lector del hub de la tarjeta, para que su salida del
  journal se lea en el flujo.

## Impact

- Backend: módulo de Update sobre el modelo y los trabajos
  ya existentes, puerto nuevo de pull de Podman separado
  del inventario y del borrador, con su doble para pruebas,
  y membresía del hub ampliada a los `.image` referenciados;
  sin dependencias nuevas.
- Frontend: diálogo de confirmación en el molde del Down y
  del Build, botón en tarjeta y ficha, acción de descargar
  en la ficha del `.image` y etiqueta de acción en curso
  para el tipo `update`.
- Fuera, con su fase: gobierno del auto-update nativo y su
  temporizador, comprobación manual y periódica, actualizar
  seleccionados o todo, vuelta atrás y Ajustes —fase 5—;
  limpieza de la imagen huérfana —fase 4—. Update no marca
  actualización disponible ni revertida, no anota digest
  para volver atrás y no comprueba nada periódicamente.

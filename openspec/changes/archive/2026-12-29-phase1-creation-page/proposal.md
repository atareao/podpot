# Proposal

## Why

El panel ya enseña tarjetas por etiqueta y acciona respetando el
grafo, pero crear sigue siendo el formulario del producto anterior:
siempre visible en la página principal, con `.pod` creable y sin
`.image` ni `.build`, y sin escribir la etiqueta `podpot.stack` que
agrupa. Este es el PR 5 de la fase 1 del plan `plans/PLAN-033.md` y
cierra el issue #74 en su forma provisional declarada: página propia
de creación con los tres caminos de la especificación, terminando en
el formulario tipado extendido porque el editor seguro es fase 2.

## What Changes

- Página propia de creación con tres caminos: tarjeta nueva
  (nombre de tarjeta y del primer servicio), servicio en una
  tarjeta existente elegida de las descubiertas y recurso
  `volume`, `network`, `image` o `build`. La etiqueta
  `podpot.stack` va ya puesta en los dos primeros; el recurso nace
  sin etiqueta. Plantillas mínimas válidas de los cinco tipos
  precargadas en el formulario tipado. Nada se arranca al crear;
  guardar escribe atómicamente y hace daemon-reload, como hoy. La
  interfaz dice que el editor llega en la fase 2 y no vende el
  formulario como editor, y que la plantilla no escribe
  `AutoUpdate=` hasta la fase 5.
- `.pod` deja de ser creable y editable; un `.pod` existente se
  enseña no soportado y su edición se rechaza con motivo.
  `.image` y `.build` se crean y editan en sus campos mínimos
  modelados.
- Conflicto de nombre de archivo bloqueado y enseñado; nombres de
  tarjeta y servicio validados antes de tocar disco; inyección por
  salto de línea y controles rechazada como hoy.
- La edición tipada aprende la etiqueta y las referencias por
  archivo para no bloquear de más ni perder el modelo al guardar;
  todo lo demás sigue en `unmodelled_content`. Borrar sigue siendo
  el borrado actual con reautenticación y guarda de identidad
  propia; el borrado por capas es fase 2 y no se finge.
- Atajo desde la tarjeta a crear servicio en ella y desde
  recursos a crear recurso. La página principal pierde el
  formulario siempre visible.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `quadlet-creation`: cinco tipos gobernados, etiqueta de tarjeta
  y referencias por archivo en el borrador tipado, `.pod` fuera.
- `quadlet-edition`: edición de `.image` y `.build`, etiqueta y
  referencias conservadas, `.pod` no editable.
- `ui`: página de creación con tres caminos y atajos, sin
  formulario siempre visible en la principal.

## Impact

- Backend: `backend/src/quadlet/mod.rs` y `service.rs`,
  `backend/src/api/quadlets.rs`.
- Frontend: página de creación nueva, ruta en `App.tsx`, página
  principal sin formulario incrustado, atajos en el panel.
- Sin cambios de workflows ni de despliegue. La API vieja de
  unidades y el código de prefijo conviven un PR más, peso muerto
  declarado hasta el PR 6.

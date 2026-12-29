# Proposal

## Why

Los PR 1 y 2 de la fase 1 dejaron el descubrimiento y el modelo de
tres verdades en backend, servidos por `GET /api/v1/model` y su canal
en vivo, pero el panel sigue enseñando la casa vieja: unidades
agrupadas por prefijo de nombre y `groups.toml`, con los recursos
dentro del grupo contando en estado y en acciones en lote.

Este es el PR 3 de la fase 1 del plan `plans/PLAN-033.md`: la
superficie nueva del panel sobre el modelo. Las acciones de tarjeta
adaptadas al grafo son el PR 4 y la página de creación con tres
caminos el PR 5; este PR no los adelanta.

## What Changes

- Vista principal de tarjetas consumiendo `/api/v1/model` y su stream:
  tarjetas por `Label=podpot.stack`, tarjeta propia sin etiqueta,
  estado agregado honesto, servicios con estado individual,
  referencias a recursos y discrepancias explicadas. Sin consumo
  todavía; el hueco no se rellena con ceros fingidos.
- Ficha de servicio y de recurso con las tres verdades: archivo y
  ruta, unidad esperada y su estado, objeto real y su estado, los
  tres nombres cuando difieren, imagen declarada, política
  `AutoUpdate=` declarada, referencias y discrepancias. Logs y
  edición se abren desde la ficha reutilizando el visor y el
  formulario actuales, con sus guardas.
- Zona de recursos sin dueña: cada recurso una vez, con quién lo usa,
  marca de compartido con las tarjetas implicadas y recursos sin uso
  visibles.
- Zona de externos: objetos sin Quadlet por tipo, marcados *sin
  Quadlet*, sin acciones y con el aviso de que su salida llega con la
  limpieza de la fase 4. Archivos no soportados y excluidos visibles
  con su motivo, sin acciones.
- Filtros de búsqueda, tipo y estado en una línea, envolviendo en
  móvil sin esconder acciones: la mitad de layout del issue #74. La
  búsqueda casa por tarjeta, servicio, recurso, externo y archivo.
- Capas degradadas enseñadas sin romper el panel: sin bus o sin
  socket, la capa se marca y el resto se sigue viendo.
- Acciones individuales actuales reutilizadas sobre la identidad
  nueva. Acciones de tarjeta en lote desactivadas con motivo visible
  hasta el PR 4: regresión temporal declarada, preferible a parar una
  red compartida por la puerta de atrás. Lo que el modelo aún no
  acciona —editar o borrar `.image` y `.build`, actuar sobre lo
  bloqueado o no cargado— se desactiva diciendo por qué.
- La creación sigue siendo el formulario actual en su sitio hasta el
  PR 5. Ninguna vista agrupa por prefijo ni lee `groups.toml`; el
  campo `stack` ya no se consume aunque la API vieja lo siga
  publicando hasta el PR 6.

## Capabilities

### New Capabilities

- Ninguna: el modelo ya nació en el PR 2.

### Modified Capabilities

- `ui`: panel de tarjetas, recursos y externos sobre el modelo,
  filtros en una línea, fichas con tres verdades, capas degradadas y
  acciones de lote desactivadas con motivo hasta el PR 4.

## Impact

- Frontend: tipos y cliente del modelo, hook del canal del modelo,
  filtrado puro del modelo, componente de panel nuevo y página
  principal consumiendo el modelo. Las mutaciones existentes
  invalidan también el modelo.
- Backend: intacto. El contrato del PR 2 basta para consumirlo.
- Los componentes de grupo y tabla por stack quedan sin consumidor en
  el panel; su retirada completa, con la API vieja, es el PR 6.

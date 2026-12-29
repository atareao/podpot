# Design

## Contexto

El modelo del PR 2 ya publica tarjetas, servicios, recursos,
externos, no gobernados, referencias, discrepancias y salud por capa
en una instantánea completa, con canal SSE que empuja instantáneas
reconstruidas. El panel actual consume la API vieja de unidades y
agrupa por el campo `stack`. Este PR cambia el consumidor, no el
contrato.

## Decisiones

- **Una instantánea, una caché.** La página pide `GET /api/v1/model`
  con React Query y el canal `GET /api/v1/model/stream` reemplaza la
  caché con cada evento `model`, como hacía el canal de unidades. Al
  reconectar, el servidor empuja una instantánea reconstruida: nunca
  se enseña una vieja como actual. Un evento ilegible se ignora.
- **Identidad por archivo.** Servicios y recursos se nombran y se
  accionan por su `id`, el nombre de archivo; la acción individual
  sigue yendo por nombre de unidad a la API existente, y editar,
  borrar e inspeccionar por nombre de archivo, como hoy. La página
  traduce servicio y recurso a la forma de unidad que los manejadores
  actuales ya saben operar, sin reconstruir nombres: la unidad sale
  de `systemd.expected_unit` y el archivo de `id`.
- **Filtrado puro y combinable.** Búsqueda, tipo y estado se aplican
  en una función pura sobre la instantánea, con tests propios. La
  búsqueda casa por tarjeta, servicio, recurso, externo y archivo;
  el tipo acota la zona o el tipo de recurso; el estado casa con el
  agregado de la tarjeta, el estado del servicio, el del recurso o
  el del externo. Sin coincidencias se enseña el vacío explícito.
- **Fichas sin rutas nuevas.** Detalle de tarjeta, servicio y recurso
  se enseñan en un modal sobre la vista principal, con enlaces entre
  fichas —referencia a recurso, quién usa un recurso— que cambian la
  ficha abierta sin navegar. Las rutas propias de ficha no se
  inventan en este PR.
- **Acciones honestas.** Las individuales actuales se conservan donde
  siguen teniendo sentido: arrancar, parar y reiniciar servicio y
  recurso, logs de servicio, editar y borrar con reautenticación y
  guarda de identidad propia. Se desactiva con motivo visible lo que
  aún no se puede accionar con seguridad: lote de tarjeta hasta el
  PR 4, editar y borrar `.image` y `.build` hasta el PR 5, actuar
  sobre entidades bloqueadas por discrepancia o con la unidad no
  cargada, y parar, editar o borrar la unidad propia, como hoy.
- **Sin estado derivado en efectos.** La selección de ficha y los
  filtros son estado de usuario; todo lo demás se deriva durante el
  render de la instantánea, para no repetir el
  `react-hooks/set-state-in-effect` del PR #83.
- **Métricas desde servicios.** Los recuentos del resumen se derivan
  de los servicios del modelo; los recursos ya no cuentan como
  elementos en marcha de ningún grupo.

## Riesgos

- La suite de frontend se reescribe en buena parte y solo CI la
  ejecuta entera: tipos revisados a mano y tests escritos contra
  nombres accesibles estables.
- El presupuesto de bundle puede resentirse con la superficie nueva;
  si CI lo rompe, se divide por rutas antes de subir el presupuesto.

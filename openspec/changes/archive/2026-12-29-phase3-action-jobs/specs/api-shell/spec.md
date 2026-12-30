## MODIFIED Requirements

### Requirement: Ruta de stream de trabajos

El servidor SHALL exponer `GET /api/v1/jobs/stream` como ruta
de negocio bajo `/api/v1/`, devolviendo un flujo
`text/event-stream` con los trabajos de acción de podpot (ver
la capability `progreso-de-trabajos`): instantánea de activos
y recientes al conectar y el trabajo entero en cada cambio.
SHALL admitirse únicamente `GET`, y la ruta SHALL quedar bajo
la protección del gate y las guardas SSE como el resto de la
superficie de negocio.

#### Scenario: Stream de trabajos disponible

- **WHEN** se pide `GET /api/v1/jobs/stream`
- **THEN** SHALL responder `200` con `Content-Type:
  text/event-stream` y la instantánea como primer evento

#### Scenario: Método no permitido en el stream de trabajos

- **WHEN** se usa un método distinto de `GET` sobre
  `/api/v1/jobs/stream`
- **THEN** la respuesta SHALL ser `405` con la envoltura
  `{error}` habitual

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la ruta de trabajos sin
  sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}` y
  NO SHALL abrir el flujo

### Requirement: Rutas del modelo

El servidor SHALL exponer `GET /api/v1/model` con la
instantánea completa del modelo —capas, tarjetas, servicios,
recursos, externos, no gobernados y discrepancias— dentro de
la envoltura `{data}`, tras el mismo gate de sesión que el
resto de la superficie de negocio. Una capa caída NO SHALL
convertir la respuesta en un 500: la instantánea la declara
degradada. La API vieja de unidades —listado, stream y acción
por nombre de unidad, con su campo `stack`— NO SHALL existir:
el modelo es la única vía de lectura y acción sobre la casa.

Las acciones del modelo SHALL exponerse como `POST
/api/v1/model/cards/{id}/{action}` y `POST
/api/v1/model/entities/{file}/{action}`, con `action` en
`start`, `stop` o `restart`, tras el gate y la guarda CSRF de
mutaciones. Con el preflight superado SHALL contestar `202`
con el trabajo creado —identificador, tipo, usuario, objetivo,
estado, elementos y horas— y la ejecución SHALL seguir en
segundo plano. Con el preflight bloqueado SHALL contestar el
desenlace `blocked` con resultado por elemento y su motivo y
código, sin crear trabajo. Una tarjeta o entidad que no
exista en el modelo SHALL contestar `404`; una acción
desconocida SHALL contestar `404` diciendo cuáles valen.

#### Scenario: Instantánea del modelo con sesión

- **WHEN** una sesión permitida pide `GET /api/v1/model`
- **THEN** SHALL responder `200` con la instantánea dentro de
  `data`

#### Scenario: Instantánea sin sesión

- **WHEN** en modo `oidc` se pide `GET /api/v1/model` sin
  sesión
- **THEN** SHALL responder `401` con la envoltura de error

#### Scenario: Acción de tarjeta como trabajo

- **WHEN** se para una tarjeta por su ruta del modelo y el
  preflight pasa
- **THEN** SHALL responder `202` con el trabajo creado y el
  resultado por servicio SHALL llegar por el trabajo, sin
  tocar los recursos referenciados

#### Scenario: Tarjeta bloqueada

- **WHEN** un servicio de la tarjeta está bloqueado
- **THEN** el desenlace SHALL ser `blocked`, ningún servicio
  SHALL accionarse, no SHALL nacer trabajo y cada resultado
  SHALL decir su motivo

#### Scenario: La API vieja ya no existe

- **WHEN** se pide `GET /api/v1/units` o
  `GET /api/v1/units/stream`
- **THEN** SHALL responder `404` con la envoltura de error,
  sin listado ni campo `stack`

## ADDED Requirements

### Requirement: Rutas de trabajo por identificador

El servidor SHALL exponer `GET /api/v1/jobs/{id}` con el
trabajo entero dentro de la envoltura `{data}`, tras el gate,
y `POST /api/v1/jobs/{id}/cancel` tras el gate y la guarda
CSRF de mutaciones. Un identificador ausente —nunca existió o
se perdió al reiniciar podpot— SHALL contestar `404` con
código `job_not_found` y el motivo dicho. Cancelar un trabajo
en cola SHALL contestar el trabajo cancelado; cancelar uno en
curso o terminado SHALL contestar `409` con código
`job_not_cancellable`.

#### Scenario: Consultar un trabajo

- **WHEN** se pide un trabajo de la ventana reciente por su
  identificador
- **THEN** SHALL responder su estado, progreso y resultado
  por elemento

#### Scenario: Trabajo que ya no está

- **WHEN** se pide un identificador ausente de la ventana
- **THEN** SHALL responder `404` con código `job_not_found`
  sin fingir desenlace

#### Scenario: Cancelar en cola y en curso

- **WHEN** se cancela un trabajo en cola y después se intenta
  cancelar uno en curso
- **THEN** el primero SHALL quedar cancelado y el segundo
  SHALL contestar `409` con código `job_not_cancellable`

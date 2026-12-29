# api-shell Specification

## MODIFIED Requirements

### Requirement: Rutas del modelo

El servidor SHALL exponer `GET /api/v1/model` con la instantánea
completa del modelo —capas, tarjetas, servicios, recursos, externos,
no gobernados y discrepancias— dentro de la envoltura `{data}`, tras
el mismo gate de sesión que el resto de la superficie de negocio. Una
capa caída NO SHALL convertir la respuesta en un 500: la instantánea
la declara degradada. La API vieja de unidades SHALL seguir viva
mientras el panel actual la use.

Las acciones del modelo SHALL exponerse como `POST
/api/v1/model/cards/{id}/{action}` y `POST
/api/v1/model/entities/{file}/{action}`, con `action` en `start`,
`stop` o `restart`, tras el gate y la guarda CSRF de mutaciones. La
respuesta SHALL llevar acción, objetivo, desenlace (`ok`, `partial`,
`failed` o `blocked`) y resultado por elemento con su estado o su
motivo y código. Una tarjeta o entidad que no exista en el modelo
SHALL contestar `404`; una acción desconocida SHALL contestar `404`
diciendo cuáles valen.

#### Scenario: Instantánea del modelo con sesión

- **WHEN** una sesión permitida pide `GET /api/v1/model`
- **THEN** SHALL responder `200` con la instantánea dentro de `data`

#### Scenario: Instantánea sin sesión

- **WHEN** en modo `oidc` se pide `GET /api/v1/model` sin sesión
- **THEN** SHALL responder `401` con la envoltura de error

#### Scenario: Acción de tarjeta con resultado por servicio

- **WHEN** se para una tarjeta por su ruta del modelo
- **THEN** SHALL responder el desenlace y el resultado de cada
  servicio, sin tocar los recursos referenciados

#### Scenario: Tarjeta bloqueada

- **WHEN** un servicio de la tarjeta está bloqueado
- **THEN** el desenlace SHALL ser `blocked`, ningún servicio SHALL
  accionarse y cada resultado SHALL decir su motivo

### Requirement: Guardas de acciones delicadas y unidad propia

La API SHALL proteger la unidad propia declarada con `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`: si se declara una de las dos variables SHALL declararse también la otra, y ambas SHALL validarse al arrancar. Parar la unidad propia SHALL responder `403` con código `protected_unit`; borrar o editar su Quadlet SHALL responder también `403` con código `protected_unit`; reiniciarla SHALL exigir autenticación reciente como acción delicada. Sin declaración, podpot NO SHALL adivinar la unidad propia por nombre. El listado de unidades y su stream SHALL publicar `protected: true` en la unidad propia declarada, para que el panel avise sin reconstruir la identidad.

Accionar una unidad que no sea lo descubierto en la raíz —no
esperada por ningún archivo descubierto o con procedencia de otra
ruta— SHALL responder `404` con código `unit_not_found` aunque
systemd la conozca, sin llamar a `StartUnit`, `StopUnit` ni
`RestartUnit`. Pedir los logs de una unidad así SHALL responder
también `404` con código `unit_not_found` sin abrir el flujo. En
binario de release, `PODPOT_SYSTEMD=fake` SHALL ser un error de
configuración y el proceso NO SHALL arrancar; el fake SHALL seguir
disponible en tests y desarrollo debug.

#### Scenario: Parar la unidad propia

- **WHEN** se para la unidad declarada en `PODPOT_SELF_UNIT`
- **THEN** SHALL responder `403` con código `protected_unit` y la unidad NO SHALL pararse

#### Scenario: Borrar la Quadlet propia

- **WHEN** se borra o edita el fichero declarado en `PODPOT_SELF_QUADLET`
- **THEN** SHALL responder `403` con código `protected_unit` y el fichero SHALL quedar intacto

#### Scenario: Identidad propia a medias

- **WHEN** se declara solo una de `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`
- **THEN** el arranque SHALL fallar nombrando la variable que falta

#### Scenario: Accionar una unidad fuera de la raíz

- **WHEN** se acciona una unidad generada desde otra ruta
- **THEN** SHALL responder `404` con código `unit_not_found` sin llamar a `StartUnit`, `StopUnit` ni `RestartUnit`

#### Scenario: Logs de una unidad fuera de la raíz

- **WHEN** se piden los logs de una unidad generada desde otra ruta
- **THEN** SHALL responder `404` con código `unit_not_found` sin abrir el flujo

#### Scenario: Fake en release

- **WHEN** un binario de release arranca con `PODPOT_SYSTEMD=fake`
- **THEN** SHALL fallar como error de configuración; en tests y debug el fake SHALL seguir disponible

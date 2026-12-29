## MODIFIED Requirements

### Requirement: Envoltura JSON única

Todas las rutas de negocio bajo `/api/v1/` SHALL responder con una envoltura JSON uniforme (un campo con los datos y, cuando proceda, un campo de error), también en los errores. Las **únicas excepciones** SHALL ser los flujos SSE (`GET /api/v1/model/stream`, `GET /api/v1/model/entities/{file}/logs/stream` y `GET /api/v1/jobs/stream`), que son respuestas continuas y no documentos únicos; aun así, el **contenido** de cada evento SHALL reutilizar la envoltura `{data}`.

#### Scenario: Respuesta de negocio correcta

- **WHEN** una ruta de negocio devuelve datos
- **THEN** la respuesta SHALL ser `200` con la envoltura JSON y los datos dentro

#### Scenario: Recurso desconocido

- **WHEN** se pide una ruta inexistente
- **THEN** la respuesta SHALL ser `404` con la misma envoltura y un error descriptivo

#### Scenario: Método no permitido

- **WHEN** se usa un método no permitido sobre una ruta existente
- **THEN** la respuesta SHALL ser `405` con la misma envoltura

#### Scenario: Fallbacks preservados en la ruta de creación

- **WHEN** se usa un método distinto de `POST` sobre `/api/v1/quadlets`
- **THEN** la respuesta SHALL ser `405` con la misma envoltura, preservando el fallback existente

#### Scenario: Fallbacks preservados en la ruta de una quadlet

- **WHEN** se usa un método distinto de `GET`/`PATCH`/`DELETE` sobre `/api/v1/quadlets/{name}`
- **THEN** la respuesta SHALL ser `405` con la misma envoltura

#### Scenario: El stream del modelo no usa la envoltura de documento único

- **WHEN** se pide `GET /api/v1/model/stream`
- **THEN** la respuesta SHALL ser un flujo `text/event-stream` (no un documento JSON único), y el contenido de cada evento SHALL usar la envoltura `{data}`

#### Scenario: El stream de trabajos no usa la envoltura de documento único

- **WHEN** se pide `GET /api/v1/jobs/stream`
- **THEN** la respuesta SHALL ser un flujo `text/event-stream` (no un documento JSON único), y el contenido de cada evento SHALL usar la envoltura `{data}`

### Requirement: Apagado ordenado

El servidor SHALL dejar de aceptar conexiones nuevas y cerrar los recursos ante una señal de terminación, incluidos los flujos SSE abiertos.

#### Scenario: Terminación limpia

- **WHEN** el proceso recibe `SIGTERM`
- **THEN** SHALL terminar el servidor y liberar el cliente D-Bus antes de salir

#### Scenario: Terminación con un stream abierto

- **WHEN** el proceso recibe `SIGTERM` con un cliente suscrito a un flujo SSE (`GET /api/v1/model/stream`, el de logs o `GET /api/v1/jobs/stream`)
- **THEN** SHALL cerrar el flujo SSE y completar el apagado sin bloquearse esperando a esa conexión

### Requirement: Ruta de stream de logs

El servidor SHALL exponer `GET /api/v1/model/entities/{file}/logs/stream` como ruta de negocio bajo `/api/v1/`, devolviendo un flujo `text/event-stream` con los logs del contenedor del servicio cuyo nombre de archivo es `{file}` (ver la capability `registros`). SHALL admitirse únicamente `GET`, y la ruta SHALL quedar bajo la protección del gate como el resto de la superficie de negocio. Un archivo que no sea un servicio descubierto en la raíz —recurso, no soportado o fuera de la raíz— SHALL responder `404` con código `unit_not_found` sin abrir el flujo. Si el servicio no tiene contenedor, SHALL responder un error explícito con la envoltura `{error}` en lugar de abrir el flujo.

#### Scenario: Stream de logs disponible

- **WHEN** se pide `GET /api/v1/model/entities/{file}/logs/stream` con un servicio descubierto que tiene contenedor
- **THEN** SHALL responder `200` con `Content-Type: text/event-stream`

#### Scenario: Método no permitido

- **WHEN** se usa un método distinto de `GET` sobre la ruta de logs
- **THEN** la respuesta SHALL ser `405` con la envoltura `{error}` habitual

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la ruta de logs sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}` y NO SHALL abrir el flujo

#### Scenario: Archivo que no es un servicio descubierto

- **WHEN** se piden los logs de un recurso, de un archivo no soportado o de uno fuera de la raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin abrir el flujo

#### Scenario: Servicio sin contenedor

- **WHEN** se piden los logs de un servicio sin contenedor
- **THEN** SHALL responder un error explícito con la envoltura `{error}` (no un flujo vacío)

### Requirement: Seguridad HTTP

Toda petición SHALL traer un `Host` permitido: uno de `PODPOT_ALLOWED_HOSTS` o un host loopback (`127.0.0.1`, `localhost`, `[::1]`) con el puerto de escucha o sin puerto. Un `Host` ausente, malformado o ajeno SHALL responder `403` con código `host_not_allowed` y la envoltura, en la API, en el panel y en la salud, sin tocar negocio. Toda mutación de la API —acciones del modelo, creación, edición, borrado y logout— SHALL exigir la cabecera `x-podpot-request: 1`; sin ella SHALL responder `403` con código `csrf_rejected` sin ejecutar nada, y el logout sin cabecera NO SHALL borrar la sesión. Si una mutación o un flujo SSE trae `Origin`, su host SHALL estar permitido y su esquema SHALL ser HTTP o HTTPS; en caso contrario SHALL responder `403` con código `origin_not_allowed`. Si `Sec-Fetch-Site` viene en una mutación y no es `same-origin` ni `none`, SHALL rechazarse como CSRF. El cuerpo de petición de la API SHALL limitarse a 1 MiB; por encima SHALL responder `413` con la envoltura. Toda respuesta —API, error, panel y SSE— SHALL llevar CSP restrictiva sin script inline ni eval, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Permissions-Policy` mínima y protección de framing con `frame-ancestors`; HSTS SHALL enviarse solo cuando el redirect OIDC configurado sea HTTPS. La capa NO SHALL romper la partición público/negocio ni el `404`/`405` con envoltura, y NO SHALL añadirse CORS.

#### Scenario: Mutación sin cabecera CSRF

- **WHEN** se pide una mutación de la API sin `x-podpot-request: 1`
- **THEN** SHALL responder `403` con código `csrf_rejected` y no ejecutar la acción

#### Scenario: Mutación con cabecera CSRF

- **WHEN** se pide una mutación de la API con `x-podpot-request: 1` y el resto de guardas en regla
- **THEN** SHALL ejecutarse con normalidad

#### Scenario: Host ajeno

- **WHEN** una petición a la API, al panel o a la salud trae un `Host` fuera de la lista y no loopback
- **THEN** SHALL responder `403` con código `host_not_allowed` y la envoltura

#### Scenario: Healthcheck loopback

- **WHEN** la salud se pide con `Host` loopback aunque el host público configurado sea otro
- **THEN** SHALL responder con normalidad

#### Scenario: Origin ajeno en mutación o SSE

- **WHEN** una mutación o un flujo SSE trae un `Origin` cuyo host no está permitido
- **THEN** SHALL responder `403` con código `origin_not_allowed`

#### Scenario: Cabeceras de seguridad

- **WHEN** se pide cualquier respuesta de la API, un error, el panel o un flujo SSE
- **THEN** SHALL llevar CSP, `nosniff`, `Referrer-Policy` y `Permissions-Policy`, y HSTS solo si el redirect configurado es HTTPS

#### Scenario: Cuerpo demasiado grande

- **WHEN** el cuerpo de una petición a la API supera 1 MiB
- **THEN** SHALL responder `413` con la envoltura de error

### Requirement: Guardas de acciones delicadas y unidad propia

La API SHALL proteger la unidad propia declarada con `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`: si se declara una de las dos variables SHALL declararse también la otra, y ambas SHALL validarse al arrancar. Parar la unidad propia SHALL responder `403` con código `protected_unit`; borrar o editar su Quadlet SHALL responder también `403` con código `protected_unit`; reiniciarla SHALL exigir autenticación reciente como acción delicada. Sin declaración, podpot NO SHALL adivinar la unidad propia por nombre. La instantánea del modelo SHALL marcar `protected: true` en la tarjeta y el servicio propios declarados, para que el panel avise sin reconstruir la identidad.

Accionar lo que no sea lo descubierto en la raíz —un archivo que
el modelo no conoce o una unidad con procedencia de otra ruta—
SHALL responder `404` con código `unit_not_found` aunque systemd
la conozca, sin llamar a `StartUnit`, `StopUnit` ni
`RestartUnit`. Pedir los logs de un archivo así SHALL responder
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

#### Scenario: Accionar fuera de la raíz

- **WHEN** se acciona una entidad que el modelo no descubre en la raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin llamar a `StartUnit`, `StopUnit` ni `RestartUnit`

#### Scenario: Logs fuera de la raíz

- **WHEN** se piden los logs de un archivo que no es un servicio descubierto en la raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin abrir el flujo

#### Scenario: Fake en release

- **WHEN** un binario de release arranca con `PODPOT_SYSTEMD=fake`
- **THEN** SHALL fallar como error de configuración; en tests y debug el fake SHALL seguir disponible

### Requirement: Rutas del modelo

El servidor SHALL exponer `GET /api/v1/model` con la instantánea
completa del modelo —capas, tarjetas, servicios, recursos, externos,
no gobernados y discrepancias— dentro de la envoltura `{data}`, tras
el mismo gate de sesión que el resto de la superficie de negocio. Una
capa caída NO SHALL convertir la respuesta en un 500: la instantánea
la declara degradada. La API vieja de unidades —listado, stream y
acción por nombre de unidad, con su campo `stack`— NO SHALL existir:
el modelo es la única vía de lectura y acción sobre la casa.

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

#### Scenario: La API vieja ya no existe

- **WHEN** se pide `GET /api/v1/units` o `GET /api/v1/units/stream`
- **THEN** SHALL responder `404` con la envoltura de error, sin
  listado ni campo `stack`

## REMOVED Requirements

### Requirement: Ruta de listado de unidades

**Reason**: El listado viejo publicaba el campo `stack` de la agrupación por prefijo y `groups.toml`, retirada al cerrar la fase 1; la instantánea del modelo lo sustituye.
**Migration**: Leer `GET /api/v1/model` y accionar por las rutas del modelo, como explica la guía de migración de la fase 1.

### Requirement: Ruta de stream de unidades

**Reason**: El canal viejo publicaba instantáneas del listado retirado; el canal del modelo lo sustituye.
**Migration**: Suscribirse a `GET /api/v1/model/stream`.

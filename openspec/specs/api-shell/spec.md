# api-shell Specification

## Purpose
El servidor HTTP de podpot: arranque, envoltura JSON única de las respuestas, ruta de salud, manejo de errores y apagado ordenado.

## Requirements

### Requirement: Envoltura JSON única

Todas las rutas de negocio bajo `/api/v1/` SHALL responder con una envoltura JSON uniforme (un campo con los datos y, cuando proceda, un campo de error), también en los errores. Las **únicas excepciones** SHALL ser los flujos SSE (`GET /api/v1/units/stream` y `GET /api/v1/jobs/stream`), que son respuestas continuas y no documentos únicos; aun así, el **contenido** de cada evento SHALL reutilizar la envoltura `{data}`.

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

#### Scenario: El stream no usa la envoltura de documento único

- **WHEN** se pide `GET /api/v1/units/stream`
- **THEN** la respuesta SHALL ser un flujo `text/event-stream` (no un documento JSON único), y el contenido de cada evento SHALL usar la envoltura `{data}`

#### Scenario: El stream de trabajos no usa la envoltura de documento único

- **WHEN** se pide `GET /api/v1/jobs/stream`
- **THEN** la respuesta SHALL ser un flujo `text/event-stream` (no un documento JSON único), y el contenido de cada evento SHALL usar la envoltura `{data}`

### Requirement: Ruta de salud

El servidor SHALL exponer `GET /api/v1/health` sin autenticación, con solo el estado del proceso y el modo de autenticación activo (`oidc` o `disabled`). NO SHALL publicar la versión ni la dirección de escucha.

#### Scenario: Salud disponible

- **WHEN** el proceso está vivo y se llama a `GET /api/v1/health`
- **THEN** SHALL responder `200` con el estado y el modo de autenticación, sin versión ni bind

#### Scenario: Salud anuncia el modo de auth

- **WHEN** se pide `GET /api/v1/health`
- **THEN** SHALL incluir en la respuesta el modo de autenticación activo (`oidc` o `disabled`)

#### Scenario: Salud accesible sin sesión

- **WHEN** en modo `oidc` se pide `GET /api/v1/health` sin sesión
- **THEN** SHALL responder con normalidad, sin exigir sesión


### Requirement: Apagado ordenado

El servidor SHALL dejar de aceptar conexiones nuevas y cerrar los recursos ante una señal de terminación, incluidos los flujos SSE abiertos.

#### Scenario: Terminación limpia

- **WHEN** el proceso recibe `SIGTERM`
- **THEN** SHALL terminar el servidor y liberar el cliente D-Bus antes de salir

#### Scenario: Terminación con un stream abierto

- **WHEN** el proceso recibe `SIGTERM` con un cliente suscrito a un flujo SSE (`GET /api/v1/units/stream` o `GET /api/v1/jobs/stream`)
- **THEN** SHALL cerrar el flujo SSE y completar el apagado sin bloquearse esperando a esa conexión

### Requirement: Ruta de creación de quadlets

El servidor SHALL exponer `POST /api/v1/quadlets` para crear una quadlet de un tipo soportado. La respuesta SHALL usar la envoltura existente `{data}`/`{error}`.

#### Scenario: Creación correcta

- **WHEN** se envía una petición válida de creación de quadlet
- **THEN** SHALL responder `201` (o `200`) con `{data}` conteniendo, al menos, el nombre de unidad generado

#### Scenario: Error de creación envuelto

- **WHEN** la creación falla con un error tipado
- **THEN** la respuesta SHALL usar `{error:{code,message}}` con el estado HTTP correspondiente al tipo de error

### Requirement: Ruta de consulta de quadlets

El servidor SHALL exponer `GET /api/v1/quadlets/{name}` para leer la definición de una quadlet existente, devolviendo su tipo y sus campos. La respuesta SHALL usar la envoltura existente `{data}`/`{error}`. Si el fichero no existe, SHALL producirse `NotFound` (`not_found`, `404`).

#### Scenario: Consulta correcta

- **WHEN** se pide una quadlet existente por su nombre de fichero
- **THEN** SHALL responder `200` con `{data}` conteniendo, al menos, el tipo (`kind`) y los campos de la quadlet

#### Scenario: Consulta de inexistente

- **WHEN** se pide un nombre de fichero que no existe en el directorio configurado
- **THEN** la respuesta SHALL ser `NotFound` (`not_found`, `404`) con la misma envoltura

### Requirement: Ruta de edición de quadlets

El servidor SHALL exponer `PATCH /api/v1/quadlets/{name}` para actualizar una quadlet existente. La respuesta SHALL usar la envoltura existente `{data}`/`{error}`.

#### Scenario: Edición correcta

- **WHEN** se envía una petición válida de edición de una quadlet existente
- **THEN** SHALL responder `200` con `{data}` conteniendo, al menos, el nombre de unidad afectado

#### Scenario: Error de edición envuelto

- **WHEN** la edición falla con un error tipado
- **THEN** la respuesta SHALL usar `{error:{code,message}}` con el estado HTTP correspondiente al tipo de error

### Requirement: Ruta de borrado de quadlets

El servidor SHALL exponer `DELETE /api/v1/quadlets/{name}` para borrar una quadlet existente. La respuesta SHALL usar la envoltura existente `{data}`/`{error}`.

#### Scenario: Borrado correcto

- **WHEN** se envía una petición válida de borrado de una quadlet existente
- **THEN** SHALL responder `200` con `{data}` confirmando el nombre de fichero borrado

#### Scenario: Error de borrado envuelto

- **WHEN** el borrado falla con un error tipado
- **THEN** la respuesta SHALL usar `{error:{code,message}}` con el estado HTTP correspondiente al tipo de error

### Requirement: Ruta de listado de unidades

El servidor SHALL exponer `GET /api/v1/units` devolviendo las quadlets del usuario con su estado. La respuesta SHALL usar la envoltura existente `{data}`/`{error}`. Por cada quadlet SHALL publicar, además de su nombre de unidad y sus estados, su **nombre de fichero** (`file_name`), que es la identidad con la que operan `PATCH`/`DELETE /api/v1/quadlets/{name}`. NUNCA SHALL publicar la ruta del sistema de ficheros de la que procede la unidad.

#### Scenario: Listado con la identidad real de cada quadlet

- **WHEN** se llama a `GET /api/v1/units` y hay quadlets instaladas
- **THEN** SHALL responder `200` con `{data}` conteniendo, por cada quadlet, al menos su `name`, `active_state`, `sub_state`, `unit_file_state` y su `file_name` (el basename del fichero de la quadlet, p. ej. `web.container`)

#### Scenario: La ruta no se publica

- **WHEN** se inspecciona cualquier unidad del listado
- **THEN** SHALL contener el nombre de fichero pero NO la ruta del sistema de ficheros de la que systemd la generó

#### Scenario: Sin quadlets

- **WHEN** el usuario no tiene quadlets instaladas
- **THEN** SHALL responder `200` con `{data}` como array vacío

### Requirement: Ruta de stream de unidades

El servidor SHALL exponer `GET /api/v1/units/stream` como ruta de negocio bajo `/api/v1/`, devolviendo un flujo `text/event-stream` con la instantánea de las quadlets (ver la capability `unidades-en-vivo`). El método `GET` SHALL ser el único admitido.

#### Scenario: Stream disponible

- **WHEN** se pide `GET /api/v1/units/stream`
- **THEN** SHALL responder `200` con `Content-Type: text/event-stream`

#### Scenario: Método no permitido en el stream

- **WHEN** se usa un método distinto de `GET` sobre `/api/v1/units/stream`
- **THEN** la respuesta SHALL ser `405` con la envoltura `{error}` habitual

### Requirement: Partición público/negocio

En modo `oidc`, el servidor SHALL servir la superficie de negocio tras un gate que exige sesión válida y permitida, y SHALL mantener públicas únicamente la salud y las rutas de login, callback y logout. Sin sesión SHALL responder `401`; con sesión de una identidad fuera de la lista permitida SHALL responder `403` con código `forbidden` y cookie borrada. Un método no permitido sobre una ruta de negocio SHALL seguir respondiendo `405` con la envoltura, con independencia de la sesión.

#### Scenario: Superficie de negocio protegida

- **WHEN** en modo `oidc` se pide cualquier ruta de negocio sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}`

#### Scenario: Sesión no permitida

- **WHEN** en modo `oidc` se pide cualquier ruta de negocio con sesión de una identidad fuera de la lista permitida
- **THEN** SHALL responder `403` con código `forbidden`, la envoltura `{error}` y la cookie borrada

#### Scenario: Método no permitido conserva 405

- **WHEN** se usa un método no permitido sobre una ruta de negocio existente
- **THEN** SHALL responder `405` con la envoltura, preservando el fallback existente

### Requirement: Ruta de stream de logs

El servidor SHALL exponer `GET /api/v1/units/{name}/logs/stream` como ruta de negocio bajo `/api/v1/`, devolviendo un flujo `text/event-stream` con los logs del contenedor de la unidad (ver la capability `registros`). SHALL admitirse únicamente `GET`, y la ruta SHALL quedar bajo la protección del gate como el resto de la superficie de negocio. Si la unidad no tiene contenedor, SHALL responder un error explícito con la envoltura `{error}` en lugar de abrir el flujo.

#### Scenario: Stream de logs disponible

- **WHEN** se pide `GET /api/v1/units/{name}/logs/stream` con una unidad que tiene contenedor
- **THEN** SHALL responder `200` con `Content-Type: text/event-stream`

#### Scenario: Método no permitido

- **WHEN** se usa un método distinto de `GET` sobre la ruta de logs
- **THEN** la respuesta SHALL ser `405` con la envoltura `{error}` habitual

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la ruta de logs sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}` y NO SHALL abrir el flujo

#### Scenario: Unidad sin contenedor

- **WHEN** se piden los logs de una unidad sin contenedor
- **THEN** SHALL responder un error explícito con la envoltura `{error}` (no un flujo vacío)

### Requirement: Ruta de stream de trabajos

El servidor SHALL exponer `GET /api/v1/jobs/stream` como ruta de negocio bajo `/api/v1/`, devolviendo un flujo `text/event-stream` con el progreso de los jobs de systemd (ver la capability `progreso-de-trabajos`). SHALL admitirse únicamente `GET`, y la ruta SHALL quedar bajo la protección del gate como el resto de la superficie de negocio.

#### Scenario: Stream de trabajos disponible

- **WHEN** se pide `GET /api/v1/jobs/stream`
- **THEN** SHALL responder `200` con `Content-Type: text/event-stream`

#### Scenario: Método no permitido en el stream de trabajos

- **WHEN** se usa un método distinto de `GET` sobre `/api/v1/jobs/stream`
- **THEN** la respuesta SHALL ser `405` con la envoltura `{error}` habitual

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la ruta de trabajos sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}` y NO SHALL abrir el flujo

### Requirement: Rutas de autenticación con logout público

El servidor SHALL exponer `GET /api/v1/auth/login`, `GET /api/v1/auth/callback` y `POST /api/v1/auth/logout` como rutas públicas, y `GET /api/v1/auth/session` como ruta protegida (ver la capability `autenticacion`). La respuesta de sesión SHALL publicar `sub`, email, `auth_time` y `recent_auth_until`, y NO SHALL publicar grupos.

#### Scenario: Login y callback públicos

- **WHEN** en modo `oidc` se piden `GET /api/v1/auth/login` o `GET /api/v1/auth/callback`
- **THEN** SHALL atenderse sin exigir sesión

#### Scenario: Sesión protegida

- **WHEN** en modo `oidc` se pide `GET /api/v1/auth/session` sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}`

#### Scenario: Sesión con ventana de autenticación reciente

- **WHEN** en modo `oidc` se pide `GET /api/v1/auth/session` con sesión válida y permitida
- **THEN** SHALL responder `sub`, email, `auth_time` y `recent_auth_until`, sin grupos

#### Scenario: Logout público

- **WHEN** en modo `oidc` se pide `POST /api/v1/auth/logout` sin sesión válida
- **THEN** SHALL responder con éxito y SHALL emitir la cookie de borrado

### Requirement: Seguridad HTTP

Toda petición SHALL traer un `Host` permitido: uno de `PODPOT_ALLOWED_HOSTS` o un host loopback (`127.0.0.1`, `localhost`, `[::1]`) con el puerto de escucha o sin puerto. Un `Host` ausente, malformado o ajeno SHALL responder `403` con código `host_not_allowed` y la envoltura, en la API, en el panel y en la salud, sin tocar negocio. Toda mutación de la API —acciones de unidad, creación, edición, borrado y logout— SHALL exigir la cabecera `x-podpot-request: 1`; sin ella SHALL responder `403` con código `csrf_rejected` sin ejecutar nada, y el logout sin cabecera NO SHALL borrar la sesión. Si una mutación o un flujo SSE trae `Origin`, su host SHALL estar permitido y su esquema SHALL ser HTTP o HTTPS; en caso contrario SHALL responder `403` con código `origin_not_allowed`. Si `Sec-Fetch-Site` viene en una mutación y no es `same-origin` ni `none`, SHALL rechazarse como CSRF. El cuerpo de petición de la API SHALL limitarse a 1 MiB; por encima SHALL responder `413` con la envoltura. Toda respuesta —API, error, panel y SSE— SHALL llevar CSP restrictiva sin script inline ni eval, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Permissions-Policy` mínima y protección de framing con `frame-ancestors`; HSTS SHALL enviarse solo cuando el redirect OIDC configurado sea HTTPS. La capa NO SHALL romper la partición público/negocio ni el `404`/`405` con envoltura, y NO SHALL añadirse CORS.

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

# api-shell Specification

## Purpose
El servidor HTTP de podpot: arranque, envoltura JSON única de las respuestas, ruta de salud, manejo de errores y apagado ordenado.

## Requirements

### Requirement: Envoltura JSON única

Todas las rutas de negocio bajo `/api/v1/` SHALL responder con una envoltura JSON uniforme (un campo con los datos y, cuando proceda, un campo de error), también en los errores. Las **únicas excepciones** SHALL ser los flujos SSE (`GET /api/v1/model/stream`, `GET /api/v1/model/cards/{id}/logs/stream` y `GET /api/v1/jobs/stream`), que son respuestas continuas y no documentos únicos; aun así, el **contenido** de cada evento SHALL reutilizar la envoltura `{data}`.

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

- **WHEN** se usa un método distinto de `GET` sobre `/api/v1/quadlets/{name}`
- **THEN** la respuesta SHALL ser `405` con la misma envoltura

#### Scenario: El stream del modelo no usa la envoltura de documento único

- **WHEN** se pide `GET /api/v1/model/stream`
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

- **WHEN** el proceso recibe `SIGTERM` con un cliente suscrito a un flujo SSE (`GET /api/v1/model/stream`, el de logs o `GET /api/v1/jobs/stream`)
- **THEN** SHALL cerrar el flujo SSE y completar el apagado sin bloquearse esperando a esa conexión

### Requirement: Ruta de consulta de quadlets

El servidor SHALL exponer `GET /api/v1/quadlets/{name}` para leer la definición de una quadlet existente, devolviendo su tipo y sus campos. La respuesta SHALL usar la envoltura existente `{data}`/`{error}`. Si el fichero no existe, SHALL producirse `NotFound` (`not_found`, `404`).

#### Scenario: Consulta correcta

- **WHEN** se pide una quadlet existente por su nombre de fichero
- **THEN** SHALL responder `200` con `{data}` conteniendo, al menos, el tipo (`kind`) y los campos de la quadlet

#### Scenario: Consulta de inexistente

- **WHEN** se pide un nombre de fichero que no existe en el directorio configurado
- **THEN** la respuesta SHALL ser `NotFound` (`not_found`, `404`) con la misma envoltura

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

El servidor SHALL exponer `GET /api/v1/model/cards/{id}/logs/stream` como ruta de negocio bajo `/api/v1/`, devolviendo un flujo `text/event-stream` con los logs de journald de la tarjeta cuya identidad es `{id}` (ver la capability `registros`). SHALL admitirse únicamente `GET`, y la ruta SHALL quedar bajo la protección del gate y las guardas SSE como el resto de la superficie de negocio. Una identidad que no sea una tarjeta del modelo SHALL responder `404` con código `unit_not_found` sin abrir el flujo. Sin journal alcanzable SHALL abrirse el flujo con el estado degradado dicho, no un error que tumbe el visor. La ruta por entidad SHALL dejar de existir.

#### Scenario: Stream de logs disponible

- **WHEN** se pide `GET /api/v1/model/cards/{id}/logs/stream` con una tarjeta del modelo
- **THEN** SHALL responder `200` con `Content-Type: text/event-stream`

#### Scenario: Método no permitido

- **WHEN** se usa un método distinto de `GET` sobre la ruta de logs
- **THEN** la respuesta SHALL ser `405` con la envoltura `{error}` habitual

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la ruta de logs sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}` y NO SHALL abrir el flujo

#### Scenario: Tarjeta desconocida

- **WHEN** se piden los logs de una identidad que no es una tarjeta del modelo
- **THEN** SHALL responder `404` con código `unit_not_found` sin abrir el flujo

#### Scenario: Sin journal alcanzable

- **WHEN** se piden los logs de una tarjeta sin journal alcanzable
- **THEN** el flujo SHALL abrirse con el estado degradado, su motivo y el montaje que falta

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

### Requirement: Ruta de stream de consumo

El servidor SHALL exponer `GET /api/v1/usage/stream`
como ruta de negocio bajo `/api/v1/`, devolviendo un
flujo `text/event-stream` con la instantánea de consumo
entera al conectar y en cada ciclo de muestreo (ver la
capability `consumo`). SHALL admitirse únicamente `GET`,
y la ruta SHALL quedar bajo la protección del gate y las
guardas SSE como el resto de la superficie de negocio.
Sin socket de Podman alcanzable SHALL abrirse el flujo
con el estado degradado dicho, no un error que tumbe el
panel.

#### Scenario: Stream de consumo disponible

- **WHEN** se pide `GET /api/v1/usage/stream`
- **THEN** SHALL responder `200` con
  `Content-Type: text/event-stream` y la instantánea de
  consumo como primer evento

#### Scenario: Método no permitido en el stream de consumo

- **WHEN** se usa un método distinto de `GET` sobre
  `/api/v1/usage/stream`
- **THEN** la respuesta SHALL ser `405` con la envoltura
  `{error}` habitual

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la ruta de consumo sin
  sesión válida
- **THEN** SHALL responder `401` con la envoltura
  `{error}` y NO SHALL abrir el flujo ni despertar el
  colector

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

La API SHALL proteger la unidad propia declarada con
`PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`: si se declara una de
las dos variables SHALL declararse también la otra, y ambas SHALL
validarse al arrancar. Parar la unidad propia SHALL responder
`403` con código `protected_unit`; borrar su Quadlet SHALL
responder también `403` con código `protected_unit`; editarla por
el pipeline seguro SHALL permitirse validada sin aplicar hasta el
siguiente reinicio; reiniciarla SHALL exigir autenticación
reciente como acción delicada. Sin declaración, podpot NO SHALL
adivinar la unidad propia por nombre. La instantánea del modelo
SHALL marcar `protected: true` en la tarjeta y el servicio propios
declarados, para que el panel avise sin reconstruir la identidad.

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
- **THEN** SHALL responder `403` con código `protected_unit` y la
  unidad NO SHALL pararse

#### Scenario: Borrar la Quadlet propia

- **WHEN** se borra el fichero declarado en `PODPOT_SELF_QUADLET`
- **THEN** SHALL responder `403` con código `protected_unit` y el
  fichero SHALL quedar intacto

#### Scenario: Editar la Quadlet propia

- **WHEN** se edita el fichero declarado en `PODPOT_SELF_QUADLET`
  por la API de contenido
- **THEN** SHALL guardarse validado sin aplicar hasta el siguiente
  reinicio

#### Scenario: Identidad propia a medias

- **WHEN** se declara solo una de `PODPOT_SELF_UNIT` y
  `PODPOT_SELF_QUADLET`
- **THEN** el arranque SHALL fallar nombrando la variable que falta

#### Scenario: Accionar fuera de la raíz

- **WHEN** se acciona una entidad que el modelo no descubre en la
  raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin
  llamar a `StartUnit`, `StopUnit` ni `RestartUnit`

#### Scenario: Logs fuera de la raíz

- **WHEN** se piden los logs de un archivo que no es un servicio
  descubierto en la raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin
  abrir el flujo

#### Scenario: Fake en release

- **WHEN** un binario de release arranca con `PODPOT_SYSTEMD=fake`
- **THEN** SHALL fallar como error de configuración; en tests y
  debug el fake SHALL seguir disponible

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

### Requirement: Rutas de contenido del editor

El servidor SHALL exponer el contenido crudo de un Quadlet
descubierto como `GET /api/v1/editor/quadlets/{file}/content`,
`PUT` sobre la misma ruta para guardar y `POST` sobre la misma
ruta para crear sin pisar, sus copias como `GET
/api/v1/editor/quadlets/{file}/backups`, su restauración como
`POST /api/v1/editor/quadlets/{file}/restore` y el estado del
generador como `GET /api/v1/editor/generator`, tras el gate de
sesión de la superficie de negocio. Abrir SHALL devolver texto,
huella, copias, estado del generador y si el archivo es la Quadlet
propia dentro de la envoltura `{data}` sin pedir reautenticación
reciente. Guardar, crear y restaurar SHALL exigir la guarda CSRF
de mutaciones y autenticación reciente, con `403` y código
`reauth_required` si no la hay, sin tocar el disco. La Quadlet
propia declarada SHALL poder guardarse, crearse y restaurarse por
esta vía; parar y borrar siguen bloqueados.

El contenido de un archivo referenciado SHALL exponerse como `GET
/api/v1/editor/references/{entity}/content` y sus copias como `GET
/api/v1/editor/references/{entity}/backups`, con la clave y el
valor declarados en la consulta, guardar como `PUT` sobre la ruta
de contenido y restaurar como `POST
/api/v1/editor/references/{entity}/restore`, con clave y valor
declarados en el cuerpo. El servidor SHALL resolver la tripleta
contra el modelo reconstruido y NO SHALL aceptar una ruta libre:
lo no declarado SHALL contestar `404` con código
`reference_not_found` sin leerlo y lo declarado no editable SHALL
contestar `409` con código `reference_not_editable` y detalle con
motivo, ruta resuelta y montaje que falta si procede. Abrir, listar
copias, guardar y restaurar un referenciado SHALL exigir
autenticación reciente antes de resolver o leer, y guardar y
restaurar además la guarda CSRF de mutaciones. Cada guardado,
creación y restauración SHALL registrarse en el journal con actor,
archivo, acción y resultado, nunca con contenido ni con la salida
del generador.

Mover un servicio y renombrar una tarjeta SHALL exponerse como
plan y ejecución: `POST /api/v1/editor/services/{file}/move/plan`
y `POST /api/v1/editor/services/{file}/move`, y
`POST /api/v1/editor/cards/{id}/rename/plan` y
`POST /api/v1/editor/cards/{id}/rename`, con el destino en el
cuerpo —nombre de tarjeta o nulo para tarjeta propia al mover—.
El servidor SHALL resolver servicio y tarjeta contra el modelo
reconstruido: lo no descubierto SHALL contestar `404` sin tocar
disco y la tarjeta propia de podpot SHALL contestar `403` con
código `protected_unit`. El plan SHALL devolver origen, destino,
si el destino ya existe, la lista exacta de archivos con su
huella y si ya está en el destino, sin escribir nada. Ejecutar
SHALL llevar además las huellas del plan y SHALL exigir que la
membresía y cada huella sigan siendo las enseñadas: si no, no
SHALL escribirse ninguno. Plan y ejecución SHALL exigir la
guarda CSRF de mutaciones y autenticación reciente antes de
resolver o tocar el disco. Cada ejecución SHALL registrarse en
el journal con actor, acción, origen, destino, archivos y
resultado, nunca con contenido.

#### Scenario: Abrir contenido con sesión

- **WHEN** una sesión permitida abre un Quadlet descubierto
- **THEN** SHALL responder `200` con texto, huella, copias, estado
  del generador y marca de propia dentro de `data`

#### Scenario: Guardar sin autenticación reciente

- **WHEN** se guarda con autenticación de más de 15 minutos
- **THEN** SHALL responder `403` con código `reauth_required` y el
  archivo SHALL quedar intacto

#### Scenario: Guardar la Quadlet propia

- **WHEN** se guarda la Quadlet propia declarada con autenticación
  reciente y el generador acepta el candidato
- **THEN** SHALL guardarse con copia y recarga, sin reiniciar

#### Scenario: Crear por la ruta de contenido

- **WHEN** se crea un archivo nuevo por la ruta de contenido
- **THEN** SHALL validarse en contexto, escribirse sin pisar y
  recargarse sin arrancar nada

#### Scenario: Referenciado no declarado

- **WHEN** se pide un referenciado cuya entidad, clave y valor no
  declara ningún archivo descubierto
- **THEN** SHALL responder `404` con `reference_not_found` sin leer
  ningún archivo

#### Scenario: Abrir referenciado sin autenticación reciente

- **WHEN** se abre un referenciado con autenticación de más de 15
  minutos
- **THEN** SHALL responder `403` con `reauth_required` sin enseñar
  contenido

#### Scenario: Plan de mover sin escribir

- **WHEN** se pide el plan de mover un servicio a una tarjeta
  que ya existe
- **THEN** SHALL responder con origen, destino, unión a la
  tarjeta existente y la lista de archivos con su huella, sin
  cambiar ningún archivo

#### Scenario: Ejecutar con huella vieja no escribe ninguno

- **WHEN** se ejecuta un renombrado y un archivo cambió desde
  el plan
- **THEN** SHALL responder conflicto nombrando el archivo y
  ningún archivo SHALL quedar escrito

#### Scenario: Mover la tarjeta propia de podpot

- **WHEN** se pide mover o renombrar la tarjeta propia de
  podpot, o unir un servicio a ella
- **THEN** SHALL responder `403` con código `protected_unit`
  sin tocar el disco

### Requirement: Detalle estructurado en el error

La envoltura de error SHALL llevar un campo `details` solo cuando
el desenlace lo necesita: contenido y huella actuales en conflicto,
salida del generador cuando el candidato no valida, ruta buscada
cuando el generador no está alcanzable, copia y huella nueva cuando
la recarga falla tras guardar, tamaño y límite cuando el contenido
no cabe, y motivo, ruta resuelta y montaje que falta cuando un
referenciado declarado no es editable. Sin detalle, la envoltura
SHALL ser exactamente código y mensaje como hasta ahora.

El detalle SHALL llevar además el archivo y el motivo cuando un
candidato de mover o renombrar bloquea el conjunto, y las listas
de restaurados y no restaurados y el archivo que falló cuando la
escritura múltiple queda parcial.

#### Scenario: Conflicto con detalle

- **WHEN** guardar contesta conflicto
- **THEN** el error SHALL llevar el contenido actual y su huella en
  `details`

#### Scenario: Error sin detalle

- **WHEN** un error no necesita detalle
- **THEN** la envoltura SHALL llevar solo código y mensaje

#### Scenario: Parcial con detalle

- **WHEN** la escritura de un renombrado falla a mitad y lo
  escrito se restaura
- **THEN** el error SHALL llevar código de parcial y el detalle
  con restaurados, no restaurados y el archivo que falló

### Requirement: Límite de cuerpo del editor

Las rutas del editor SHALL llevar límite de cuerpo propio de 6 MiB
más 64 KiB, el sobre exacto de un contenido de 1 MiB en JSON en el
peor caso de escape. El resto de la API SHALL seguir acotado a
1 MiB. Un cuerpo por encima del límite que le toca SHALL contestar
`413` con código `payload_too_large` y la envoltura de la casa.

#### Scenario: Contenido dentro del límite con escapes

- **WHEN** se guarda un contenido de 1 MiB cuyo JSON ocupa más de
  1 MiB por los escapes
- **THEN** la petición SHALL atenderse y juzgarse por el límite de
  contenido

#### Scenario: Cuerpo por encima del límite del editor

- **WHEN** una ruta del editor recibe más de su límite
- **THEN** SHALL responder `413` con la envoltura de error

### Requirement: Rutas del borrado por capas

El servidor SHALL exponer el plan y la ejecución del borrado
por capas como rutas de negocio de mutación, con CSRF,
Origin y reautenticación reciente también en el plan:
`POST /api/v1/editor/cards/{id}/delete/plan` y
`POST /api/v1/editor/cards/{id}/delete` para la tarjeta, y
`POST /api/v1/editor/entities/{file}/delete/plan` y
`POST /api/v1/editor/entities/{file}/delete` para servicio y
recurso. El plan SHALL devolver la lista exacta de archivos
con su huella, unidades a parar, conservados, objeto real y
bloqueos. Ejecutar SHALL exigir las huellas enseñadas y, en
recurso, la casilla de objeto real y el nombre de volumen
escrito cuando aplique. Un bloqueo de preflight SHALL
responder con la envoltura `{error}` y detalle estructurado;
una ejecución con el preflight superado SHALL responder el
resultado por capas —entero, parcial o fallido— con lo parado,
lo borrado y sus copias, lo conservado y el objeto real.

#### Scenario: Plan exacto antes de confirmar

- **WHEN** se pide el plan de borrado de una tarjeta
- **THEN** la respuesta SHALL listar archivos con huella,
  unidades a parar y recursos conservados, sin tocar nada

#### Scenario: Sin reautenticación reciente nada se toca

- **WHEN** se pide plan o ejecución de borrado con la
  autenticación de más de 15 minutos
- **THEN** la respuesta SHALL ser `reauth_required` y nada
  SHALL pararse ni borrarse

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

### Requirement: Rutas de Down con plan exacto

`POST /api/v1/model/cards/{id}/down/plan` SHALL devolver el
plan exacto sin tocar nada y
`POST /api/v1/model/cards/{id}/down` SHALL ejecutar solo las
listas confirmadas, bloqueando con `409` si la membresía
cambió desde el plan o si el plan re-resuelto trae bloqueos.
Ambas rutas SHALL exigir autenticación reciente siempre,
también el plan, porque Down retira una red. La ejecución con
el preflight limpio SHALL contestar `202` con el trabajo de
acción, como el resto de acciones. La tarjeta propia SHALL
bloquear con `protected_unit` y una tarjeta desconocida con
`404`.

#### Scenario: Plan exacto antes de confirmar

- **WHEN** se pide el plan de Down de una tarjeta
- **THEN** la respuesta lista servicios, redes a retirar,
  redes respetadas con motivo y conservados, sin tocar nada

#### Scenario: Sin reautenticación reciente nada se toca

- **WHEN** se pide el plan o la ejecución sin autenticación
  reciente
- **THEN** la respuesta es `reauth_required` y nada se para
  ni se retira

#### Scenario: Ejecución como trabajo

- **WHEN** se ejecuta el Down confirmado con el preflight
  limpio
- **THEN** la respuesta es `202` con el trabajo y su progreso
  se sigue por el canal de trabajos

### Requirement: Rutas de Build

La API SHALL exponer plan y ejecución de Build de tarjeta y
de entidad `.build` como mutaciones con la cabecera CSRF y el
Origin juzgado, como el resto de acciones. Ejecutar con el
preflight entero en verde SHALL contestar `202` con el trabajo
de acción; un plan bloqueado SHALL contestar `409` sin crear
trabajo, y una membresía cambiada desde el plan SHALL
contestar `409` diciendo qué cambió. Build SHALL NOT pedir
reautenticación reciente: no retira ni reinicia nada.

#### Scenario: Build aceptado como trabajo

- **WHEN** se ejecuta un plan de Build confirmado y vigente
- **THEN** la respuesta es `202` con el trabajo y su progreso
  viaja por el canal de trabajos

#### Scenario: Plan cambiado

- **WHEN** la lista confirmada ya no casa con el modelo
- **THEN** la respuesta es `409` con el cambio dicho y no se
  crea trabajo

### Requirement: Rutas de Update

La API SHALL exponer plan y ejecución de Update de tarjeta
y de entidad `.image` como mutaciones con la cabecera CSRF
y el Origin juzgado, como el resto de acciones. Ejecutar
con el plan vigente SHALL contestar `202` con el trabajo de
acción; un plan bloqueado SHALL contestar `409` sin crear
trabajo, y una membresía cambiada desde el plan SHALL
contestar `409` diciendo qué cambió. Update de la tarjeta
propia en marcha SHALL pedir reautenticación reciente en el
plan y en la ejecución, porque podría reiniciarla; parada
o desde la ficha del `.image` SHALL NOT pedirla.

#### Scenario: Update aceptado como trabajo

- **WHEN** se ejecuta un plan de Update confirmado y vigente
- **THEN** la respuesta es `202` con el trabajo y su progreso
  viaja por el canal de trabajos

#### Scenario: Plan cambiado

- **WHEN** las listas confirmadas ya no casan con el modelo
- **THEN** la respuesta es `409` con el cambio dicho y no se
  crea trabajo

#### Scenario: Propia en marcha sin reautenticación reciente

- **WHEN** se pide el plan o la ejecución de la tarjeta
  propia en marcha sin autenticación reciente
- **THEN** la respuesta es `reauth_required` y nada se
  descarga ni se reinicia

### Requirement: Ruta de últimas acciones

`GET /api/v1/actions` SHALL atender tras el gate con la
envoltura de la casa: la fuente —journal o memoria—, el
estado del journal con su degradado si lo hay y las
últimas 100 acciones de más reciente a más antigua, cada
una con identificador, hora, actor, acción, objetivo y
resultado. Sin parámetros de filtro ni paginación. En
modo OIDC sin sesión SHALL contestar el `401` del gate;
en loopback sin sesión se atiende igual.

#### Scenario: Últimas acciones con sesión

- **WHEN** se piden las últimas acciones con sesión válida
- **THEN** la respuesta trae la fuente, el estado del
  journal y la lista acotada dentro de `data`

#### Scenario: Sin sesión en modo OIDC

- **WHEN** se piden sin cookie en modo OIDC
- **THEN** el gate contesta `401` con la envoltura y no se
  lee ningún journal

### Requirement: Ruta de terminal de un servicio

El servidor SHALL exponer
`GET /api/v1/model/entities/{file}/terminal/stream`
como ruta de negocio bajo `/api/v1/`, devolviendo un
WebSocket de terminal tras el upgrade (ver la
capability `terminal`). SHALL admitirse únicamente
`GET`, y la ruta SHALL quedar bajo la protección del
gate y las guardas de canal como el resto de la
superficie de negocio, con reautenticación reciente
comprobada antes de aceptar. Los rechazos anteriores
al upgrade SHALL viajar en la envoltura `{error}`
habitual con código estable, sin abrir flujo ni crear
exec.

#### Scenario: Terminal disponible

- **WHEN** se pide la terminal de un servicio en
  marcha con autenticación reciente
- **THEN** SHALL aceptarse el upgrade y el primer
  evento SHALL decir la shell elegida

#### Scenario: Método no permitido en la terminal

- **WHEN** se usa un método distinto de `GET` sobre la
  ruta de terminal
- **THEN** la respuesta SHALL ser `405` con la
  envoltura `{error}` habitual

#### Scenario: Rechazo antes del upgrade

- **WHEN** el servicio está parado, es el propio o no
  tiene shell
- **THEN** la respuesta SHALL ser el error tipado de
  la envoltura habitual y NO SHALL abrirse WebSocket
  ni crearse sesión

### Requirement: Ruta de diagnóstico de terminal

`POST /api/v1/model/entities/{file}/terminal/check`
SHALL ser superficie de negocio: gate con lista
revalidada en modo OIDC, Host permitido, Origin
juzgado y cabecera CSRF de mutación, con los rechazos
en la envoltura habitual y códigos estables. Sin
sesión en modo OIDC SHALL responder `401` con la
envoltura `{error}` sin sondear shell alguna. La ruta
NO SHALL abrir sesión, reservar hueco ni registrar:
es el diagnóstico legible de por qué una apertura se
rechazaría, porque un WebSocket de navegador no
expone el cuerpo del rechazo previo al upgrade.

#### Scenario: Diagnóstico sin cabecera CSRF

- **WHEN** se pide el diagnóstico sin la cabecera
  `x-podpot-request`
- **THEN** SHALL rechazarse como el resto de
  mutaciones sin sondear shell alguna

#### Scenario: Diagnóstico sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide el diagnóstico sin
  sesión válida
- **THEN** SHALL responder `401` con la envoltura
  `{error}` y NO SHALL crearse exec alguno

### Requirement: Rutas de limpieza protegida

`POST /api/v1/cleanup/plan` y `POST /api/v1/cleanup` SHALL ser
superficie de negocio en la mitad de mutaciones: gate con lista
revalidada en modo OIDC, Host permitido, Origin juzgado y
cabecera CSRF de mutación, con reautenticación reciente en las
dos y rechazos en la envoltura habitual con códigos estables.
El plan SHALL contestar categorías con lista exacta, bloqueos y
si es ejecutable, sin tocar nada. Ejecutar SHALL recibir la
selección exacta y los nombres de volumen escritos, bloquear sin
crear trabajo si un nombre no casa, la selección trae duplicados
o desconocidos, o el plan reconstruido bloquea entero
—`cleanup_blocked` o `cleanup_plan_changed` en conflicto— y, con
eso superado, contestar `202` con el trabajo de limpieza.

#### Scenario: Plan sin cabecera CSRF

- **WHEN** se pide el plan de limpieza sin la cabecera
  `x-podpot-request`
- **THEN** SHALL rechazarse como el resto de mutaciones sin
  calcular elegibilidad

#### Scenario: Ejecución aceptada como trabajo

- **WHEN** la selección confirmada sigue siendo huérfana y los
  nombres de volumen casan
- **THEN** la respuesta SHALL ser `202` con el trabajo y su
  desenlace SHALL llegar por el canal de trabajos

#### Scenario: Nombre de volumen que no casa

- **WHEN** un volumen seleccionado llega sin su nombre exacto
- **THEN** SHALL bloquearse sin crear trabajo y sin borrar nada

### Requirement: Rutas de Ajustes
La API SHALL servir `GET /api/v1/settings` en lecturas y `PUT /api/v1/settings` en mutaciones, tras el gate y con la guarda CSRF de mutaciones. La lectura SHALL traer valores, origen por clave y degradado dicho; el guardado SHALL rechazar valores inválidos enteros con error por clave y SHALL pedir reautenticación reciente solo cuando cambia la URL del webhook.

#### Scenario: Guardar sin tocar la URL
- **WHEN** se guardan preferencias sin cambiar la URL del webhook con sesión no reciente
- **THEN** el guardado SHALL aceptarse

#### Scenario: Cambiar la URL
- **WHEN** se pone, cambia o apaga la URL del webhook sin autenticación reciente
- **THEN** SHALL contestar `reauth_required` sin guardar nada

### Requirement: Rutas de política de autoactualización
La API SHALL servir plan y ejecución de política por servicio y tarjeta y de aplicar el defecto a existentes, en mutaciones tras el gate y con la guarda CSRF. Aplicar a existentes y quitar la política de la propia SHALL pedir reautenticación reciente en plan y ejecución; el interruptor ordinario NO SHALL pedirla. Activar la propia SHALL contestar `protected_unit` y un plan cambiado NO SHALL escribir nada.

#### Scenario: Interruptor ordinario sin reautenticación
- **WHEN** se cambia la política de un servicio ordinario con sesión no reciente
- **THEN** el cambio SHALL aceptarse

#### Scenario: Aplicar el defecto sin reautenticación
- **WHEN** se pide el plan de aplicar el defecto sin autenticación reciente
- **THEN** SHALL contestar `reauth_required` sin tocar nada

### Requirement: Rutas del temporizador nativo
La API SHALL servir la vista del temporizador en lectura tras el gate y activar, parar, lanzar la inmediata como trabajo y cambiar o quitar la hora en mutaciones tras la guarda CSRF, todas con reautenticación reciente. Los cuerpos SHALL ser cerrados y ningún nombre de unidad del cliente SHALL tener dónde entrar. Un temporizador degradado SHALL contestar el bloqueo dicho sin tocar nada y la hora sin montaje SHALL contestar el montaje exacto.

#### Scenario: Activar sin reautenticación
- **WHEN** se pide activar sin autenticación reciente
- **THEN** SHALL contestar `reauth_required` sin tocar el temporizador

### Requirement: Rutas de comprobación tras la cerradura
La lectura de la última comprobación SHALL vivir tras el gate y lanzar la manual o la en seco SHALL vivir en mutaciones con guarda CSRF, cuerpos cerrados y sin reautenticación reciente, contestando el trabajo aceptado.

#### Scenario: Comprobar sin reautenticar
- **WHEN** una sesión válida sin autenticación reciente pide comprobar
- **THEN** SHALL aceptarse como trabajo sin pedir reautenticación

### Requirement: Rutas globales tras la cerradura
El plan y la ejecución de la actualización global SHALL vivir en mutaciones con guarda CSRF y cuerpos cerrados, contestando el trabajo aceptado. Reautenticación reciente SHALL pedirse solo cuando la propia en marcha entra seleccionada expresamente; actualizar seleccionados o todo sin ella NO SHALL pedirla.

#### Scenario: Seleccionados sin la propia
- **WHEN** una sesión válida sin autenticación reciente actualiza seleccionados sin la propia
- **THEN** SHALL aceptarse como trabajo sin pedir reautenticación

### Requirement: Rutas de vuelta atrás tras la cerradura
El plan y la ejecución de vuelta atrás y de su descarte SHALL vivir en las mutaciones tras la cerradura con CSRF y SHALL pedir reautenticación reciente en las dos llamadas. La membresía cambiada SHALL contestar `rollback_plan_changed` y el plan bloqueado `rollback_blocked`, sin reetiquetar nada en ninguno de los dos casos.

#### Scenario: Plan sin reautenticación reciente
- **WHEN** se pide el plan de vuelta atrás con autenticación antigua
- **THEN** SHALL bloquearse pidiendo reautenticarse sin enseñar el plan como ejecutable

### Requirement: Lectura de despliegue tras el gate

`GET /api/v1/deployment` SHALL servir tras el gate el
estado del generador con su versión, la versión de Podman
si el socket la da, el aviso si difieren, la identidad
propia resuelta con su fuente y conflicto, y el modo
SELinux con su diagnóstico, en la envoltura habitual y sin
secretos ni salidas nuevas.

#### Scenario: Despliegue degradado dicho

- **WHEN** falta el generador o no hay identidad
- **THEN** la lectura SHALL decirlo con su remedio, sin
  fingir capacidad

### Requirement: Ruta de versión de podpot cerrada

La comprobación de versión de podpot SHALL vivir en
`POST /api/v1/auto-update/self-version`, tras el gate de
sesión y la guarda CSRF y Origin de mutaciones, con
cuerpo cerrado sin campos: el cliente NO SHALL elegir
destino, registro ni etiqueta. Sin reautenticación
reciente, porque es una lectura ordenada por el
usuario que no descarga, no ejecuta unidades y no
reinicia nada.

#### Scenario: Cuerpo con destino del cliente

- **WHEN** el cuerpo trae un registro o una etiqueta
- **THEN** la ruta SHALL contestar error sin llamar a
  ningún registro

### Requirement: Ruta acotada de idioma

Cambiar el idioma SHALL vivir en
`PUT /api/v1/settings/language`, tras el gate y la
guarda CSRF y Origin de mutaciones, con cuerpo cerrado
de una sola clave y valores `auto`, `es` o `en`. SHALL
tocar solo esa clave sobre el conjunto vigente, sin
arrastrar el webhook ni pedir reautenticación reciente.

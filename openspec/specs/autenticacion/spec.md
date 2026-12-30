# autenticacion Specification

## Purpose
El modo de autenticación de podpot: por defecto deshabilitado (dev en loopback), o mediante un proveedor OIDC con una sesión JWT en cookie y un gate que protege la superficie de negocio.

## Requirements

### Requirement: Modo de autenticación

La aplicación SHALL operar en modo `disabled` o `oidc`. En modo `disabled` SHALL servir toda la superficie sin autenticar, y ese modo SHALL existir solo con bind loopback (`127.0.0.0/8` o `::1`) y sin ninguna variable de autenticación definida. En modo `oidc` SHALL exigir una sesión válida para la superficie de negocio, y la configuración SHALL exigir una lista permitida no vacía de usuarios o grupos (`PODPOT_ALLOWED_USERS` / `PODPOT_ALLOWED_GROUPS`) también en loopback. Fuera de loopback el modo `oidc` SHALL ser el único que arranca, con hosts permitidos, redirect HTTPS y secretos por archivo según el requisito de cerradura de exposición de `config`. Una definición parcial o incoherente SHALL ser un error de arranque que nombra la variable que falta. El estado de salud SHALL publicar el modo activo.

#### Scenario: Modo deshabilitado por defecto en loopback

- **WHEN** no hay ninguna variable de autenticación definida y el bind es loopback
- **THEN** la aplicación SHALL arrancar en modo `disabled` y servir la superficie sin exigir sesión

#### Scenario: Sin autenticación fuera de loopback

- **WHEN** el bind no es loopback y no hay OIDC completo con lista permitida
- **THEN** el arranque SHALL fallar y el panel NO SHALL quedar expuesto sin autenticación

#### Scenario: Configuración OIDC parcial

- **WHEN** se define alguna variable de autenticación pero no todas las exigidas
- **THEN** el arranque SHALL fallar nombrando la variable que falta, sin arrancar en un modo a medias

#### Scenario: Modo OIDC anunciado

- **WHEN** se consulta el estado de salud en modo `oidc`
- **THEN** SHALL indicar que el modo activo es `oidc`

### Requirement: Inicio de sesión OIDC

En modo `oidc`, la aplicación SHALL exponer `GET /api/v1/auth/login`, que SHALL redirigir (302) al proveedor con un `state` de un solo uso, un `nonce` y el scope `openid email groups`. `GET /api/v1/auth/callback` SHALL validar el `state`, canjear el código, verificar el ID token (firma y `nonce`) y, si es válido y la identidad está en la lista permitida, emitir la sesión en una cookie y redirigir (302) al panel. Un `state` desconocido, caducado o reutilizado, o un ID token inválido, SHALL rechazarse sin emitir sesión. Una identidad autenticada fuera de la lista permitida SHALL denegarse según el requisito «Lista permitida aplicada».

#### Scenario: Redirección al proveedor

- **WHEN** un cliente pide `GET /api/v1/auth/login`
- **THEN** SHALL recibir un `302` al `authorization_endpoint` del proveedor con `state`, `nonce` y scope `openid email groups`

#### Scenario: Callback correcto

- **WHEN** el proveedor redirige al callback con un código válido, el `state` esperado y una identidad permitida
- **THEN** SHALL emitir la cookie de sesión y redirigir (302) al panel

#### Scenario: State reutilizado o caducado

- **WHEN** llega un callback con un `state` desconocido, caducado o ya usado
- **THEN** SHALL rechazar la petición sin emitir sesión

#### Scenario: ID token inválido

- **WHEN** el ID token no verifica su firma o su `nonce`
- **THEN** SHALL rechazar la petición sin emitir sesión

### Requirement: Sesión en cookie

La sesión SHALL ser un JWT firmado con un secreto de la configuración, transportado en una cookie `HttpOnly` y `SameSite=Strict`, con `Secure` únicamente cuando el redirect sea https. La sesión SHALL caducar a los 7 días de su emisión, con `Max-Age` de cookie de 604800 segundos, y SHALL firmar también email verificado, grupos, `auth_time` y un claim `logout_epoch` (0 si activo, >0 como instante de cierre). La renovación deslizante SHALL ocurrir solo cuando a un token válido le queden 24 horas o menos, reemitiendo la cookie con la vida completa y conservando `sub`, email, email verificado, grupos, `jti`, `logout_epoch` y `auth_time`: renovar SHALL NOT convertir una autenticación vieja en reciente. Un token fuera de la ventana NO SHALL renovarse. `GET /api/v1/auth/session` SHALL devolver `sub`, email, `auth_time` y `recent_auth_until`, y NO SHALL publicar grupos. `POST /api/v1/auth/logout` SHALL borrar la cookie siempre e invalidar la sesión en el servidor mientras el proceso viva. Salvo en los casos de refresh rechazado o identidad ya no permitida, la renovación NO SHALL cambiar el cuerpo ni el código de la respuesta.

#### Scenario: Identidad de la sesión

- **WHEN** un cliente con sesión válida pide `GET /api/v1/auth/session`
- **THEN** SHALL recibir `sub`, email, `auth_time` y `recent_auth_until`, sin grupos

#### Scenario: Cierre de sesión

- **WHEN** un cliente pide `POST /api/v1/auth/logout`
- **THEN** SHALL eliminar la cookie de sesión, invalidarla en el servidor y las peticiones posteriores con la misma cookie SHALL quedar sin sesión mientras el proceso viva

#### Scenario: Cierre de sesión con cookie inválida

- **WHEN** un cliente pide `POST /api/v1/auth/logout` con una cookie de sesión que no verifica
- **THEN** SHALL responder con éxito y SHALL borrar la cookie de sesión

#### Scenario: Cierre de sesión sin cookie

- **WHEN** un cliente pide `POST /api/v1/auth/logout` sin cookie de sesión
- **THEN** SHALL responder con éxito y SHALL emitir la cookie de borrado

#### Scenario: Sesión caducada

- **WHEN** se presenta una sesión caducada
- **THEN** SHALL considerarse sin sesión

#### Scenario: Vida de siete días

- **WHEN** se emite una sesión
- **THEN** su `exp` SHALL ser 7 días tras su `iat` y el `Max-Age` de la cookie SHALL ser 604800

#### Scenario: Renovación dentro de la ventana

- **WHEN** un cliente con sesión válida pide una ruta de negocio y al token le quedan 24 horas o menos
- **THEN** SHALL recibir `200` con la misma respuesta y una `Set-Cookie` con una sesión nueva
- **AND** la sesión nueva SHALL conservar `sub`, email, grupos y `auth_time` y un `exp` posterior

#### Scenario: Sesión reciente sin renovación

- **WHEN** un cliente con sesión válida pide una ruta de negocio y al token le quedan más de 24 horas
- **THEN** SHALL recibir `200` sin `Set-Cookie` de renovación

#### Scenario: Sesión inválida sin renovación

- **WHEN** un cliente pide una ruta de negocio con una cookie caducada o con firma inválida
- **THEN** SHALL recibir `401` con la envoltura y NO SHALL recibir una `Set-Cookie` de renovación

#### Scenario: Sesión revocada por el proveedor

- **WHEN** el proveedor rechaza el `refresh_token` durante la renovación
- **THEN** SHALL recibir `401` con la envoltura y SHALL borrarse la cookie de sesión

#### Scenario: Modo deshabilitado

- **WHEN** la aplicación está en modo `disabled`
- **THEN** NO SHALL haber renovación de sesión

#### Scenario: Cierre de sesión con epoch

- **WHEN** un cliente pide `POST /api/v1/auth/logout`
- **THEN** SHALL eliminar la cookie de sesión y SHALL marcar su `jti` como cerrado en el servidor

#### Scenario: Renovación rechazada por logout_epoch

- **WHEN** un cliente con sesión válida pide una ruta de negocio y su `jti` está marcado como cerrado por logout
- **THEN** SHALL recibir `401` con la envoltura y NO SHALL recibir una `Set-Cookie` de renovación

### Requirement: Protección de la superficie de negocio

En modo `oidc`, la aplicación SHALL exigir sesión válida y permitida para toda la superficie de negocio (modelo, acciones, quadlets, logs, trabajos y la ruta de sesión), y SHALL dejar públicas únicamente la salud, el login, el callback y el logout. La lista permitida SHALL revalidarse en cada petición con los claims firmados de la sesión y la configuración actual: una sesión cuya identidad ya no esté permitida SHALL denegarse con `403`, código `forbidden` y cookie borrada, sin esperar a que caduque. Una cookie antigua sin los claims de lista SHALL denegarse. Sin sesión, una petición a una ruta protegida SHALL responder `401` con la envoltura `{error}` habitual (nunca una redirección ni HTML). Los streams SSE SHALL quedar protegidos por el mismo mecanismo, de modo que sin sesión no se abra el flujo.

#### Scenario: Petición sin sesión

- **WHEN** en modo `oidc` se pide una ruta de negocio sin cookie de sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}`, sin redirigir

#### Scenario: Sesión fuera de la lista actual

- **WHEN** una sesión válida pertenece a una identidad retirada de la lista permitida
- **THEN** SHALL responder `403` con código `forbidden` y SHALL borrarse la cookie

#### Scenario: Cookie antigua sin claims de lista

- **WHEN** se presenta una cookie emitida antes de firmar grupos y email verificado y la lista depende de grupos
- **THEN** SHALL denegarse y NO SHALL aceptarse por antigüedad

#### Scenario: Rutas públicas

- **WHEN** en modo `oidc` se piden la salud, el login, el callback o el logout
- **THEN** SHALL atenderse sin exigir sesión

#### Scenario: Stream sin sesión

- **WHEN** en modo `oidc` se pide `GET /api/v1/model/stream` sin sesión válida
- **THEN** SHALL responder `401` con la envoltura `{error}` y NO SHALL abrir el flujo de eventos

#### Scenario: Stream con sesión

- **WHEN** en modo `oidc` se pide `GET /api/v1/model/stream` con sesión válida y permitida
- **THEN** SHALL abrir el flujo con normalidad

#### Scenario: Modo deshabilitado no protege

- **WHEN** la aplicación está en modo `disabled`
- **THEN** la superficie de negocio SHALL seguir accesible sin sesión

### Requirement: Caché del JWKS con frescura acotada

En modo `oidc`, el conjunto de claves públicas del proveedor (`JWKS`) SHALL almacenarse en caché tras la primera lectura y reutilizarse en los callbacks posteriores, de manera que NO SHALL realizarse una petición al `jwks_uri` en cada callback. La caché SHALL considerarse fresca solo durante un TTL acotado; transcurrido el TTL, el siguiente callback SHALL volver a solicitar el `jwks_uri`. Si el ID token presenta un `kid` que el conjunto cacheado no publica, la aplicación SHALL refrescar el `jwks_uri` (una sola vez) antes de rechazar el token. Si varios callbacks concurrentes fuerzan el refresco por el mismo `kid` desconocido, la aplicación SHALL reutilizar el conjunto ya refrescado por otro callback en lugar de repetir la petición. El contrato HTTP NO SHALL cambiar: un ID token que no verifica SHALL seguir rechazándose con `401` y con el mismo motivo genérico, y un fallo del proveedor al refrescar el `jwks_uri` —fallo del propio `jwks_uri` o del descubrimiento que el refresco necesita resolver primero— SHALL desenlazar en `bad_gateway` (`502`) con la envoltura existente `{error:{code,message}}`, sin exponer la causa subyacente y sin modificar la caché anterior.

#### Scenario: Reutilización dentro del TTL

- **WHEN** dos callbacks válidos llegan dentro del TTL de la caché
- **THEN** SHALL realizarse una sola petición al `jwks_uri`
- **AND** el segundo callback SHALL verificar el ID token con el conjunto cacheado

#### Scenario: Expiración del TTL

- **WHEN** el TTL de la caché ha transcurrido y llega un callback válido
- **THEN** SHALL solicitarse de nuevo el `jwks_uri`
- **AND** la caché SHALL sustituirse por el conjunto recién leído

#### Scenario: Rotación de claves con un kid que la caché no publica

- **WHEN** el ID token viene firmado con un `kid` que el conjunto cacheado no publica
- **AND** el refresco del `jwks_uri` publica esa clave
- **THEN** SHALL aceptarse el ID token y emitirse la sesión

#### Scenario: Refresco forzado concurrente

- **WHEN** varios callbacks concurrentes presentan un ID token con el mismo `kid` que la caché no publica
- **THEN** SHALL realizarse una sola petición adicional al `jwks_uri`
- **AND** todos los callbacks SHALL verificar con el conjunto refrescado

#### Scenario: Proveedor caído al refrescar el JWKS

- **WHEN** el refresco del `jwks_uri` falla (red, estado no exitoso o cuerpo no válido)
- **THEN** la respuesta SHALL ser `502` con el código `bad_gateway` y la envoltura existente
- **AND** la causa subyacente NO SHALL exponerse en el cuerpo
- **AND** NO SHALL emitirse sesión
- **AND** la caché anterior del JWKS NO SHALL modificarse

#### Scenario: Descubrimiento caído al refrescar el JWKS

- **WHEN** el refresco del JWKS necesita resolver el descubrimiento y este falla
- **THEN** la respuesta SHALL ser `502` con el código `bad_gateway` y la envoltura existente
- **AND** la causa subyacente NO SHALL exponerse en el cuerpo
- **AND** NO SHALL emitirse sesión
- **AND** la caché anterior del JWKS NO SHALL modificarse

### Requirement: Refresco del ID token del proveedor

En modo `oidc`, cuando el canje del código devuelve un `refresh_token`, la aplicación SHALL asociarlo a la sesión emitida mediante un identificador `jti` y conservarlo **solo en memoria**. El `refresh_token` NO SHALL exponerse al cliente ni persistirse en disco; se pierde al reiniciar el proceso. Durante la renovación deslizante, si la sesión tiene `jti` y hay `refresh_token` asociado, la aplicación SHALL solicitar un ID token nuevo al `token_endpoint` con `grant_type=refresh_token` antes de emitir la cookie. El ID token nuevo SHALL verificarse con la misma exigencia que el del callback, salvo el `nonce`, que puede no venir en un refresh, y su identidad SHALL contrastarse con la lista permitida: si ya no está permitida, la sesión SHALL cerrarse. Si el refresh trae otro `sub`, NO SHALL cambiar la identidad local en silencio. Si el proveedor devuelve un `refresh_token` nuevo, SHALL sustituir al anterior. Si el proveedor responde `invalid_grant`, la aplicación SHALL descartar el `refresh_token` y considerar la sesión sin sesión. Si el refresh falla por red o por un error del proveedor distinto de `invalid_grant`, la aplicación SHALL mantener la sesión local y renovarla como hasta ahora. Sin `refresh_token`, la renovación local NO SHALL cambiar.

#### Scenario: Captura del refresh_token en el callback

- **WHEN** el canje del código devuelve un `refresh_token`
- **THEN** la sesión emitida SHALL llevar un `jti` y el `refresh_token` SHALL quedar asociado a ese `jti`

#### Scenario: Renovación con refresh_token válido

- **WHEN** una sesión con `jti` y `refresh_token` entra en la ventana de renovación
- **THEN** SHALL realizarse una petición al `token_endpoint` con `grant_type=refresh_token`
- **AND** el ID token nuevo SHALL verificarse y SHALL emitirse una cookie nueva con la misma identidad

#### Scenario: Rotación del refresh_token

- **WHEN** el proveedor devuelve un `refresh_token` nuevo en el refresh
- **THEN** SHALL sustituirse el anterior asociado al mismo `jti`

#### Scenario: Refresh rechazado por el proveedor

- **WHEN** el proveedor responde `invalid_grant` al refresh
- **THEN** SHALL descartarse el `refresh_token` y la petición SHALL recibir `401` con la cookie de sesión borrada

#### Scenario: Refresh con identidad ya no permitida

- **WHEN** el ID token del refresh verifica pero su identidad ya no está en la lista permitida
- **THEN** la sesión SHALL cerrarse y la petición SHALL recibir `401` con la cookie borrada

#### Scenario: Refresh con otro sub

- **WHEN** el ID token del refresh trae un `sub` distinto del de la sesión
- **THEN** NO SHALL cambiar la identidad local ni reetiquetarse la cookie

#### Scenario: Proveedor no disponible durante el refresh

- **WHEN** el refresh falla por red o por un error del proveedor distinto de `invalid_grant`
- **THEN** SHALL mantenerse la sesión local y renovarse como hasta ahora

#### Scenario: Sesión sin refresh_token

- **WHEN** la sesión no tiene `refresh_token` asociado
- **THEN** la renovación local SHALL comportarse como hasta ahora

### Requirement: Lista permitida aplicada

En modo `oidc`, autenticarse SHALL NOT bastar: la identidad verificada SHALL estar en la lista permitida (`PODPOT_ALLOWED_USERS` / `PODPOT_ALLOWED_GROUPS`) para obtener sesión. La coincidencia SHALL ser por `sub` exacto, por email verificado o por grupo. Un email sin verificar SHALL NOT autorizar. Sin claim `groups` en el ID token SHALL NOT inventarse pertenencia a grupo alguno: con lista solo de grupos, esa identidad SHALL ser denegada. Claims malformados (`groups` que no sea lista de textos, `email_verified` que no sea booleano) SHALL rechazar el ID token. La denegación en el callback SHALL volver a la portada con acceso denegado, sin emitir cookie y sin revelar qué usuarios o grupos sí están permitidos; en el gate SHALL responder `403` con la envoltura `{error}` y código `forbidden`. No SHALL haber roles: todos los permitidos pueden todo.

#### Scenario: Permitido por sub

- **WHEN** el callback verifica una identidad cuyo `sub` está en `PODPOT_ALLOWED_USERS`
- **THEN** SHALL emitir la cookie de sesión y redirigir al panel

#### Scenario: Permitido por email verificado

- **WHEN** el callback verifica una identidad con email verificado presente en `PODPOT_ALLOWED_USERS`
- **THEN** SHALL emitir la cookie de sesión y redirigir al panel

#### Scenario: Email sin verificar no autoriza

- **WHEN** el email coincide con la lista pero el ID token no lo marca verificado y ni `sub` ni grupo coinciden
- **THEN** SHALL denegar sin emitir cookie

#### Scenario: Permitido por grupo

- **WHEN** el ID token trae un grupo presente en `PODPOT_ALLOWED_GROUPS`
- **THEN** SHALL emitir la cookie de sesión y redirigir al panel

#### Scenario: Sin claim groups con lista de grupos

- **WHEN** la lista es solo de grupos y el ID token no trae claim `groups`
- **THEN** SHALL denegar sin emitir cookie

#### Scenario: Autenticado fuera de lista

- **WHEN** el proveedor autentica una identidad que no coincide por `sub`, email verificado ni grupo
- **THEN** SHALL denegar sin cookie y sin revelar la lista, volviendo a la portada con acceso denegado

### Requirement: Reautenticación delicada

Borrar una Quadlet, editar una Quadlet y reiniciar la unidad propia declarada SHALL exigir una autenticación reciente: `auth_time` de hace 15 minutos o menos. Si `auth_time` falta o es más viejo, la API SHALL responder `403` con código `reauth_required` y NO SHALL ejecutar la acción ni tocar ningún fichero. Crear una Quadlet y arrancar, parar o reiniciar unidades ordinarias NO SHALL pedir reautenticación. En modo `disabled` —solo loopback, sin proveedor— NO SHALL exigirse, porque no hay proveedor al que volver.

El login de reautenticación SHALL pedirse con `prompt=login` y `max_age=0` en la URL del proveedor; el login normal NO SHALL llevar ninguno de los dos. El retorno tras el callback SHALL ser una ruta local validada por el servidor: una sola barra inicial, sin barra invertida, sin caracteres de control y con longitud acotada; un retorno externo o inválido SHALL caer a la raíz. El callback de step-up SHALL exigir ID token válido, lista permitida, el mismo `sub` que la sesión existente si la había y `auth_time` presente y fresco dentro del margen de reloj ya usado para los ID tokens; si el proveedor devuelve otro usuario o no devuelve `auth_time` fresco, SHALL fallar cerrado sin emitir cookie nueva ni sustituir la sesión. Tras un step-up correcto SHALL emitirse cookie nueva con el `auth_time` actualizado conservando el `jti` si es la misma sesión, y SHALL volverse a la ruta local guardada sin reejecutar la acción delicada.

#### Scenario: Borrar con autenticación vieja

- **WHEN** se borra una Quadlet con `auth_time` de hace 16 minutos
- **THEN** SHALL responder `403` con código `reauth_required` y el fichero SHALL quedar intacto

#### Scenario: Editar con autenticación reciente

- **WHEN** se edita una Quadlet canónica con `auth_time` de hace 14 minutos
- **THEN** la edición SHALL ejecutarse con normalidad

#### Scenario: URL de step-up

- **WHEN** se pide el login de reautenticación
- **THEN** la URL del proveedor SHALL llevar `prompt=login` y `max_age=0`; la del login normal NO SHALL llevar ninguno

#### Scenario: Retorno externo

- **WHEN** el retorno pedido es externo, lleva doble barra inicial o barra invertida
- **THEN** tras el callback SHALL volverse a la raíz; un retorno local válido SHALL respetarse

#### Scenario: Step-up con otro usuario

- **WHEN** el callback de step-up trae un ID token de otro `sub` que el de la sesión existente
- **THEN** NO SHALL emitirse cookie nueva ni sustituirse la sesión en silencio

#### Scenario: Step-up sin auth_time fresco

- **WHEN** el ID token del step-up no trae `auth_time` o trae uno anterior al inicio del login
- **THEN** NO SHALL actualizarse la ventana reciente ni emitirse cookie nueva

## MODIFIED Requirements

### Requirement: Mutaciones con cabecera CSRF

Las mutaciones de la superficie autenticada y el logout SHALL exigir la cabecera `x-podpot-request: 1` además de la sesión: la cookie sola NO SHALL bastar para mutar. Sin la cabecera, la respuesta SHALL ser `403` con código `csrf_rejected`, distinto del `401` sin sesión y del `403` `forbidden` de lista permitida, y el logout sin cabecera NO SHALL borrar ni invalidar la sesión. Un `Origin` ajeno o un `Sec-Fetch-Site` cruzado en una mutación SHALL rechazarse igual, sin ejecutar nada.

#### Scenario: Logout sin cabecera CSRF

- **WHEN** se pide `POST /api/v1/auth/logout` con sesión pero sin `x-podpot-request: 1`
- **THEN** SHALL responder `403` con código `csrf_rejected` y la sesión SHALL seguir viva

#### Scenario: Mutación con sesión y sin cabecera

- **WHEN** una identidad permitida pide una mutación con sesión válida pero sin la cabecera
- **THEN** SHALL responder `403` con código `csrf_rejected`, sin confundirse con pérdida de sesión

### Requirement: Sesión y denegaciones en el registro de acciones

El inicio de sesión, la reautenticación delicada, el
cierre de sesión con cookie que verifica y las
denegaciones por lista permitida —en el callback, en el
gate con sesión fuera de la lista actual y en el refresco
con identidad ya no permitida— SHALL registrarse en el
registro de acciones con el `sub` como actor y resultado
dicho, sin email, grupos ni credenciales. Un cierre sin
cookie o con cookie inválida SHALL NOT registrarse: no
hubo sesión que cerrar.

#### Scenario: Inicio y cierre registrados

- **WHEN** una persona entra y después cierra sesión
- **THEN** últimas acciones enseña el inicio y el cierre
  con su actor y resultado correcto

#### Scenario: Denegación por lista registrada

- **WHEN** una identidad autenticada no está en la lista
  permitida
- **THEN** la denegación queda registrada con su actor y
  sin revelar la lista en la respuesta

#### Scenario: Cierre sin sesión no registrado

- **WHEN** se pide el cierre sin cookie o con una inválida
- **THEN** la respuesta sigue siendo el acuse idempotente
  y no nace ninguna entrada de cierre

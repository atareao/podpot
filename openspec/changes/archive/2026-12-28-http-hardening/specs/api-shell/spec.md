## MODIFIED Requirements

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

## ADDED Requirements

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

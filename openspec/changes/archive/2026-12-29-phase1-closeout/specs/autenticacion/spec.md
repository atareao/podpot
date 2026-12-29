## MODIFIED Requirements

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

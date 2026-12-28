## MODIFIED Requirements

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

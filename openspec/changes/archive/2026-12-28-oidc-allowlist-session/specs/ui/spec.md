## MODIFIED Requirements

### Requirement: Inicio de sesión en el panel

El panel SHALL consultar el modo de autenticación anunciado por la salud. Cuando el modo sea `oidc`, SHALL exigir sesión para acceder a la vista de unidades: sin sesión, SHALL mostrar una portada pública con un botón que lleve al inicio de sesión del servidor. Cuando el modo sea `disabled`, SHALL permitir el acceso sin sesión (dev). Al perder la sesión (respuesta `401`), el panel SHALL volver a la portada pública. Cuando el proveedor autentique pero podpot deniegue por lista permitida (respuesta `403` con código `forbidden`, o vuelta del callback con acceso denegado), el panel SHALL mostrar un mensaje claro de acceso no permitido, sin enseñar la lista y sin bucle de reintentos: un `403` no se reintenta como un fallo pasajero.

#### Scenario: Modo deshabilitado no exige sesión

- **WHEN** la salud anuncia modo `disabled`
- **THEN** el panel SHALL mostrar la vista de unidades sin exigir sesión

#### Scenario: Modo OIDC sin sesión

- **WHEN** la salud anuncia modo `oidc` y no hay sesión
- **THEN** el panel SHALL mostrar la portada pública con el botón de inicio de sesión, no la vista de unidades

#### Scenario: Botón de inicio de sesión

- **WHEN** el usuario pulsa el botón de inicio de sesión
- **THEN** SHALL navegar al inicio de sesión del servidor

#### Scenario: Sesión perdida durante el uso

- **WHEN** una petición del panel recibe `401`
- **THEN** el panel SHALL considerarse sin sesión y volver a la portada pública

#### Scenario: Autenticado no permitido

- **WHEN** la consulta de sesión recibe `403` con código `forbidden` o el callback vuelve con acceso denegado
- **THEN** el panel SHALL mostrar que la identidad no tiene acceso a podpot, sin enseñar la lista permitida y sin reintentar en bucle

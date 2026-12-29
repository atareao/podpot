# api-shell Specification

## ADDED Requirements

### Requirement: Rutas del modelo

El servidor SHALL exponer `GET /api/v1/model` con la instantánea
completa del modelo —capas, tarjetas, servicios, recursos, externos,
no gobernados y discrepancias— dentro de la envoltura `{data}`, tras
el mismo gate de sesión que el resto de la superficie de negocio. Una
capa caída NO SHALL convertir la respuesta en un 500: la instantánea
la declara degradada. La API vieja de unidades SHALL seguir viva
mientras el panel actual la use.

#### Scenario: Instantánea del modelo con sesión

- **WHEN** una sesión permitida pide `GET /api/v1/model`
- **THEN** SHALL responder `200` con la instantánea dentro de `data`

#### Scenario: Instantánea sin sesión

- **WHEN** en modo `oidc` se pide `GET /api/v1/model` sin sesión
- **THEN** SHALL responder `401` con la envoltura de error

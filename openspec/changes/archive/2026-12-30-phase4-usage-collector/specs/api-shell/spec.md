# api-shell Specification

## Requirements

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

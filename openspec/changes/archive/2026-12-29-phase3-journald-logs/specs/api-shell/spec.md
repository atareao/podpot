## MODIFIED Requirements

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

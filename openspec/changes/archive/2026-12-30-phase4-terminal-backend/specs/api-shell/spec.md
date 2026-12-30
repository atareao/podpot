# api-shell Specification

## ADDED Requirements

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

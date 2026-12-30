# api-shell Specification

## ADDED Requirements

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

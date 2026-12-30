# config Specification

## ADDED Requirements

### Requirement: URL del webhook de fallos

La configuración SHALL aceptar `PODPOT_WEBHOOK_URL` como
variable opcional que activa el webhook de fallida y
recuperación hasta que existan Ajustes en la fase 5. Su
ausencia SHALL apagar el webhook. Definida vacía o con un
valor que no sea una URL `http` o `https` con host, el
arranque SHALL fallar nombrando la variable sin publicar
su valor. El volcado de arranque SHALL decir solo si el
webhook está activado, nunca la URL.

#### Scenario: Sin variable, webhook apagado

- **WHEN** `PODPOT_WEBHOOK_URL` no está definida
- **THEN** la configuración SHALL ser válida y el webhook
  SHALL quedar apagado

#### Scenario: URL inválida no arranca

- **WHEN** `PODPOT_WEBHOOK_URL` lleva un valor que no es
  una URL `http` o `https` con host
- **THEN** el arranque SHALL fallar nombrando la variable
- **AND** el valor NO SHALL aparecer en el error

#### Scenario: La URL no sale en el volcado

- **WHEN** el webhook está activado y se vuelca la
  configuración efectiva al arrancar
- **THEN** SHALL decir que está activado sin publicar la
  URL

# registros Specification

## ADDED Requirements

### Requirement: Aviso de webhook en el registro de acciones

Cada aviso de webhook enviado o fallido SHALL dejar
entrada en el registro de acciones con actor `podpot`,
acción `webhook`, objetivo el servicio y resultado según
el desenlace, visible en últimas acciones. La entrada NO
SHALL llevar la URL configurada, logs ni secretos.

#### Scenario: Aviso entregado registrado

- **WHEN** un aviso de fallida se entrega al receptor
- **THEN** últimas acciones SHALL enseñar la entrada del
  aviso con su servicio y resultado correcto, sin la URL

#### Scenario: Aviso fallido registrado

- **WHEN** el receptor no responde tras el reintento
- **THEN** últimas acciones SHALL enseñar la entrada del
  aviso con resultado de error, sin la URL

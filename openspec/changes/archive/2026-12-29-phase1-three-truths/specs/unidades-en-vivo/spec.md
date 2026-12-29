# unidades-en-vivo Specification

## ADDED Requirements

### Requirement: Canal en vivo del modelo

El servidor SHALL exponer `GET /api/v1/model/stream` como flujo SSE
tras el gate y con las guardas de Origin de los demás canales. El
primer evento SHALL llevar la instantánea reconstruida al conectar,
con la envoltura `{data}`. Tras acciones y escrituras conocidas de
podpot y tras avisos de cambio de unidad de systemd, el canal SHALL
empujar la instantánea reconstruida entera. Al reconectar, el cliente
SHALL recibir instantánea nueva; una vieja NO SHALL enseñarse como
actual. El canal viejo de unidades SHALL seguir hasta su retirada.

#### Scenario: Primer evento del canal del modelo

- **WHEN** un cliente con sesión conecta a `GET /api/v1/model/stream`
- **THEN** el primer evento SHALL llevar la instantánea actual del
  modelo dentro de `data`

#### Scenario: Cambio conocido empuja instantánea nueva

- **WHEN** ocurre una acción conocida o un aviso de systemd con el
  canal abierto
- **THEN** el canal SHALL empujar la instantánea reconstruida

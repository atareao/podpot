## MODIFIED Requirements

### Requirement: El canal se alimenta de las señales de systemd

El canal del modelo SHALL alimentarse de las señales que systemd emite por D-Bus (cambios de propiedades de las unidades y alta/baja de unidades), no de un sondeo periódico. Las señales SHALL coalescerse para no reconstruir la instantánea en ráfaga.

#### Scenario: Cambio detectado por señal

- **WHEN** systemd emite una señal de cambio de una unidad
- **THEN** el servidor SHALL reconstruir la instantánea del modelo y publicarla en el canal

#### Scenario: Ráfaga de señales

- **WHEN** llegan varias señales seguidas en un intervalo corto
- **THEN** el servidor SHALL coalescerlas en una sola publicación de la instantánea

### Requirement: Cierre ordenado del canal

El servidor SHALL terminar los flujos SSE abiertos al apagarse, sin bloquear el apagado ordenado.

#### Scenario: Apagado con un cliente conectado

- **WHEN** el servidor recibe una señal de terminación con un cliente suscrito al stream del modelo
- **THEN** SHALL cerrar el flujo y completar el apagado sin quedarse esperando a la conexión

### Requirement: Canal en vivo del modelo

El servidor SHALL exponer `GET /api/v1/model/stream` como flujo SSE
tras el gate y con las guardas de Origin de los demás canales. El
primer evento SHALL llevar la instantánea reconstruida al conectar,
con la envoltura `{data}`. Tras acciones y escrituras conocidas de
podpot y tras avisos de cambio de unidad de systemd, el canal SHALL
empujar la instantánea reconstruida entera. Al reconectar, el cliente
SHALL recibir instantánea nueva; una vieja NO SHALL enseñarse como
actual. Es el único canal de estado: el canal viejo de unidades NO
SHALL existir.

#### Scenario: Primer evento del canal del modelo

- **WHEN** un cliente con sesión conecta a `GET /api/v1/model/stream`
- **THEN** el primer evento SHALL llevar la instantánea actual del
  modelo dentro de `data`

#### Scenario: Cambio conocido empuja instantánea nueva

- **WHEN** ocurre una acción conocida o un aviso de systemd con el
  canal abierto
- **THEN** el canal SHALL empujar la instantánea reconstruida

## REMOVED Requirements

### Requirement: Canal SSE de estado de quadlets

**Reason**: Publicaba instantáneas del listado viejo de unidades, retirado al cerrar la fase 1.
**Migration**: Suscribirse a `GET /api/v1/model/stream`.

### Requirement: Resumen de unidad con stack

**Reason**: El campo `stack` derivaba de la agrupación por prefijo y del override `groups.toml`, retirados: la agrupación es solo `Label=podpot.stack` en el modelo.
**Migration**: Leer las tarjetas de `GET /api/v1/model` y etiquetar los `.container` como explica la guía de migración de la fase 1.

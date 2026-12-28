## MODIFIED Requirements

### Requirement: Variables del entorno

La configuración SHALL leerse del entorno. Los nombres sin prefijo son `BIND_ADDRESS` y `RUST_LOG`; el resto SHALL llevar prefijo `PODPOT_`. `DATABASE_URL` ya no es una variable de podpot: si sigue definida, el arranque SHALL fallar nombrándola y pidiendo retirarla, sin publicar su valor.

#### Scenario: Valor por defecto del bind

- **WHEN** `BIND_ADDRESS` no está definida
- **THEN** la dirección de escucha SHALL ser `127.0.0.1:8080`

#### Scenario: Bind vacío no cae al defecto

- **WHEN** `BIND_ADDRESS` está definida pero vacía
- **THEN** el arranque SHALL fallar nombrando la variable, sin recurrir al valor por defecto

#### Scenario: Valor malformado

- **WHEN** `BIND_ADDRESS` no es una dirección `host:puerto` válida
- **THEN** el arranque SHALL fallar nombrando la variable

#### Scenario: Variable retirada presente

- **WHEN** `DATABASE_URL` sigue definida en el entorno
- **THEN** el arranque SHALL fallar nombrando `DATABASE_URL` y pidiendo retirarla
- **AND** el valor de la variable NO SHALL aparecer en el error

### Requirement: Requisitos de arranque

Las variables obligatorias SHALL exigirse al arrancar; su ausencia SHALL ser un error que nombra la variable, no un modo degradado. Ninguna base de datos es requisito de arranque: podpot SHALL arrancar sin `DATABASE_URL`, sin directorio de datos y sin volumen de estado.

#### Scenario: Arranque sin base de datos

- **WHEN** `DATABASE_URL` no está definida
- **THEN** la configuración SHALL ser válida y el arranque SHALL seguir sin crear ningún archivo de base

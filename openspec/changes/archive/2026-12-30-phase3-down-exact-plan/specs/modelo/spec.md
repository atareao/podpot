# modelo Specification

## ADDED Requirements

### Requirement: Down resuelto contra el grafo

Down SHALL resolverse contra el modelo reconstruido en dos
llamadas: un plan exacto que lista servicios que se paran,
redes que se retiran, redes respetadas con su motivo y con
quién se comparten, y volúmenes, imágenes y archivos
conservados; y una ejecución que devuelve las listas
confirmadas y bloquea sin ejecutar si la membresía cambió
desde el plan. La ejecución SHALL parar primero los
contenedores con resultado por servicio y retirar después,
solo con todos parados y sin forzado, las redes declaradas
que ninguna otra tarjeta usa. Las redes compartidas, externas
sin archivo y de sistema o por defecto SHALL respetarse y
listarse con su motivo. Down SHALL NOT borrar volúmenes,
imágenes ni archivos Quadlet, y la red retirada SHALL poder
volver al arrancar la tarjeta porque su archivo no se toca.

#### Scenario: Down con red propia

- **WHEN** se confirma el Down de una tarjeta cuya red solo
  usa ella
- **THEN** los contenedores paran, la red real se retira y
  volúmenes, imágenes y archivos quedan conservados y
  listados como tales

#### Scenario: Red compartida respetada

- **WHEN** la red de la tarjeta la usa también otra tarjeta
- **THEN** el plan y el resultado la listan como respetada
  diciendo con quién se comparte, y no se retira

#### Scenario: Servicio que no para

- **WHEN** un servicio de la tarjeta no para
- **THEN** ninguna red se retira y el parcial lista qué quedó
  vivo y qué no se retiró por ello

#### Scenario: Podman se niega a retirar la red

- **WHEN** algo ajeno retiene la red y Podman se niega a
  retirarla
- **THEN** el resultado lo dice por capas con el motivo, sin
  forzar, y lo ya parado queda dicho como parado

#### Scenario: Grafo cambiado desde el plan

- **WHEN** la membresía de la tarjeta cambió entre el plan y
  la ejecución confirmada
- **THEN** la ejecución bloquea sin tocar nada y dice qué
  cambió

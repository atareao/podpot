# descubrimiento Specification

## MODIFIED Requirements

### Requirement: Parseo conservador sin segunda verdad

El parseo SHALL leer las claves que el modelo necesita: etiqueta
`podpot.stack`, imagen, nombres personalizados, referencias
declaradas, `AutoUpdate=`, `LogDriver=` y dependencias de `[Unit]`.
Una clave desconocida NO SHALL ser error: la juzga el generador del
servidor. El contenido no modelado SHALL conservarse intacto en disco
y NO SHALL reescribirse al descubrir. Las claves repetidas SHALL
acumularse donde Quadlet las admite repetidas y, donde no, SHALL ganar
la última, como hace systemd.

`PodmanArgs=` en un `.container` SHALL juzgarse solo para
el juicio de limpieza, contra la lista cerrada de
permitidos sin referencia a objetos ni rutas: el parseo
NO SHALL convertirse en segunda verdad de `podman run`
ni rechazar el archivo por un argumento fuera de la
lista, que solo bloquea la limpieza dicho.

#### Scenario: Clave desconocida tolerada

- **WHEN** un `.container` lleva una clave que podpot no conoce junto a
  su sección principal
- **THEN** el archivo SHALL parsearse sin error y la clave SHALL
  quedar sin interpretar

#### Scenario: Etiqueta solo en contenedor y con la clave exacta

- **WHEN** `Label=podpot.stack=atareao` aparece en `[Container]`
- **THEN** la etiqueta de tarjeta SHALL ser `atareao`
- **AND** la misma etiqueta en otra sección, con otra clave o en un
  recurso NO SHALL agrupar nada

#### Scenario: Descubrir no modifica archivos

- **WHEN** se escanea una raíz con archivos válidos e inválidos
- **THEN** ningún archivo SHALL cambiar de contenido, tamaño ni fecha
  por el escaneo

#### Scenario: PodmanArgs fuera de la lista no invalida

- **WHEN** un `.container` declara un `PodmanArgs=` con
  un argumento fuera de la lista cerrada de limpieza
- **THEN** el archivo SHALL parsearse sin error y solo
  la limpieza SHALL bloquear nombrando el argumento

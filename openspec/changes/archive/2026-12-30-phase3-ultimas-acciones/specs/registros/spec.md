# registros Specification

## ADDED Requirements

### Requirement: Registro de acciones con marca legible de vuelta

Cada acción registrada SHALL escribirse en el journal de
la unidad de podpot con una marca inequívoca y un payload
estructurado con identificador único, hora, actor, acción,
objetivo y resultado, además de los campos legibles para
quien mire el journal a mano. El registro SHALL NOT llevar
contenido editado, secretos, credenciales, email ni
grupos. Una ventana en memoria SHALL guardar las últimas
100 entradas desde el arranque del proceso, alimentada por
el mismo punto que emite al journal.

#### Scenario: Acción registrada y leída de vuelta

- **WHEN** una acción se registra
- **THEN** su entrada del journal se parsea por la marca
  sin depender del formato de texto del registro y la
  ventana en memoria la contiene

#### Scenario: Sin contenido ni secretos

- **WHEN** se edita un archivo referenciado con secretos
- **THEN** la entrada registra qué archivo y el resultado,
  y no lleva el contenido ni ningún secreto

### Requirement: Últimas acciones desde el journal propio

La lectura de últimas acciones SHALL leer la cola del
journal de la unidad propia declarada por el puerto de
journald, con escaneo, plazo y salida acotados, quedarse
solo con las entradas con marca y fusionarlas con la
ventana en memoria sin duplicar por identificador,
acotada a las últimas 100 de más reciente a más antigua.
Sin journal alcanzable o sin unidad propia declarada, la
lectura SHALL entregar la ventana en memoria etiquetada
como tal, con el motivo y el montaje exacto que falta si
falta uno, sin fingir historia completa.

#### Scenario: Historia desde el journal

- **WHEN** el journal propio se alcanza y hay acciones de
  antes del arranque
- **THEN** las últimas acciones incluyen las de antes del
  arranque y la fuente dice journal

#### Scenario: Sin journal alcanzable

- **WHEN** el journal no está montado
- **THEN** se enseñan solo las acciones desde el arranque,
  la fuente dice memoria y el degradado nombra el montaje
  que falta

#### Scenario: Sin unidad propia declarada

- **WHEN** el despliegue no declara su unidad propia
- **THEN** se enseña la ventana en memoria y el motivo
  dice que falta declarar la identidad, sin adivinar
  ninguna unidad por nombre

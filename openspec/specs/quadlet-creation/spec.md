# quadlet-creation Specification

## Purpose
La creación de quadlets nuevas desde podpot: tres caminos que terminan en el editor con plantilla mínima como texto, validación de nombre y tipo, escritura sin pisar por el pipeline seguro validando con el generador, recarga de systemd sin arrancar, nombres de unidad generados, errores con su mapeo HTTP y registro de cada creación en el journal.

## Requirements

### Requirement: Unicidad del nombre de fichero en el directorio configurado

La aplicación SHALL exigir que el nombre de fichero `<stem>.<kind>` sea único en el directorio de quadlets configurado (`PODPOT_QUADLET_DIR`) antes de escribir nada. Una colisión solo se detecta por **nombre de fichero exacto** y SHALL producir un error tipado `Duplicate` (`duplicate`, `409`) **sin escribir en disco**. Stems iguales con **tipos distintos** (p.ej. `web.container` y `web.volume`) NO SHALL considerarse colisión, porque generan unidades distintas (`web.service` frente a `web-volume.service`).

#### Scenario: Nombre de fichero ya en uso

- **WHEN** se pide crear una quadlet `<stem>.<kind>` y ya existe en el directorio configurado un fichero con ese mismo nombre
- **THEN** SHALL devolver un error tipado `Duplicate` y NUNCA escribir ningún fichero

#### Scenario: Mismo stem con tipo distinto

- **WHEN** existe `web.container` en el directorio configurado y se pide crear `web.volume`
- **THEN** NUNCA SHALL considerarse colisión, porque generan unidades distintas (`web.service` frente a `web-volume.service`), y SHALL continuar

#### Scenario: Nombre libre

- **WHEN** se pide crear una quadlet cuyo nombre de fichero `<stem>.<kind>` no existe en el directorio configurado
- **THEN** SHALL continuar con la validación de tipo y la escritura

### Requirement: Validación de nombre y tipo

La aplicación SHALL validar el charset del stem y SHALL exigir que
la extensión esté entre los cinco tipos gobernados (`container`,
`volume`, `network`, `image`, `build`). `.pod`, `.kube`,
`.artifact` y `.desktop` SHALL quedar excluidas de la creación. Un
nombre inválido SHALL producir `InvalidName` y un tipo no
permitido SHALL producir `InvalidKind`. El nombre de tarjeta de la
etiqueta `podpot.stack` SHALL validarse con el mismo charset en el
panel antes de abrir el editor, y el contenido final lo juzga el
generador.

#### Scenario: Caracteres no válidos en el stem

- **WHEN** el stem contiene caracteres fuera del charset permitido
- **THEN** SHALL devolver un error tipado `InvalidName` y NUNCA
  escribir en disco

#### Scenario: Extensión no permitida

- **WHEN** la extensión no está entre los cinco tipos gobernados
- **THEN** SHALL devolver un error tipado `InvalidKind`

#### Scenario: `.pod` no creable

- **WHEN** se intenta crear una quadlet con extensión `.pod`
- **THEN** SHALL devolver un error tipado `InvalidKind`, sin
  escribir en disco

#### Scenario: Nombre de tarjeta inválido

- **WHEN** el nombre de tarjeta trae caracteres fuera del charset
  permitido
- **THEN** SHALL rechazarse en el panel antes de abrir el editor

### Requirement: Escritura sin pisar en el directorio configurado

La aplicación SHALL escribir el fichero únicamente en el primer nivel del directorio configurado (`PODPOT_QUADLET_DIR`). Si ya existe un fichero regular con el nombre destino, la creación SHALL rechazarse sin sobrescribirlo.

#### Scenario: Fichero existente

- **WHEN** ya existe un fichero regular con el nombre destino en el directorio configurado
- **THEN** SHALL rechazar la creación con error tipado y NUNCA sobrescribir el fichero

#### Scenario: Escritura correcta

- **WHEN** el nombre es válido, el tipo está permitido y no existe el fichero destino
- **THEN** SHALL escribir el fichero en el primer nivel del directorio configurado

### Requirement: Recarga de systemd y nombre de unidad generado

Tras escribir el fichero, la aplicación SHALL pedir a systemd una
recarga (`daemon-reload`) por D-Bus. Para `.container` el nombre de
unidad generado SHALL ser `<stem>.service`; para `volume`,
`network`, `image` y `build` SHALL ser `<stem>-<ext>.service`.
Crear NUNCA SHALL arrancar la unidad.

#### Scenario: Recarga tras crear

- **WHEN** el fichero se ha escrito correctamente
- **THEN** SHALL invocarse `daemon-reload` por D-Bus antes de dar
  la creación por concluida

#### Scenario: Crear no arranca

- **WHEN** se crea una quadlet por cualquier camino
- **THEN** ninguna unidad SHALL arrancarse


### Requirement: Errores tipados y mapeo HTTP

La creación SHALL usar los errores del pipeline seguro con mapeo
estable: duplicado `409`, nombre o tipo inválidos `400`, candidato
rechazado por el generador `422` con su salida en el detalle, sin
generador alcanzable `503` con motivo y rutas buscadas, contenido
mayor de 1 MiB `413` y recarga fallida con el archivo ya guardado
dicha como tal con su detalle.

#### Scenario: Nombre duplicado

- **WHEN** falla la unicidad del nombre
- **THEN** la respuesta SHALL ser `409` sin pisar el existente

#### Scenario: Candidato rechazado

- **WHEN** el generador rechaza la plantilla editada
- **THEN** la respuesta SHALL ser `422` con la salida del generador
  y ningún archivo SHALL escribirse

### Requirement: Registro de la creación

La aplicación SHALL registrar cada creación como evento
estructurado de tracing, que en despliegue Quadlet acaba en el
journal de la unidad, con actor `sub` si hay sesión, nombre de
fichero, acción y resultado. Nunca SHALL registrar contenido,
secretos ni email o grupos completos.

#### Scenario: Creación registrada

- **WHEN** una quadlet se crea correctamente
- **THEN** SHALL emitirse un evento con el nombre de fichero, la
  acción de creación y el resultado, sin contenido

#### Scenario: Creación fallida registrada como fallo

- **WHEN** la creación falla antes de completarse
- **THEN** SHALL emitirse un evento con el resultado de fallo, sin
  fingir una creación que no ocurrió

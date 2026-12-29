# quadlet-edition Specification

## Purpose
Editar y borrar quadlets existentes desde podpot: editar es texto entero por el pipeline seguro de la capacidad `editor`, con identidad por nombre de fichero e inmutabilidad del nombre; el borrado de archivo sigue aquí hasta el borrado por capas del PR 5 de la fase 2. Errores con su mapeo HTTP y registro de cada operación en el journal.

## Requirements

### Requirement: Borrado de una quadlet existente

La aplicación SHALL permitir borrar una quadlet existente eliminando su fichero del primer nivel del directorio configurado (`PODPOT_QUADLET_DIR`). Tras el borrado SHALL solicitar `daemon-reload` por D-Bus y SHALL registrar la operación. Si el fichero no existe, SHALL producirse `NotFound` (`404`) sin efectos.

#### Scenario: Borrado correcto

- **WHEN** se borra una quadlet existente
- **THEN** su fichero SHALL desaparecer del directorio configurado
- **AND** SHALL solicitarse `daemon-reload` por D-Bus
- **AND** la operación SHALL registrarse

#### Scenario: Borrado de algo inexistente

- **WHEN** se borra un nombre de fichero que no existe en el directorio configurado
- **THEN** la respuesta SHALL ser `NotFound` (`not_found`, `404`) sin efectos

### Requirement: Inmutabilidad del nombre en la edición

La identidad de una quadlet SHALL ser su nombre de fichero `<stem>.<kind>`. La aplicación NUNCA SHALL renombrar una quadlet durante una edición. Un intento de cambiar el nombre con respecto al recurso indicado SHALL rechazarse con `InvalidName` (`invalid_name`, `400`).

#### Scenario: Intento de renombrado

- **WHEN** una edición pretende cambiar el nombre de fichero del recurso indicado
- **THEN** la respuesta SHALL ser `InvalidName` (`invalid_name`, `400`)
- **AND** SHALL descartarse la operación

### Requirement: Mapeo de errores de edición y borrado

Guardar y restaurar SHALL usar los errores del pipeline seguro con
mapeo estable: conflicto en disco `409` con el contenido actual y
su huella en el detalle, candidato rechazado `422` con la salida
del generador, sin generador o sin copia posible `503` con motivo,
contenido mayor de 1 MiB `413`, reautenticación delicada `403` con
código `reauth_required` y recarga fallida con el archivo ya
guardado dicha como tal. El borrado SHALL seguir mapeando
`NotFound` a `404`, identidad propia a `403` con código
`protected_unit` y fallos de systemd según su clase. La respuesta
SHALL usar la envoltura existente con detalle estructurado cuando
el desenlace lo necesita.

#### Scenario: Conflicto al guardar

- **WHEN** el archivo cambió en disco desde que se abrió
- **THEN** la respuesta SHALL ser `409` con lo que hay en disco y
  el archivo SHALL quedar intacto

#### Scenario: Borrar la propia

- **WHEN** se intenta borrar la Quadlet propia declarada
- **THEN** la respuesta SHALL ser `403` con código `protected_unit`

### Requirement: Registro de edición y borrado

La aplicación SHALL registrar cada guardado, restauración y
borrado como evento estructurado de tracing, que en despliegue
Quadlet acaba en el journal de la unidad, con actor `sub` si hay
sesión, nombre de fichero, acción y resultado. Nunca SHALL
registrar contenido editado, la salida del generador, secretos ni
email o grupos completos.

#### Scenario: Guardado registrado

- **WHEN** un guardado termina con éxito
- **THEN** SHALL emitirse un evento con la acción y el nombre de
  fichero afectado, sin contenido

#### Scenario: Operación fallida registrada como fallo

- **WHEN** un guardado, una restauración o un borrado falla antes
  de completarse
- **THEN** SHALL emitirse un evento con el resultado de fallo, sin
  fingir una operación que no ocurrió

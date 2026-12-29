# quadlet-edition Specification

## Purpose
Editar quadlets existentes desde podpot: texto entero por el pipeline seguro de la capacidad `editor`, con identidad por nombre de fichero e inmutabilidad del nombre. El borrado vive en la capacidad `editor` como borrado por capas. Errores con su mapeo HTTP y registro de cada operación en el journal.

## Requirements

### Requirement: Inmutabilidad del nombre en la edición

La identidad de una quadlet SHALL ser su nombre de fichero `<stem>.<kind>`. La aplicación NUNCA SHALL renombrar una quadlet durante una edición. Un intento de cambiar el nombre con respecto al recurso indicado SHALL rechazarse con `InvalidName` (`invalid_name`, `400`).

#### Scenario: Intento de renombrado

- **WHEN** una edición pretende cambiar el nombre de fichero del recurso indicado
- **THEN** la respuesta SHALL ser `InvalidName` (`invalid_name`, `400`)
- **AND** SHALL descartarse la operación

### Requirement: Mapeo de errores de edición

Guardar y restaurar SHALL usar los errores del pipeline seguro con
mapeo estable: conflicto en disco `409` con el contenido actual y
su huella en el detalle, candidato rechazado `422` con la salida
del generador, sin generador o sin copia posible `503` con motivo,
contenido mayor de 1 MiB `413`, reautenticación delicada `403` con
código `reauth_required` y recarga fallida con el archivo ya
guardado dicha como tal. La respuesta
SHALL usar la envoltura existente con detalle estructurado cuando
el desenlace lo necesita.

#### Scenario: Conflicto al guardar

- **WHEN** el archivo cambió en disco desde que se abrió
- **THEN** la respuesta SHALL ser `409` con lo que hay en disco y
  el archivo SHALL quedar intacto


### Requirement: Registro de edición

La aplicación SHALL registrar cada guardado y restauración
como evento estructurado de tracing, que en despliegue
Quadlet acaba en el journal de la unidad, con actor `sub` si hay
sesión, nombre de fichero, acción y resultado. Nunca SHALL
registrar contenido editado, la salida del generador, secretos ni
email o grupos completos.

#### Scenario: Guardado registrado

- **WHEN** un guardado termina con éxito
- **THEN** SHALL emitirse un evento con la acción y el nombre de
  fichero afectado, sin contenido

#### Scenario: Operación fallida registrada como fallo

- **WHEN** un guardado o una restauración falla antes
  de completarse
- **THEN** SHALL emitirse un evento con el resultado de fallo, sin
  fingir una operación que no ocurrió

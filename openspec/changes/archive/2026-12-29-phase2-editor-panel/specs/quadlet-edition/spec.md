## REMOVED Requirements

### Requirement: Edición de una quadlet existente

**Reason**: Editar es texto entero por el pipeline seguro de la
capacidad `editor`; reescribir desde el struct tipado pierde
contenido no modelado.
**Migration**: El editor abre el contenido con su huella y guarda
validando con el generador.

### Requirement: Validación y sanitización en edición

**Reason**: Sin campos tipados no hay valores que sanitizar; el
candidato entero lo juzga el generador en contexto.
**Migration**: Ninguna; un candidato rechazado no toca el archivo.

### Requirement: Edición sin pérdida de contenido no modelado

**Reason**: La guarda canónica `unmodelled_content` existía porque
editar reescribía desde campos modelados. Con el editor el texto se
conserva entero y la guarda ya no hace falta.
**Migration**: Comentarios, claves desconocidas y formato no
canónico se editan en el panel como el resto del texto. Un `.pod`
sigue sin gobernarse y se enseña no soportado.

## MODIFIED Requirements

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

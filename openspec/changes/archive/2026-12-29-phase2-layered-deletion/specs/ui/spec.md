## MODIFIED Requirements

### Requirement: Borrado de quadlets desde el panel

El panel SHALL ofrecer borrar servicio, tarjeta y recurso
con confirmación exacta por capas, nunca con un clic
distraído: antes de confirmar SHALL pedir el plan al
servidor y enseñar la lista exacta de archivos, unidades
que se paran, recursos y objetos que se conservan y, en
recurso, el objeto real con su casilla aparte sin marcar.
Borrar el volumen real SHALL exigir escribir su nombre
entero en la confirmación. Un recurso referenciado SHALL
enseñar el bloqueo diciendo qué servicios y tarjetas lo
usan, sin botón que lo desbloquee. La tarjeta propia y su
servicio SHALL enseñar borrar bloqueado con su motivo. Al
terminar SHALL refrescar el modelo y avisar del desenlace
por capas con la identidad publicada —nombre de archivo o de
tarjeta—; un parcial SHALL decirse parcial con lo hecho y
lo no hecho. Al fallar SHALL mostrar el `error.message`
devuelto por la API, y la reautenticación SHALL guiarse sin
reejecutar sola al volver.

#### Scenario: Confirmación con la lista exacta

- **WHEN** se pulsa borrar sobre una tarjeta
- **THEN** la confirmación SHALL listar los archivos exactos,
  las unidades que se paran y los recursos que se conservan
  antes de enviar la ejecución

#### Scenario: Casilla de objeto real nace sin marcar

- **WHEN** se abre la confirmación de borrar un recurso no
  referenciado
- **THEN** la casilla de borrar también el objeto real SHALL
  nacer sin marcar y confirmar sin tocarla SHALL borrar solo
  el archivo

#### Scenario: Nombre de volumen escrito entero

- **WHEN** se marca borrar el volumen real
- **THEN** confirmar SHALL quedar bloqueado hasta escribir el
  nombre exacto del volumen

#### Scenario: Recurso referenciado enseña quién lo usa

- **WHEN** se pulsa borrar sobre un recurso referenciado
- **THEN** la confirmación SHALL enseñar el bloqueo con los
  servicios y tarjetas que lo usan y NO SHALL ofrecer
  ejecutar

#### Scenario: Borrado cancelado

- **WHEN** el usuario cancela la confirmación
- **THEN** NO SHALL enviarse petición alguna de ejecución

# editor Specification

## Purpose

Guardar un Quadlet como texto entero sin romper la casa: validar con
el generador real antes de tocar el archivo, copiar la versión
anterior fuera de la raíz, bloquear el conflicto en disco enseñando
lo que hay, guardar atómicamente, recargar sin reiniciar y poder
restaurar la copia por el mismo camino.

## ADDED Requirements

### Requirement: Validación con el generador en contexto

Guardar, crear por el pipeline o restaurar un Quadlet SHALL validar
antes el candidato con el generador Quadlet en `--dryrun`, en
contexto: un temporal con los archivos Quadlet de la raíz y el
candidato sustituido o añadido, con `QUADLET_UNIT_DIRS` apuntando a
ese temporal, argumentos separados sin shell, plazo y salida
acotada. Si el generador rechaza el candidato, el archivo real NO
SHALL tocarse, no SHALL copiarse ni recargarse, y la salida del
generador SHALL devolverse recortada y marcada como salida de la
herramienta, sin escribirse en el journal. El temporal SHALL
borrarse siempre.

#### Scenario: Candidato válido

- **WHEN** el generador acepta el candidato en contexto
- **THEN** el guardado SHALL seguir con copia, escritura atómica y
  recarga, sin reiniciar nada

#### Scenario: Candidato rechazado

- **WHEN** el generador rechaza el candidato
- **THEN** el archivo SHALL quedar intacto, sin copia ni recarga, y
  la salida del generador SHALL enseñarse a quien guarda

#### Scenario: Referencia a un vecino de la raíz

- **WHEN** el candidato referencia un archivo Quadlet que existe en
  la raíz
- **THEN** la validación SHALL juzgarlo junto a ese vecino y no
  suelto

### Requirement: Sin generador alcanzable no se guarda

Sin generador alcanzable —ni ruta declarada que exista ni ruta
conocida en el sistema de archivos visible— guardar, crear por el
pipeline y restaurar un Quadlet SHALL bloquearse con código
`generator_unavailable`, el motivo y la ruta declarada o las rutas
buscadas, sin tocar el disco. Abrir el contenido y listar copias
SHALL seguir funcionando. No SHALL ofrecerse guardar sin validar
como vía degradada.

#### Scenario: Guardar sin generador

- **WHEN** se guarda un Quadlet sin generador alcanzable
- **THEN** SHALL contestarse el bloqueo con su motivo y el archivo
  SHALL quedar intacto

#### Scenario: Abrir sin generador

- **WHEN** se abre un Quadlet sin generador alcanzable
- **THEN** el contenido y la huella SHALL devolverse con el estado
  del generador declarado no alcanzable

### Requirement: Huella de contenido y conflicto bloqueante

Abrir un archivo SHALL devolver su texto y su huella: tamaño, fecha
de modificación y resumen del contenido. Guardar SHALL exigir la
huella base y el servidor SHALL comparar tamaño y resumen contra el
disco justo antes de escribir. Si no casan, guardar SHALL bloquearse
con código `content_conflict` devolviendo el contenido actual en
disco y su huella nueva, sin tocar el archivo. El mismo contenido
reescrito NO SHALL ser conflicto y un cambio con la misma fecha sí
SHALL serlo.

#### Scenario: El archivo cambió en disco

- **WHEN** se guarda con una huella base que ya no casa con el disco
- **THEN** SHALL contestarse el conflicto con el contenido actual y
  su huella, y el archivo SHALL quedar intacto

#### Scenario: Mismo contenido reescrito

- **WHEN** el archivo se reescribió con el mismo contenido desde que
  se abrió
- **THEN** guardar NO SHALL tratarse como conflicto

### Requirement: Copia previa restaurable

Antes de cada guardado que cambia el contenido SHALL copiarse la
versión anterior fuera del directorio descubierto, con fecha,
permisos cerrados y manifiesto con ruta original, fecha, huella y
quién guardó. Se SHALL conservar las últimas 20 copias por archivo
y ninguna de más de 90 días, podando al guardar sin borrar la recién
hecha. Sin directorio de copias resoluble o escribible, guardar
SHALL bloquearse con motivo y sin tocar el archivo. La ficha SHALL
poder listar las copias de su archivo.

#### Scenario: Guardado con copia

- **WHEN** se guarda un cambio válido
- **THEN** la versión anterior SHALL quedar copiada fuera de la raíz
  y listada en las copias del archivo

#### Scenario: Retención

- **WHEN** un archivo acumula más de 20 copias o copias de más de
  90 días
- **THEN** la poda SHALL dejar las 20 últimas dentro de plazo, sin
  borrar la recién hecha

#### Scenario: Sin copia posible

- **WHEN** el directorio de copias no se puede crear o escribir
- **THEN** guardar SHALL bloquearse con motivo y el archivo SHALL
  quedar intacto

### Requirement: Guardado atómico, recarga sin reiniciar y sin-cambios

Un guardado válido SHALL escribir atómicamente conservando los
permisos del archivo, pedir `daemon-reload` y NO reiniciar ningún
contenedor. Guardar el mismo contenido SHALL decirse sin-cambios:
ni copia, ni escritura, ni recarga. Si la recarga falla con el
archivo ya guardado, el archivo SHALL quedarse, el error SHALL
viajar como `reload_failed_after_save` con la copia y la huella
nueva, y el modelo SHALL avisarse igual porque el disco cambió.

#### Scenario: Guardado válido

- **WHEN** se guarda un cambio que valida
- **THEN** el archivo SHALL quedar escrito entero, systemd SHALL
  recargar y ningún contenedor SHALL reiniciarse

#### Scenario: Guardar sin cambios

- **WHEN** el contenido guardado es el que ya hay en disco
- **THEN** el resultado SHALL decirse sin-cambios, sin copia ni
  recarga

#### Scenario: Recarga fallida tras guardar

- **WHEN** `daemon-reload` falla con el archivo ya guardado
- **THEN** el error SHALL decir que el archivo quedó guardado y la
  copia SHALL quedar listada para restaurar

### Requirement: Restaurar por el mismo pipeline

Restaurar una copia previa SHALL pasar por el mismo pipeline que
guardar: huella base contra disco, validación con el generador,
copia de lo que se sustituye, guardado atómico y recarga sin
reiniciar. El manifiesto de la copia SHALL casar con el archivo
pedido y el identificador SHALL ser opaco, sin rutas del cliente.
Restaurar SHALL pedir reautenticación delicada.

#### Scenario: Restauración correcta

- **WHEN** se restaura una copia con la huella actual
- **THEN** el contenido SHALL volver, lo sustituido SHALL quedar
  copiado y systemd SHALL recargar sin reiniciar

#### Scenario: Restaurar con huella vieja

- **WHEN** el archivo cambió desde que la ficha enseñó su huella
- **THEN** restaurar SHALL contestarse como conflicto sin tocar el
  archivo

### Requirement: Límite de edición

El contenido editable SHALL acotarse a 1 MiB. Un archivo mayor NO
SHALL abrirse para editar y SHALL contestarse con su tamaño y el
límite; un guardado mayor SHALL rechazarse sin tocar el disco. Un
archivo que no es texto UTF-8, que es enlace simbólico en la raíz o
que no es archivo regular SHALL contestarse con su código y sin
contenido inventado.

#### Scenario: Archivo demasiado grande

- **WHEN** se abre un Quadlet de más de 1 MiB
- **THEN** SHALL contestarse con su tamaño y el límite, sin entregar
  el contenido

#### Scenario: Guardado demasiado grande

- **WHEN** se guarda un contenido de más de 1 MiB
- **THEN** SHALL rechazarse sin tocar el disco

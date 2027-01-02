# editor Specification

## Purpose

Guardar un Quadlet como texto entero sin romper la casa: validar con
el generador real antes de tocar el archivo, copiar la versión
anterior fuera de la raíz, bloquear el conflicto en disco enseñando
lo que hay, guardar atómicamente, recargar sin reiniciar y poder
restaurar la copia por el mismo camino.

## Requirements

### Requirement: Validación con el generador en contexto

Guardar, crear por el pipeline o restaurar un Quadlet SHALL validar
antes el candidato con el generador Quadlet en `--dryrun`, en
contexto: un temporal con los archivos Quadlet de la raíz y el
candidato sustituido o añadido, con `QUADLET_UNIT_DIRS` apuntando a
ese temporal, argumentos separados sin shell y plazo. La salida del
generador SHALL drenarse entera en flujo buscando el bloque de la
unidad esperada de cada candidato: acotar la captura a un prefijo
NO SHALL rechazar un candidato cuyo bloque caiga más allá, ni
dejar al generador bloqueado o muerto por tubo roto. Lo que se
enseña de la salida SHALL seguir acotado a la cola recortada y
marcada como salida de la herramienta. Si el generador rechaza el
candidato, el archivo real NO SHALL tocarse, no SHALL copiarse ni
recargarse, y la salida SHALL devolverse sin escribirse en el
journal. El temporal SHALL borrarse siempre.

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

#### Scenario: Raíz grande con salida larga

- **WHEN** la raíz tiene tantos Quadlets que el `--dryrun` imprime
  mucho más de 64 KiB antes del bloque del candidato
- **THEN** el candidato válido SHALL aceptarse igual, sin que la
  captura acotada lo juzgue no generado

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

### Requirement: Creación por la API de contenido

Crear un Quadlet nuevo SHALL pasar por el mismo pipeline que
guardar: identidad gobernada, contenido de hasta 1 MiB, validación
en contexto con el candidato añadido a la raíz, escritura sin pisar
nombre existente y `daemon-reload` sin arrancar nada. Sin generador
alcanzable SHALL bloquearse como guardar. No SHALL exigir
directorio de copias, porque no hay versión anterior que copiar.
Crear SHALL pedir reautenticación reciente y registrarse con actor,
archivo, acción y resultado, nunca con contenido.

#### Scenario: Crear válido

- **WHEN** se crea un archivo nuevo cuyo candidato el generador acepta
- **THEN** el archivo SHALL escribirse, SHALL pedirse la recarga y
  ninguna unidad SHALL arrancarse

#### Scenario: Nombre en uso al crear

- **WHEN** se crea un archivo cuyo nombre ya existe en la raíz
- **THEN** SHALL contestarse el duplicado sin pisar el existente

#### Scenario: Crear sin generador

- **WHEN** se crea sin generador alcanzable
- **THEN** SHALL bloquearse con motivo y sin escribir nada

### Requirement: Estado del generador consultable

El estado del generador —alcanzable o no, ruta que valida o
que falta, versión si la da o desconocida dicha, motivo y
rutas buscadas— SHALL poder consultarse sin abrir ningún
archivo, para que crear también nazca en solo lectura con
motivo cuando no hay generador alcanzable. Sin generador o
con el montado sin correr dentro, el motivo SHALL nombrar
el montaje exacto que falta.

#### Scenario: Consultar sin generador

- **WHEN** se consulta el estado sin generador alcanzable
- **THEN** SHALL decirse no alcanzable con su motivo, el
  montaje exacto y las rutas buscadas

#### Scenario: Consultar con versión

- **WHEN** el generador responde y da su versión
- **THEN** el estado SHALL enseñar la ruta y la versión

### Requirement: Quadlet propia editable por el pipeline

Guardar, crear y restaurar la Quadlet propia declarada SHALL
permitirse por el pipeline seguro, validado, con copia y recarga,
sin aplicar hasta el siguiente reinicio. Parar y borrar la propia
SHALL seguir bloqueado con motivo. Abrir el contenido SHALL decir
si el archivo es el propio.

#### Scenario: Editar la propia

- **WHEN** se guarda la Quadlet propia con autenticación reciente y
  el generador acepta el candidato
- **THEN** SHALL guardarse con copia y recarga, sin reiniciar el
  panel

#### Scenario: Borrar la propia

- **WHEN** se intenta borrar la Quadlet propia
- **THEN** SHALL bloquearse con motivo y el archivo SHALL quedar
  intacto

### Requirement: Archivos referenciados editables contra el modelo

Un archivo referenciado por un Quadlet descubierto SHALL poder
abrirse y guardarse cuando existe en el disco visible y su destino
real es un archivo regular, sea secreto o credencial y esté donde
esté, sin valla de HOME. Se SHALL identificar por la entidad que lo
declara, la clave y el valor exactos, y el servidor SHALL resolverlo
contra las referencias del modelo reconstruido: la API NO SHALL
aceptar una ruta libre del cliente y lo no declarado SHALL
rechazarse sin leerlo, aunque exista. Abrir, listar copias, guardar
y restaurar SHALL pedir reautenticación reciente antes de resolver o
leer. Guardar SHALL comparar la huella base contra el destino real,
bloquear el conflicto devolviendo el contenido actual y su huella,
copiar la versión anterior fuera de la raíz asociada a la ruta real,
escribir atómicamente conservando los permisos del destino y podar
la retención, con límite de edición de 1 MiB y rechazo de lo no
UTF-8. Guardar un referenciado NO SHALL validar con el generador ni
pedir `daemon-reload`, y sin generador alcanzable SHALL seguir
pudiendo guardarse. Restaurar SHALL pasar por el mismo camino. El
contenido referenciado NO SHALL ir al journal, a la URL ni a
descargas; el registro SHALL decir actor, entidad, clave, ruta y
tarjetas afectadas, nunca qué llevaba dentro.

#### Scenario: Secreto referenciado editable

- **WHEN** un servicio declara un `AuthFile=` accesible y se abre y
  guarda con autenticación reciente
- **THEN** SHALL abrirse con huella y copias, guardarse con copia
  previa y sin recarga, y su contenido NO SHALL aparecer en el
  registro ni en los errores

#### Scenario: Ruta arbitraria no declarada

- **WHEN** se pide a la API un archivo existente que ningún Quadlet
  descubierto declara
- **THEN** SHALL rechazarse sin leerlo

#### Scenario: Abrir sin autenticación reciente

- **WHEN** se abre un referenciado con autenticación de más de 15
  minutos
- **THEN** SHALL contestarse `reauth_required` sin enseñar contenido
  ni tocar el disco

#### Scenario: Guardar sin generador

- **WHEN** no hay generador alcanzable y se guarda un referenciado
  accesible
- **THEN** SHALL guardarse con copia, conflicto y atomicidad, sin
  validación ni recarga

### Requirement: Enlace, no regular y referencia rota

Si la ruta referenciada es un enlace simbólico, abrir SHALL enseñar
la ruta real resuelta y guardar SHALL escribir sobre el destino con
sus permisos, sin sustituir el enlace por un archivo regular. Si lo
referenciado existe y no es archivo regular —directorio, FIFO,
dispositivo o socket— SHALL enseñarse como no regular con su clase
y NO SHALL abrirse. Si el archivo no existe y su directorio padre
sí, SHALL enseñarse como referencia rota y NO SHALL crearse en
silencio desde el editor. Si la ruta real es un Quadlet descubierto,
la vía referenciada NO SHALL editarlo: SHALL dirigirse a su editor
de Quadlet, con validación y recarga.

#### Scenario: Enlace simbólico al destino

- **WHEN** se guarda un referenciado que es un enlace a un archivo
  regular
- **THEN** el destino SHALL quedar escrito con sus permisos y el
  enlace SHALL seguir siendo enlace

#### Scenario: Directorio referenciado

- **WHEN** un `Volume=` declara un directorio existente
- **THEN** SHALL enseñarse como no regular y no como referencia rota,
  y NO SHALL abrirse en el editor

#### Scenario: Quadlet referenciado

- **WHEN** una referencia apunta a un Quadlet descubierto en la raíz
- **THEN** la vía referenciada SHALL rechazarlo y el panel SHALL
  enlazar a su editor de Quadlet

### Requirement: Mover servicio y renombrar tarjeta por etiqueta

Mover un servicio a otra tarjeta y renombrar una tarjeta entera
SHALL reescribir solo la línea `Label=podpot.stack=...` dentro
de `[Container]` de cada `.container` afectado: sustituirla si
la etiqueta efectiva existe, añadirla al final de la última
sección `[Container]` si no existe y retirarla al sacar el
servicio a tarjeta propia. El resto de cada archivo SHALL
quedar byte a byte, incluidos comentarios, orden, claves
desconocidas y fines de línea. Renombrar archivos y unidades
NO SHALL hacerse por esta vía. El nombre destino SHALL
validarse con el mismo criterio que la creación antes de tocar
disco. Antes de ejecutar SHALL enseñarse el plan exacto con
origen, destino, si el destino ya existe y los servicios se
unen a él, y la lista de archivos con su huella; ejecutar SHALL
exigir esa membresía y esas huellas, y si un candidato entra en
conflicto, no valida o no se puede reescribir sin ambigüedad,
NO SHALL escribirse ninguno y SHALL decirse cuál y por qué.
La validación SHALL ser del conjunto en un mismo contexto con
todos los candidatos sustituidos. Ejecutar SHALL copiar antes
todos los archivos, escribirlos atómicamente conservando
permisos y pedir una sola recarga de systemd, sin reiniciar
ningún contenedor. Sin generador alcanzable, ejecutar SHALL
bloquearse como todo guardado de Quadlet. Mover al destino
actual o renombrar al mismo nombre SHALL decirse sin-cambios,
sin copia ni recarga. La tarjeta propia de podpot NO SHALL
moverse ni renombrarse por esta vía, ni SHALL unirse otro
servicio a ella. El registro SHALL decir actor, acción,
origen, destino, archivos y resultado, nunca contenido.

#### Scenario: Mover conserva el archivo salvo la etiqueta

- **WHEN** se mueve un servicio a otra tarjeta y el generador
  acepta el conjunto
- **THEN** su archivo SHALL diferir del anterior solo en la
  línea de etiqueta, con copia previa y una recarga, sin
  reiniciar el contenedor

#### Scenario: Sin etiqueta gana la suya y quitarla deja tarjeta propia

- **WHEN** un servicio sin etiqueta se mueve a una tarjeta y
  después se saca a tarjeta propia
- **THEN** primero SHALL ganar su línea de etiqueta en
  `[Container]` y después SHALL perderla, quedando en tarjeta
  propia

#### Scenario: Renombrar valida todos antes de escribir ninguno

- **WHEN** al renombrar una tarjeta un candidato es rechazado
  por el generador o entra en conflicto
- **THEN** ningún archivo SHALL quedar escrito y el error SHALL
  nombrar el candidato y el motivo

#### Scenario: Destino que ya existe se une sabiéndolo

- **WHEN** el nombre destino ya es una tarjeta con servicios
- **THEN** el plan SHALL decir que los servicios se unen a ella
  y la confirmación SHALL enseñarlo antes de ejecutar

#### Scenario: Bloqueos sin tocar disco

- **WHEN** el nombre destino es inválido, la etiqueta se repite
  con valores distintos o no hay generador alcanzable
- **THEN** ejecutar SHALL bloquearse con su motivo y ningún
  archivo SHALL cambiar

### Requirement: Parcial de escritura múltiple dicho parcial

Si la escritura de un renombrado o de un movimiento múltiple
falla a mitad, los archivos ya escritos SHALL restaurarse
desde su contenido anterior por escritura atómica y el
resultado SHALL decirse parcial con la lista exacta de
restaurados, de no restaurados si la restauración también
falla y del archivo que falló, con detalle estructurado. Un
parcial NO SHALL resumirse como éxito ni como bloqueo limpio.
Si la recarga falla con los archivos ya escritos, SHALL
decirse con las copias listadas, como en el guardado simple.

#### Scenario: Fallo a mitad restaura lo escrito

- **WHEN** escribir el segundo archivo de un renombrado falla
- **THEN** el primero SHALL quedar restaurado a su contenido
  anterior y el resultado SHALL decir parcial listándolo

### Requirement: Borrado por capas con preflight entero

Borrar un servicio, una tarjeta o un recurso SHALL separar
archivo, unidad y objeto real, con preflight entero antes de
tocar nada: objetivo gobernado, protección propia,
referencias que bloquean, membresía y huellas del plan
enseñado, nombre de volumen escrito si se pide el objeto
real y copia previa posible. Si algo bloquea, NO SHALL
ejecutarse nada y SHALL decirse qué y por qué. Borrar un
servicio o una tarjeta SHALL parar primero sus contenedores
en marcha con el Stop existente, con resultado por servicio;
si un Stop falla, NO SHALL borrarse ningún archivo y el
parcial SHALL decirse parcial. Con los contenedores parados
SHALL copiarse antes cada archivo por el pipeline de copias,
borrarse los `.container`, pedirse una sola recarga de
systemd y conservarse volúmenes, redes e imágenes: el
borrado normal conserva los datos aunque el archivo se vaya.
Borrar un recurso referenciado SHALL bloquearse diciendo qué
servicios y tarjetas lo usan, incluidas las referencias por
nombre crudo, sin casilla que lo desbloquee. Borrar un
recurso no referenciado SHALL borrar por defecto solo el
archivo; el objeto real SHALL borrarse solo con casilla
aparte sin marcar y, en volumen, con su nombre exacto
escrito y comprobado en el servidor, después del archivo y
de la recarga, por la API de Podman y sin borrado forzado.
La tarjeta propia de podpot y su servicio SHALL seguir con
borrar bloqueado y su motivo. El registro SHALL decir actor,
objetivo, capa y resultado, nunca contenido.

#### Scenario: Servicio en marcha se para, se borra y conserva

- **WHEN** se borra un servicio en marcha que referencia un
  volumen y una red
- **THEN** su contenedor SHALL pararse, su archivo SHALL
  borrarse con copia previa y una recarga, y volumen y red
  SHALL conservarse listados como conservados

#### Scenario: Stop fallido no borra ningún archivo

- **WHEN** al borrar una tarjeta un Stop falla
- **THEN** ningún archivo SHALL borrarse y el resultado SHALL
  decir parcial con lo parado y lo que sigue en marcha

#### Scenario: Recurso referenciado bloqueado diciendo quién

- **WHEN** se intenta borrar un recurso que un servicio usa,
  también por nombre crudo
- **THEN** el borrado SHALL bloquearse nombrando servicio y
  tarjeta, sin tocar archivo ni objeto

#### Scenario: Recurso sin casilla solo archivo, con casilla objeto

- **WHEN** se borra un recurso no referenciado sin marcar la
  casilla, y después otro marcándola
- **THEN** el primero SHALL perder solo su archivo
  conservando el objeto real, y el segundo SHALL perder
  archivo y objeto

#### Scenario: Volumen sin nombre exacto bloqueado en servidor

- **WHEN** se pide borrar el volumen real sin escribir su
  nombre exacto, aunque el panel se salte la confirmación
- **THEN** el servidor SHALL bloquear sin tocar archivo ni
  volumen

### Requirement: Parcial de borrado dicho por capas

Si una capa del borrado falla después de que otra ya cambió
el estado —archivo borrado a mitad, recarga fallida con
archivos ya fuera, objeto real que Podman se niega a
borrar— el resultado SHALL decirse parcial por capas con la
lista exacta de lo hecho, lo no hecho y las copias previas,
con detalle estructurado. Un parcial NO SHALL resumirse como
éxito ni como bloqueo limpio. Si el objeto real ya no
existía, la capa SHALL decirse ya ausente y NO SHALL contar
como parcial.

#### Scenario: Objeto real que Podman se niega

- **WHEN** se borra un recurso con casilla y Podman se niega
  a borrar el objeto porque algo lo usa
- **THEN** el resultado SHALL decir archivo fuera y objeto
  todavía presente, sin forzar y sin fingir éxito entero

### Requirement: Sin vía de escritura por campos modelados

Crear, editar, mover, renombrar y borrar SHALL pasar solo por
el pipeline seguro de texto entero y sus planes exactos. NO
SHALL quedar ninguna ruta, formulario ni guarda que escriba
un Quadlet renderizándolo desde campos modelados, ni aviso
de formulario provisional, ni rechazo por contenido no
modelado: las claves desconocidas y los comentarios se
conservan porque el texto viaja entero. La lectura tipada de
la definición para la ficha es solo lectura y NO SHALL
aceptarse como cuerpo de escritura en ninguna ruta.

#### Scenario: Clave desconocida al guardar

- **WHEN** se guarda un Quadlet con una clave que podpot no
  modela y el generador lo valida
- **THEN** el archivo SHALL conservar la clave tal cual
- **AND** ninguna guarda SHALL rechazarlo por no modelado

#### Scenario: Definición como cuerpo de escritura

- **WHEN** un cliente intenta crear o editar enviando campos
  modelados en vez de texto entero
- **THEN** ninguna ruta SHALL escribir el Quadlet desde esos
  campos

### Requirement: Reescritura conservadora de AutoUpdate
Reescribir la política SHALL tocar solo la línea `AutoUpdate=` dentro de `[Container]` dejando el resto byte a byte, insertando tras `Image=` si falta y retirando la línea al pasar a sin política. Duplicada, continuada o sin sección SHALL bloquear dicho sin escribir.

#### Scenario: Insertar tras la imagen
- **WHEN** un servicio sin política pasa a `local`
- **THEN** `AutoUpdate=local` SHALL nacer tras su línea `Image=` y el resto SHALL quedar byte a byte

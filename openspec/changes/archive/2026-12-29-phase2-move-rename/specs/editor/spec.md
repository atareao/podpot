## ADDED Requirements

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

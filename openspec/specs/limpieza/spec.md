# limpieza Specification

## Purpose

La limpieza protegida por referencias: solo huérfanos
reales por categoría, con lista exacta, espacio
estimado o desconocido y ejecución con plan
confirmado y parcial por elemento. Lo referenciado
por un Quadlet queda fuera corra o no corra.

## Requirements

### Requirement: Elegibilidad protegida por referencias

La elegibilidad SHALL calcularse contra la instantánea
reconstruida y el inventario de la misma lectura. Todo
objeto referenciado por un archivo descubierto —por
archivo o por nombre crudo—, cada recurso declarado
aunque nadie corra, la imagen declarada de cada
servicio aunque su contenedor no exista, la imagen de
inicialización de un `.volume`, la fuente de un
`Mount=` de volumen o imagen, cada objeto que un
contenedor existente usa corra o esté parado, el
contenedor y la imagen propios, la imagen padre de
cualquier imagen existente y las redes de sistema NO
SHALL ofrecerse. Solo SHALL ofrecerse contenedores
parados sin unidad que los reclame, imágenes
etiquetadas sin referencia, imágenes intermedias sin
etiqueta como caché, y redes y volúmenes que ningún
archivo menciona, sin contenedor que los use.

#### Scenario: Referencia por nombre crudo protege

- **WHEN** un servicio declara un volumen o una red
  por nombre crudo y ese objeto existe sin archivo
  propio
- **THEN** NO SHALL ofrecerse en la limpieza

#### Scenario: Imagen de tarjeta parada protege

- **WHEN** una tarjeta está parada y su imagen
  declarada sigue en disco
- **THEN** esa imagen NO SHALL ofrecerse

#### Scenario: Imagen vieja de Update ofrecida

- **WHEN** Update dejó una imagen etiquetada que ya
  ningún archivo referencia ni contenedor usa
- **THEN** SHALL ofrecerse en imágenes sin referencia
  enseñando su etiqueta

#### Scenario: Volumen referenciado sin nadie en marcha

- **WHEN** un volumen referenciado por un Quadlet
  existe y ningún contenedor corre
- **THEN** NO SHALL ofrecerse

### Requirement: Ante la duda se protege y foto incompleta bloquea

Con capa de archivos, systemd o Podman degradada,
archivo no soportado, excluido o inválido, clave no
modelada que puede referenciar objetos, referencia
rota, ambigua o en conflicto, identidades duplicadas
o vacías en el inventario, o uso desconocido de algún
contenedor existente, el plan SHALL bloquear entero
dicho con su motivo y NO SHALL ofrecer lista a
medias. Lo ambiguo, en conflicto o roto SHALL
proteger el objeto que nombra.

`PodmanArgs=` en un `.container` SHALL juzgarse
argumento a argumento contra una lista cerrada de
permitidos que limitan o comportan sin nombrar ningún
objeto de Podman ni ninguna ruta, con la forma del
valor comprobada en cada argumento. Argumento fuera
de la lista, desconocido, con valor de forma inválida
o con tokenización dudosa SHALL bloquear entero
nombrando el argumento concreto en el idioma del
panel. `PodmanArgs=` fuera de `.container` y
`GlobalArgs=`, `Rootfs=` y `VolumesFrom=` SHALL
seguir bloqueando enteros dichos. `--cap-add` con
`SYS_ADMIN` NO SHALL bloquear ni pasar en silencio:
el plan SHALL enseñarlo como aviso en el idioma del
panel.

#### Scenario: Capa degradada bloquea entero

- **WHEN** la capa Podman o la de archivos llega
  degradada al pedir el plan
- **THEN** el plan SHALL decirse bloqueado sin ofrecer
  ningún elemento

#### Scenario: Ambiguo protege

- **WHEN** una referencia coincide con varios
  candidatos y no se elige ninguno en silencio
- **THEN** el objeto nombrado NO SHALL ofrecerse

#### Scenario: PodmanArgs seguro no bloquea

- **WHEN** un `.container` declara
  `PodmanArgs=--init --cpus=2`
- **THEN** la limpieza NO SHALL bloquear por esa clave

#### Scenario: PodmanArgs peligroso bloquea nombrado

- **WHEN** un `.container` declara un argumento que
  nombra un objeto o una ruta, o uno desconocido
- **THEN** el plan SHALL bloquear entero y el motivo
  SHALL nombrar ese argumento

#### Scenario: Valor inválido o tokenización dudosa

- **WHEN** un argumento permitido lleva un valor que
  no encaja en su forma, o el valor de `PodmanArgs=`
  no se puede tokenizar sin adivinar
- **THEN** el plan SHALL bloquear entero nombrando el
  argumento o la tokenización dudosa

#### Scenario: SYS_ADMIN avisa sin bloquear

- **WHEN** un `.container` declara
  `PodmanArgs=--cap-add=SYS_ADMIN`
- **THEN** el plan SHALL enseñarlo como aviso y NO
  SHALL bloquear por ello

### Requirement: Espacio estimado bajo demanda o desconocido

El espacio SHALL pedirse solo al pedir el plan o al
refrescarlo a mano, sin sondeo y sin recorrer
volúmenes. Imagen y caché SHALL enseñar el tamaño que
la API atribuye etiquetado estimado, y su total SHALL
sumar estimados etiquetado estimado. Volumen SHALL
enseñar tamaño solo si el listado lo da sin recorrer
contenido; si no, desconocido, fuera del total y con
su conteo dicho. Red y contenedor parado SHALL
enseñar espacio no aplicable sin cifra inventada.

#### Scenario: Desconocido no suma como cero

- **WHEN** un volumen huérfano no trae tamaño en el
  listado
- **THEN** SHALL enseñarse desconocido y el total de
  su categoría NO SHALL contarlo como cero

### Requirement: Caché sin prune

La caché de construcción SHALL ofrecerse como
imágenes sin etiqueta de repositorio, sin referencia,
sin contenedor que las use y sin hijas, listadas una
a una con identificador corto, fecha si la API la da
y tamaño estimado. NO SHALL invocarse ningún prune:
decide la lista exacta y la selección.

#### Scenario: Intermedia listada una a una

- **WHEN** una imagen intermedia sin etiqueta no la
  referencia ningún archivo ni la usa contenedor ni
  hija alguna
- **THEN** SHALL aparecer en caché con su identidad
  propia, borrable por selección

### Requirement: Ejecución con plan confirmado y parcial

Ejecutar SHALL devolver la selección exacta por
categoría e identidad, re-resolver contra el modelo
reconstruido y, si el trabajo esperó en cola, otra vez
al arrancar. El elemento que dejó de ser huérfano NO
SHALL borrarse y SHALL quedar en error dicho sin
tumbar el resto. Ningún borrado SHALL forzarse:
contenedor parado sin sus volúmenes, imagen sin
forzar y negativa de Podman enseñada por elemento con
su motivo. Ya ausente SHALL terminar bien diciendo
que ya no estaba. Nada SHALL borrarse por categoría
entera sin selección.

#### Scenario: Deja de ser huérfano entre plan y ejecución

- **WHEN** un elemento seleccionado pasa a estar
  referenciado antes de ejecutarse su borrado
- **THEN** NO SHALL borrarse y el parcial SHALL
  decirlo por ese elemento

#### Scenario: Podman se niega sin forzar

- **WHEN** Podman retiene un elemento seleccionado y
  se niega a borrarlo
- **THEN** SHALL enseñarse su motivo por elemento y
  NO SHALL reintentarse forzando

### Requirement: Volúmenes reforzados y reautenticación

Plan y ejecución SHALL exigir reautenticación reciente
siempre. Cada volumen seleccionado SHALL exigir
escribir su nombre exacto, comprobado en servidor
antes de crear el trabajo; sin eso NO SHALL borrarse
nada y SHALL decirse por qué.

#### Scenario: Volumen sin nombre escrito

- **WHEN** se confirma un volumen sin escribir su
  nombre exacto
- **THEN** la ejecución SHALL bloquearse sin tocar
  nada y decir el motivo

### Requirement: Anterior y candidata protegidas en limpieza
La imagen anterior anotada y la candidata SHALL quedar fuera del barrido de limpieza por identificador y por digest de repositorio. Estado de actualizaciones ilegible SHALL bloquear las categorías de imágenes dicho como capa degradada, sin bloquear contenedores, redes ni volúmenes.

#### Scenario: Anterior huérfana anotada
- **WHEN** la imagen anterior ya no la usa ningún contenedor pero sigue anotada
- **THEN** la limpieza NO SHALL ofrecerla y SHALL contarla entre lo protegido

### Requirement: Protección solo vigente
La limpieza SHALL proteger la imagen anterior y la candidata solo mientras la anotación viga —plazo sin caducar o bloqueo de revertida vigente— y SHALL volver a ofrecerlas como huérfanas tras descartar la vuelta atrás o caducar el plazo si nada más las protege. Con el estado de actualizaciones ilegible NO SHALL ofrecer imágenes ni caché y SHALL decirlo, dejando el resto de categorías.

#### Scenario: Anterior caducada ofrecible
- **WHEN** el plazo de vuelta atrás caducó y nada más referencia la anterior
- **THEN** la limpieza SHALL ofrecerla como huérfana

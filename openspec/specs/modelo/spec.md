# modelo Specification

## Purpose

El modelo de dominio de podpot: tarjetas por etiqueta, recursos sin
dueña, externos sin Quadlet y las tres verdades —archivo, systemd y
Podman— unidas con referencias resueltas y discrepancias visibles.

## Requirements

### Requirement: Tarjetas por etiqueta y tarjeta propia

Las tarjetas SHALL agrupar `.container` solo por
`Label=podpot.stack=<nombre>`, clave fija y no configurable. Un
`.container` sin etiqueta SHALL obtener tarjeta propia nombrada por
su unidad, sin tarjeta común de no agrupados. Cada servicio y recurso
SHALL identificarse por su nombre de archivo. El estado agregado de
una tarjeta SHALL distinguir todo en marcha, todo parado, mezcla,
algún servicio fallido, discrepancia que impide actuar con seguridad
y estado desconocido por error de lectura; un agregado verde con un
servicio fallido dentro NO SHALL permitirse. Mover un servicio o
renombrar una tarjeta SHALL cambiar solo la etiqueta en el archivo:
la siguiente instantánea SHALL enseñar la agrupación nueva y lo que
corre SHALL seguir como estaba hasta su próximo reinicio.

#### Scenario: Dos servicios con la misma etiqueta

- **WHEN** dos `.container` llevan `Label=podpot.stack=atareao`
- **THEN** el modelo SHALL enseñar una tarjeta `atareao` con los dos
  servicios

#### Scenario: Servicio sin etiqueta

- **WHEN** un `.container` no lleva la etiqueta
- **THEN** SHALL aparecer en tarjeta propia, marcada como tal

#### Scenario: Agrupación nueva tras mover

- **WHEN** un servicio se mueve a otra tarjeta reescribiendo su
  etiqueta
- **THEN** la siguiente instantánea SHALL enseñarlo en la tarjeta
  destino sin que su contenedor se haya reiniciado

### Requirement: Recursos sin dueña y grafo de uso

Cada `.volume`, `.network`, `.image` y `.build` SHALL existir una
sola vez como recurso con ficha propia: archivo, unidad resuelta,
objeto real resuelto, quién lo usa y discrepancias. En cada tarjeta
cuyos servicios lo referencian SHALL aparecer como referencia. Si lo
usan varias tarjetas SHALL marcarse compartido indicando con cuáles.
Un recurso que nadie usa SHALL seguir visible en la lista de
recursos.

#### Scenario: Recurso compartido entre dos tarjetas

- **WHEN** servicios de dos tarjetas referencian la misma red
  declarada
- **THEN** la red SHALL aparecer una vez como recurso, referenciada
  desde ambas tarjetas y marcada compartida con las dos

#### Scenario: Recurso sin uso

- **WHEN** un `.volume` descubierto no es referenciado por ningún
  servicio
- **THEN** SHALL aparecer en recursos sin uso, sin desaparecer

### Requirement: Externos sin Quadlet

Todo objeto de Podman que ningún archivo descubierto reclama SHALL
aparecer como externo, marcado sin Quadlet, clasificado por tipo y
sin acciones de ciclo de vida. No SHALL adoptarse automáticamente ni
generársele un Quadlet. Su única salida SHALL ser la página de
limpieza protegida, con lista exacta y confirmaciones; un externo
referenciado por nombre desde un Quadlet NO SHALL ser elegible
aunque no tenga archivo propio, y su ficha SHALL enseñar quién lo
referencia.

#### Scenario: Contenedor lanzado a mano

- **WHEN** el inventario trae un contenedor que ningún archivo
  reclama
- **THEN** SHALL aparecer en externos sin acciones

#### Scenario: Externo referenciado no elegible

- **WHEN** un Quadlet referencia por nombre un volumen o una red
  sin archivo propio
- **THEN** el externo SHALL enseñar quién lo referencia y NO SHALL
  ofrecerse en la limpieza

### Requirement: Tres verdades y nombres resueltos

Cada servicio y recurso SHALL enseñar las tres capas: archivo
descubierto, unidad systemd resuelta y objeto Podman resuelto. La
unidad esperada SHALL salir del sufijo del tipo o de `ServiceName=`;
el nombre real, de `ContainerName=`, `VolumeName=` o `NetworkName=`
o del nombre por defecto `systemd-<stem>`. Archivo, unidad y objeto
real pueden tener tres nombres distintos y la ficha SHALL enseñarlos.

#### Scenario: Nombres personalizados

- **WHEN** un archivo declara `ContainerName=`, `VolumeName=`,
  `NetworkName=` o `ServiceName=`
- **THEN** el modelo SHALL enlazar archivo, unidad y objeto real por
  esos nombres

### Requirement: Referencias resueltas

Una referencia por archivo SHALL enlazar con la ficha del recurso
nombrado. Una referencia por nombre crudo que coincide con el nombre
real de un recurso declarado SHALL enlazar con su ficha, marcada por
nombre, con discrepancia por la dependencia systemd que no crea. Una
referencia que solo coincide con un objeto externo SHALL marcarse
externa. `Pod=` SHALL enseñarse como referencia no soportada. Una
referencia a archivo del sistema SHALL resolverse contra el disco
visible: `%h` y `~` con el HOME del despliegue, `%t` con su
directorio de ejecución, `%%` como porcentaje literal y relativos
contra la raíz de Quadlets; cualquier otro especificador, y `%h` o
`%t` sin el dato del despliegue que los expande, SHALL enseñarse no
accesible con su motivo, sin inventar el valor. La referencia SHALL
publicar ruta resuelta, ruta real si existe, si es editable, motivo
si no lo es, montaje exacto que falta cuando ni el directorio padre
existe, tamaño y fecha del destino. Lo accesible fuera de la raíz
SHALL enseñarse accesible; lo que existe y no es archivo regular
SHALL enseñarse no regular; lo ausente con padre existente SHALL
enseñarse roto; lo ausente sin padre SHALL enseñarse no accesible
con el montaje del padre en la misma ruta. Una referencia ambigua
SHALL marcarse en conflicto sin elegir candidato en silencio.

#### Scenario: Referencia por nombre crudo

- **WHEN** un servicio declara `Network=app` y el nombre real de
  `app.network` es `app`
- **THEN** la referencia SHALL enlazar con la ficha de la red,
  marcada por nombre y con su discrepancia

#### Scenario: Referencia a pod

- **WHEN** un servicio declara `Pod=app.pod`
- **THEN** la referencia SHALL aparecer como no soportada

#### Scenario: Ruta accesible fuera de la raíz

- **WHEN** un servicio declara un `EnvironmentFile=` absoluto fuera
  de la raíz que existe y es regular
- **THEN** la referencia SHALL enseñarse accesible y editable con su
  ruta resuelta y su ruta real

#### Scenario: Ruta fuera de montajes

- **WHEN** la ruta declarada no existe ni existe su directorio padre
  en el disco visible
- **THEN** la referencia SHALL enseñarse no accesible con el montaje
  exacto del padre, sin fingir que el archivo no existe

#### Scenario: Especificador no expandible

- **WHEN** la ruta declarada usa un especificador distinto de `%h`
  y `%t`, o usa `%t` sin directorio de ejecución conocido
- **THEN** la referencia SHALL enseñarse no accesible con el motivo y
  sin montaje inventado

#### Scenario: Montaje del directorio de ejecución

- **WHEN** el Quadlet propio declara `Volume=%t:%t` y el despliegue
  conoce su directorio de ejecución
- **THEN** la referencia SHALL resolverse a ese directorio sin
  discrepancia de no accesible

### Requirement: Discrepancias visibles y explicadas

El modelo SHALL marcar, con explicación en lenguaje llano y acción
posible si existe: pendiente de daemon-reload, unidad fallida con
contenedor vivo, unidad activa con contenedor ausente, recurso
declarado no creado, referencia por nombre sin dependencia,
referencia no soportada, referencia rota, referencia no accesible
desde podpot, `LogDriver` no journald y conflicto de nombre real.
Dos archivos que reclaman la misma unidad o el mismo nombre real del
mismo tipo SHALL quedar en conflicto y bloqueados en el modelo. Las
marcas de fases posteriores NO SHALL emitirse todavía.

#### Scenario: Unidad fallida con contenedor vivo

- **WHEN** systemd dice que la unidad falló y Podman dice que el
  contenedor corre
- **THEN** la ficha SHALL enseñar ambas capas y la discrepancia

#### Scenario: Recurso declarado no creado

- **WHEN** un recurso declarado no existe en el inventario de Podman
- **THEN** SHALL marcarse como no creado

#### Scenario: Conflicto de nombre real

- **WHEN** dos archivos reclaman el mismo nombre real
- **THEN** ambos SHALL enseñarse en conflicto y bloqueados

### Requirement: Capas degradables

Cada capa —archivos, systemd y Podman— SHALL declarar su salud en la
instantánea. Sin bus de systemd o sin socket de Podman, el modelo
SHALL servirse con la capa marcada como no disponible y sin inventar
estados, externos ni ausencias; NO SHALL contestarse un 500 por una
capa caída. Sin directorio de Quadlets, la capa de archivos SHALL
enseñar el error visible con el modelo vacío.

#### Scenario: Sin socket de Podman

- **WHEN** el inventario de Podman no responde
- **THEN** la instantánea SHALL servirse con la capa Podman marcada
  y sin dar recursos por no creados

#### Scenario: Sin bus de systemd

- **WHEN** la lectura de unidades falla
- **THEN** la instantánea SHALL servirse con la capa systemd marcada
  y sin dar unidades por no cargadas

### Requirement: Acciones sobre el grafo

Start, Stop y Restart de una tarjeta SHALL actuar solo sobre
los `.container` agrupados en ella, en secuencia dentro de un
trabajo de acción, con progreso y resultado por servicio:
systemd tira de los recursos referenciados al arrancar y
podpot NO SHALL accionarlos por su cuenta. Un Stop de tarjeta
NO SHALL parar una red compartida con otra tarjeta ni tocar
volúmenes o imágenes referenciados. Las acciones individuales
de servicio y de recurso SHALL salir de su ficha, sobre la
identidad del modelo, también como trabajo. Cada paso SHALL
escribir su progreso y su resultado como líneas de acción en
el flujo de logs de la tarjeta afectada. Un fallo parcial
SHALL decirse parcial, por servicio, sin resumirse como éxito.

#### Scenario: Stop con recurso compartido

- **WHEN** se para una tarjeta que referencia una red
  compartida con otra
- **THEN** SHALL pararse solo sus contenedores y la red SHALL
  quedar viva

#### Scenario: Start no acciona el volumen

- **WHEN** se arranca una tarjeta que referencia un volumen
- **THEN** podpot SHALL accionar solo los contenedores y
  systemd tirará del volumen si hace falta

#### Scenario: Fallo parcial

- **WHEN** un servicio de la tarjeta falla al accionar y otro
  no
- **THEN** el resultado SHALL decir el desenlace de cada
  servicio y el conjunto SHALL decirse parcial

#### Scenario: Salida en el flujo de la tarjeta

- **WHEN** un trabajo de tarjeta progresa y termina
- **THEN** su progreso y su resultado por servicio SHALL
  llegar como líneas de acción al flujo de logs de la tarjeta

### Requirement: Bloqueos de acción con motivo

Lo bloqueado NO SHALL ejecutarse ni a medias y SHALL enseñar
su motivo: archivo con error, unidad no cargada o pendiente
de daemon-reload, conflicto de nombre, referencia rota,
ambigua o no soportada que impida actuar con seguridad,
tarjeta propia protegida para Stop y reautenticación necesaria
para reiniciar la propia. El preflight SHALL ser entero antes
de que el trabajo nazca: lo bloqueado NO SHALL crear trabajo
que finja ejecutarse. En una tarjeta, si un servicio está
bloqueado NO SHALL accionarse ninguno. Cada acción SHALL
registrarse en el journal con actor, tarjeta o recurso, acción
y resultado por elemento, sin contenido ni secretos.

#### Scenario: Tarjeta con un servicio bloqueado

- **WHEN** se acciona una tarjeta con un servicio en
  conflicto de nombre
- **THEN** ningún servicio SHALL accionarse, no SHALL nacer
  trabajo y el motivo SHALL enseñarse por servicio

#### Scenario: Registro por elemento

- **WHEN** una acción de tarjeta termina, parcial o bloqueada
- **THEN** el journal SHALL llevar actor, tarjeta, acción y el
  resultado de cada servicio

### Requirement: Cambio pendiente de aplicar

La instantánea SHALL marcar servicio, recurso y tarjeta con
`pending_change`: estado `pending`, `unknown` o `none`, y tarjetas
y servicios afectados. Un servicio en marcha cuyo archivo o cuyo
referenciado editable es más nuevo que el arranque de su unidad
SHALL marcarse `pending` con la discrepancia `pending_apply`; si
corre y la fecha de arranque no se conoce, SHALL marcarse `unknown`
sin inventar; si no corre, SHALL marcarse `none`. Un recurso SHALL
marcarse según los servicios que lo usan y corren y según la fecha
de su archivo y de sus referenciados editables, listando todas las
tarjetas afectadas si es compartido; sin uso en marcha SHALL ser
`none`. La tarjeta SHALL agregar lo pendiente de sus servicios y
recursos referenciados. La comparación SHALL ser en segundos, como
la fecha que publica el modelo. Mover o renombrar un servicio en
marcha SHALL marcarlo pendiente en su tarjeta destino, porque lo
que corre nació con la etiqueta anterior.

#### Scenario: Archivo más nuevo que el arranque

- **WHEN** un servicio corre y su archivo se guardó después de
  arrancar
- **THEN** servicio y tarjeta SHALL marcarse `pending` con la
  discrepancia explicada

#### Scenario: Referenciado más nuevo que el arranque

- **WHEN** un servicio corre y un archivo referenciado editable se
  guardó después de arrancar
- **THEN** servicio y tarjeta SHALL marcarse `pending` listando las
  afectadas, sin recarga de systemd de por medio

#### Scenario: Recurso compartido cambiado

- **WHEN** un recurso compartido es más nuevo que el arranque de
  los servicios que lo usan en varias tarjetas
- **THEN** el recurso SHALL listar todas las tarjetas afectadas

#### Scenario: Sin fecha de arranque

- **WHEN** un servicio corre y su fecha de arranque no se conoce
- **THEN** la marca SHALL ser `unknown`, sin inventar pendiente ni
  aplicado

#### Scenario: Movido en marcha queda pendiente

- **WHEN** un servicio en marcha se mueve a otra tarjeta
- **THEN** SHALL enseñarse en la tarjeta destino marcado pendiente
  de aplicar hasta su próximo reinicio

### Requirement: Borrado resuelto contra el grafo

El plan y la ejecución del borrado SHALL resolverse contra
la instantánea del modelo reconstruida: la tarjeta por su
identidad, el servicio y el recurso por su archivo, quién
usa cada recurso por el grafo de referencias —incluidas las
de nombre crudo y las de la tarjeta propia— y el objeto real
por el nombre o id que el modelo resolvió, nunca por un
nombre libre del cliente. Ejecutar SHALL exigir la misma
membresía y las mismas huellas enseñadas en el plan; si el
grafo cambió desde el plan, NO SHALL ejecutarse nada. Tras
borrar, la instantánea siguiente SHALL reflejar lo borrado y
lo conservado: los recursos de una tarjeta borrada siguen
visibles con su ficha, y un objeto real conservado sin
archivo pasa a externo sin Quadlet.

#### Scenario: Tarjeta borrada conserva sus recursos visibles

- **WHEN** se borra una tarjeta que referenciaba una red
  compartida con otra
- **THEN** la instantánea siguiente SHALL enseñar la red con
  su ficha, usada ya solo por la otra tarjeta

#### Scenario: Grafo cambiado desde el plan bloquea

- **WHEN** entre el plan y la ejecución un servicio entra en
  la tarjeta o un recurso gana una referencia
- **THEN** ejecutar SHALL bloquearse sin tocar nada y decir
  qué cambió

### Requirement: Down resuelto contra el grafo

Down SHALL resolverse contra el modelo reconstruido en dos
llamadas: un plan exacto que lista servicios que se paran,
redes que se retiran, redes respetadas con su motivo y con
quién se comparten, y volúmenes, imágenes y archivos
conservados; y una ejecución que devuelve las listas
confirmadas y bloquea sin ejecutar si la membresía cambió
desde el plan. La ejecución SHALL parar primero los
contenedores con resultado por servicio y retirar después,
solo con todos parados y sin forzado, las redes declaradas
que ninguna otra tarjeta usa. Las redes compartidas, externas
sin archivo y de sistema o por defecto SHALL respetarse y
listarse con su motivo. Down SHALL NOT borrar volúmenes,
imágenes ni archivos Quadlet, y la red retirada SHALL poder
volver al arrancar la tarjeta porque su archivo no se toca.

#### Scenario: Down con red propia

- **WHEN** se confirma el Down de una tarjeta cuya red solo
  usa ella
- **THEN** los contenedores paran, la red real se retira y
  volúmenes, imágenes y archivos quedan conservados y
  listados como tales

#### Scenario: Red compartida respetada

- **WHEN** la red de la tarjeta la usa también otra tarjeta
- **THEN** el plan y el resultado la listan como respetada
  diciendo con quién se comparte, y no se retira

#### Scenario: Servicio que no para

- **WHEN** un servicio de la tarjeta no para
- **THEN** ninguna red se retira y el parcial lista qué quedó
  vivo y qué no se retiró por ello

#### Scenario: Podman se niega a retirar la red

- **WHEN** algo ajeno retiene la red y Podman se niega a
  retirarla
- **THEN** el resultado lo dice por capas con el motivo, sin
  forzar, y lo ya parado queda dicho como parado

#### Scenario: Grafo cambiado desde el plan

- **WHEN** la membresía de la tarjeta cambió entre el plan y
  la ejecución confirmada
- **THEN** la ejecución bloquea sin tocar nada y dice qué
  cambió

### Requirement: Build resuelto contra el grafo

Build SHALL resolverse contra el modelo reconstruido en dos
llamadas: un plan ligero que lista los `.build` referenciados
por la tarjeta deduplicados, si son compartidos y con qué
otras tarjetas, las tarjetas afectadas y los servicios que
usarán la imagen nueva en su próximo reinicio; y una ejecución
que devuelve la lista confirmada y bloquea sin ejecutar si la
membresía cambió desde el plan. La ejecución SHALL reiniciar
la unidad de cada `.build` por D-Bus en secuencia como trabajo
de acción, con resultado por elemento, y un build fallido
SHALL NOT detener los demás. Build SHALL NOT reiniciar ningún
contenedor ni aplicar la imagen nueva a lo que corre: aplicar
es Update o Restart. La ficha de un `.build` SHALL seguir la
misma vía con un solo elemento y el mismo aviso de compartido.
Una tarjeta sin `.build` referenciado SHALL decirlo con el
motivo y no ser ejecutable.

#### Scenario: Build de tarjeta

- **WHEN** se confirma el Build de una tarjeta con un `.build`
  referenciado por dos servicios
- **THEN** el `.build` se construye una sola vez, su salida se
  lee en el flujo de la tarjeta y ningún contenedor se
  reinicia

#### Scenario: Build compartido

- **WHEN** el `.build` lo referencia también otra tarjeta
- **THEN** el plan avisa antes de las tarjetas afectadas y la
  salida se publica en el flujo de cada una

#### Scenario: Sin build referenciado

- **WHEN** la tarjeta no referencia ningún `.build`
- **THEN** el plan lo dice con el motivo y no es ejecutable

#### Scenario: Build que falla

- **WHEN** una construcción falla y hay otra en el mismo
  trabajo
- **THEN** el elemento fallido se dice con su unidad y su
  salida a la vista, y el otro resultado se enseña igualmente

#### Scenario: Grafo cambiado desde el plan

- **WHEN** la membresía de builds cambió entre el plan y la
  ejecución confirmada
- **THEN** la ejecución bloquea sin construir nada y dice qué
  cambió

### Requirement: Update resuelto contra el grafo

Update SHALL resolverse contra el modelo reconstruido en
dos llamadas: un plan que lista por servicio su imagen
declarada y su vía —registro, `.image`, `.build` o local
sin registro—, si corre y el identificador resuelto actual
si se conoce, con las fuentes compartidas deduplicadas y
las tarjetas afectadas listadas; y una ejecución que
devuelve las listas confirmadas y bloquea sin ejecutar si
la membresía cambió desde el plan. La ejecución SHALL
descargar y construir primero en secuencia —registro por
la API de Podman, `.image` y `.build` reiniciando su unidad
por D-Bus— y reiniciar después solo los servicios que
corrían y cuyo identificador resuelto cambió frente al que
usa su contenedor, como trabajo de acción con resultado
por servicio. Si nada cambió, nada SHALL reiniciarse; una
tarjeta parada SHALL quedarse parada; un pull o build
fallido SHALL nombrar el servicio, SHALL NOT reiniciar ese
contenedor y SHALL NOT detener el resto. Un servicio de
registro con `AuthFile=` SHALL entrar bloqueado con el
motivo y la salida de declarar un `.image`, porque el pull
por API no hereda esa credencial. Digest no comprobable
SHALL NOT reiniciar y SHALL decirse como tal. La imagen
vieja SHALL quedar en disco como huérfana para la limpieza.
La ficha de un `.image` SHALL descargar por la misma vía
sin reiniciar servicios.

#### Scenario: Cambiado que corría se reinicia

- **WHEN** se confirma el Update de una tarjeta cuyo
  servicio en marcha recibe una imagen con identificador
  distinto
- **THEN** la fuente se ejecuta una vez, el servicio se
  reinicia y el resultado lo dice actualizado y reiniciado

#### Scenario: Sin cambio nada se reinicia

- **WHEN** el identificador resuelto tras descargar es el
  que ya usa el contenedor
- **THEN** ningún contenedor se reinicia y el resultado dice
  sin cambio

#### Scenario: Parada descargada sin levantarse

- **WHEN** la tarjeta está parada y su imagen cambia al
  descargar
- **THEN** la tarjeta se queda parada y el resultado dice
  descargado sin reiniciar por estar parado

#### Scenario: Pull fallido no detiene el resto

- **WHEN** un pull falla y hay otro servicio en el mismo
  trabajo
- **THEN** el servicio fallido se nombra sin reiniciarse y
  el otro resultado se enseña igualmente

#### Scenario: Fuente compartida una sola vez

- **WHEN** un `.image` o `.build` lo usan servicios de
  varias tarjetas
- **THEN** se ejecuta una vez por trabajo, el plan avisa de
  las afectadas y su fallo se atribuye a cada servicio que
  dependía de él

#### Scenario: AuthFile bloqueado con salida

- **WHEN** un servicio de registro declara `AuthFile=`
- **THEN** el plan lo bloquea diciendo que el pull por API
  no hereda la credencial y que la salida es declarar un
  `.image`

#### Scenario: No comprobable no reinicia

- **WHEN** el identificador no se puede comprobar antes o
  después
- **THEN** el servicio en marcha no se reinicia y el
  resultado lo dice no comprobable, sin fingir sin cambio

#### Scenario: Grafo cambiado desde el plan

- **WHEN** la membresía de servicios o fuentes cambió entre
  el plan y la ejecución confirmada
- **THEN** la ejecución bloquea sin descargar nada y dice
  qué cambió

### Requirement: Política de autoactualización en el modelo
El servicio SHALL llevar política declarada normalizada, efectiva desde la etiqueta del contenedor con alias histórico, marca pendiente y avisos; la tarjeta SHALL resumirla sin mentir, mezclada dicha mezclada y con conteo de pendientes. El valor crudo histórico SHALL conservarse.

#### Scenario: Alias histórico
- **WHEN** el contenedor lleva la etiqueta efectiva con valor `image`
- **THEN** la efectiva SHALL leerse como `registry`

### Requirement: Aviso real de política sin temporizador
Una política declarada activa SHALL avisar según el estado real del temporizador nativo: con temporizador activo NO SHALL avisarse; parado SHALL decirse que la etiqueta no se aplicará sola; ausente, degradado o bus caído SHALL decirse sin inventar estado, con la salida de la página de actualizaciones.

#### Scenario: Política activa con temporizador activo
- **WHEN** un servicio declara política activa y el temporizador corre
- **THEN** NO SHALL llevar aviso de temporizador

### Requirement: Marca de actualización disponible que caduca
Servicio y tarjeta SHALL enseñar marca de actualización disponible solo con resultado anotado vigente: misma imagen declarada y ni imagen del contenedor ni resuelta cambiadas desde la comprobación. Comprobar al día, actualizar o cambiar la imagen declarada SHALL hacer caducar la marca sin enseñar disponible viejo.

#### Scenario: Actualizado tras la marca
- **WHEN** la imagen del contenedor cambia después de comprobar disponible
- **THEN** la marca SHALL desaparecer hasta la siguiente comprobación

### Requirement: Marca caduca al actualizar desde la lista
Actualizar un servicio desde la lista SHALL hacer caducar su marca de disponible al cambiar la imagen del contenedor o la resuelta, y la lista SHALL enseñar imagen anterior guardada cuando el estado la tenga, sin ofrecer vuelta atrás en este paso.

#### Scenario: Actualizado desde la lista
- **WHEN** un servicio disponible se actualiza y se reinicia con la imagen nueva
- **THEN** su marca SHALL desaparecer hasta la siguiente comprobación

### Requirement: Marca revertida y estado de vuelta atrás
El modelo SHALL marcar el servicio revertido con bloqueo vigente y agregar los revertidos en su tarjeta, sin marcar disponible la candidata bloqueada. Cada servicio SHALL llevar su estado de vuelta atrás —disponible, revertida, anterior ausente, caducada, estado ilegible o Podman sin responder— con el motivo en llano y la candidata nombrada, derivado del estado, el plazo y el inventario de la misma foto.

#### Scenario: Anterior ausente en la ficha
- **WHEN** la imagen anterior anotada ya no está en disco
- **THEN** el servicio SHALL decir anterior ausente con su motivo y no ofrecer la vuelta

### Requirement: Estado de observación
El modelo SHALL enseñar por servicio su observación —en ventana hasta cuándo, cancelada a mano, cerrada sin señal o revertida automática con su señal— y agregar los observados en su tarjeta, derivado del estado persistente sin pedir inspecciones al construir la foto.

#### Scenario: En ventana en la tarjeta
- **WHEN** un servicio está en observación vigente
- **THEN** su tarjeta y su ficha SHALL decirlo con el fin de la ventana

### Requirement: Identidad propia resuelta en la instantánea

La instantánea SHALL resolver la identidad propia contra
esa foto: declarada, detectada por contenedor propio e
inventario, coincidente, contradictoria protegiendo la
unión de candidatas, o ausente dicha sin adivinar. Los
servicios y tarjetas protegidos SHALL salir de esa
resolución, y la instantánea SHALL enseñar la fuente y el
conflicto si lo hay.

#### Scenario: Detectada en la foto

- **WHEN** el inventario trae el contenedor propio con su
  etiqueta de unidad y un archivo descubierto la genera
- **THEN** ese servicio y su tarjeta SHALL salir protegidos
  y la identidad SHALL decirse detectada

#### Scenario: Ambigua en la foto

- **WHEN** la detección casa con más de un archivo
- **THEN** SHALL protegerse la unión y enseñarse la
  ambigüedad

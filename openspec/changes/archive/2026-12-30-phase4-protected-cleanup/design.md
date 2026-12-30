# Design

## Contexto

Decisiones que mandan, cerradas en el grill y en el
plan de la fase 4: limpieza protegida por referencias
—todo lo que un archivo Quadlet referencia queda fuera
corra o no corra—; solo huérfanos reales por categoría
con lista exacta y espacio recuperable, sin botón
genérico; volúmenes con confirmación reforzada;
externos en solo lectura cuya única salida es esta
página; reautenticación delicada; registro sin
contenido; y las decisiones 10 a 14 del plan
—elegibilidad contra el modelo y ante la duda se
protege, espacio bajo demanda estimado o desconocido
sin recorrer volúmenes, caché como intermedias sin
etiqueta listadas una a una sin prune, ejecución con
plan confirmado, re-resolución, reautenticación
siempre, nombre escrito por volumen y trabajo con
parcial sin forzado, y registro sin contenido—.

El riesgo que más pesa es borrar lo referenciado por
una referencia no vista. Todo el diseño se ordena a
eso: conjunto protegido calculado de la foto entera,
bloqueo entero cuando la foto no es completa,
re-resolución al ejecutar y otra vez al arrancar el
trabajo si esperó en cola, y ningún borrado forzado.

## Decisiones

### Foto única: instantánea e inventario de la misma lectura

La elegibilidad se calcula de una foto para limpieza
que une la instantánea del modelo con el inventario
que la produjo y con los bloqueos que solo se ven en
el descubrimiento. No hay segunda lectura que pueda
contar otra historia entre el modelo y los objetos:
plan, ejecución y arranque del trabajo reconstruyen
cada uno su foto y juzgan contra ella.

El inventario se amplía con campos que los cuatro
listados ya traen, parseados con tolerancia: fecha,
volúmenes y redes usados y marca de infra en cada
contenedor; fecha y tamaño de volumen solo si el
listado lo da; fecha, interna y contenedores de red
si vienen; padre, fecha, tamaño, tamaño virtual,
tamaño compartido, etiquetas, contenedores que la
usan, *dangling* y solo lectura en cada imagen. No se
pide la foto de disco de la API: su tamaño de volumen
es justo el dato que puede exigir recorrer contenido,
y la decisión 11 manda no recorrer volúmenes. Sin
tamaño en el listado ordinario, el volumen enseña
desconocido y no suma como cero.

Alternativa descartada: puerto separado de foto de
limpieza con inspecciones por contenedor. Daría más
detalle por objeto, pero añade superficie, peticiones
por elemento y una carrera entre dos lecturas; los
listados traen montajes y redes, y donde no los traen
utilizables el plan bloquea dicho en vez de adivinar.

### Conjunto protegido y bloqueo entero ante la duda

Protege todo esto, y lo protegido no se lista como
ofrecido:

- Cada objeto que un archivo descubierto referencia,
  por archivo o por nombre crudo: red, volumen e
  imagen de servicio, recurso o build, incluida la
  imagen de inicialización de un `.volume` y la
  fuente de un `Mount=` de volumen o imagen.
- Cada recurso declarado aunque nadie corra, por su
  nombre real esperado, y la imagen declarada de cada
  servicio aunque su contenedor no exista.
- Cada objeto que un contenedor existente usa, corra
  o esté parado, gobernado o externo conservado: su
  imagen, sus volúmenes y sus redes. Si un contenedor
  parado seleccionado usa algo, ese algo no se ofrece
  en el mismo plan; tras borrarlo, una segunda pasada
  lo ofrecerá si queda huérfano. Nada se borra en
  cadena por una lista que no lo enseñó libre.
- El contenedor y la imagen de la propia tarjeta, y
  cualquier contenedor con etiqueta de unidad systemd
  que ningún archivo descubierto reclame: una unidad
  no descubierta puede reclamarlo y ante la duda se
  protege.
- La imagen padre de cualquier imagen existente: se
  ofrece solo cuando ya no tiene hijas, para no
  prometer espacio que Podman no liberará ni provocar
  una negativa evitable. La hija huérfana borrada en
  una pasada deja a la padre ofrecible en la siguiente.
- Las redes de sistema —`podman`, `bridge`, `host`,
  `none` y equivalentes por nombre o driver— nunca
  se ofrecen.

Bloquea el plan entero, dicho con su motivo y sin
ofrecer lista a medias: capa de archivos, systemd o
Podman degradada; archivo no soportado, excluido o
inválido en la raíz, porque puede referenciar lo que
el modelo no resuelve; clave no modelada que puede
referenciar objetos —`PodmanArgs=`, `GlobalArgs=`,
`Rootfs=` y afines capturadas por el parser solo
para este juicio—; referencia rota, ambigua o en
conflicto que nombre un objeto; identidades
duplicadas o vacías en el inventario; y uso
desconocido de algún contenedor existente, cuando el
listado no trae montajes o redes utilizables o no se
conoce su imagen. Sin foto completa no hay lista
exacta que valga.

La referencia por nombre crudo protege desde este
PR: la discrepancia del modelo deja de decir que la
protección frente a limpieza no queda garantizada y
pasa a decir que protege, sin dependencia systemd.

### Categorías, orden e identidad de selección

Orden fijo: contenedores parados, imágenes sin
referencia, caché de construcción, redes y
volúmenes. Cada elemento lleva identidad de selección
estable dentro de su categoría, nombre visible,
identificador de objeto si aplica, estado, imagen,
etiquetas y digests si aplican, fecha de creación si
la API la da, motivo de huérfano en llano, espacio y
si exige nombre escrito.

- Contenedores: solo parados de verdad —`exited`,
  `stopped`, `created`, `configured`—, sin archivo
  que los reclame, sin etiqueta de unidad y sin ser
  infra ni de pod conocido. En marcha, pausado,
  parando, borrándose, muerto o desconocido no se
  ofrece.
- Imágenes: etiquetadas, sin referencia, sin
  contenedor que las use y sin hijas. La vieja que
  Update dejó se enseña con su etiqueta para
  reconocerla.
- Caché: sin etiqueta de repositorio, sin referencia,
  sin contenedor y sin hijas, listadas una a una con
  identificador corto. Sin prune: decide la lista.
- Redes: sin archivo que las mencione, sin contenedor
  que las use y sin ser de sistema.
- Volúmenes: sin archivo que los mencione y sin
  contenedor que los use, con nombre escrito.

Lo protegido se enseña como conteo por categoría en
la confirmación de lo que se respeta, sin casilla y
sin lista que invite a tocarlo.

### Espacio estimado o desconocido, nunca inventado

La foto de tamaños se pide solo al pedir el plan o al
refrescarlo a mano: ningún sondeo y ninguna carga del
panel la paga. Imagen y caché enseñan el tamaño que
la API atribuye, etiquetado estimado porque las capas
compartidas hacen que borrar recupere menos de lo que
el tamaño promete; el total de la categoría suma
estimados y se etiqueta estimado. Volumen enseña su
tamaño solo si el listado lo dio sin recorrerlo; si
no, desconocido y fuera del total, con el conteo de
desconocidos dicho. Red y contenedor parado enseñan
no aplicable, sin cifra inventada.

### API en dos llamadas y trabajo con parcial

`POST /api/v1/cleanup/plan` y `POST /api/v1/cleanup`
nacen en la mitad de mutaciones del router: gate con
lista revalidada, Host, Origin y cabecera CSRF.
Reautenticación reciente en las dos, como Down: el
plan enseña el objetivo y es la antesala de borrar.

El plan contesta categorías, bloqueos y si es
ejecutable. Ejecutar devuelve la selección exacta por
categoría e identidad y, por cada volumen, el nombre
escrito; el servidor comprueba los nombres antes de
crear trabajo y bloquea sin tocar nada si alguno no
casa, si la selección trae duplicados o desconocidos
del plan, o si el plan reconstruido bloquea entero.
Con eso superado contesta `202` con el trabajo.

El trabajo re-resuelve al arrancar si esperó en cola
y juzga cada elemento contra la foto fresca: el que
dejó de ser huérfano queda en error dicho con código
estable y no se borra, sin tumbar el resto; el ya
ausente termina bien diciendo que ya no estaba; la
negativa de Podman queda en error con su motivo
recortado, sin forzar y sin reintento. Así el parcial
se dice parcial por el desenlace del trabajo, no
disfrazado de éxito. Orden de ejecución: el orden de
categorías del plan, y dentro, el orden confirmado.

Serialización: clave global de limpieza y una clave
por tarjeta del modelo, para que no corra a la vez
que acciones de tarjeta que puedan crear o usar
objetos. El trabajo no tiene tarjeta dueña:
`target_type` es `cleanup`, `card_ids` va vacío y su
salida vive en el trabajo, sin fingir una tarjeta ni
mezclarse en un flujo de logs ajeno. Solo se cancela
en cola, como el resto.

Códigos estables nuevos: `cleanup_blocked` y
`cleanup_plan_changed`, en conflicto como los de
Down, Build y Update. Elemento que dejó de ser
huérfano: `cleanup_item_no_longer_orphan`. Negativa
de Podman: `cleanup_refused`. Podman sin responder al
borrar: `podman_unavailable`, como en Down.

### Borrado sin forzado por el puerto existente

El puerto de borrado gana la clase contenedor y el
cliente la retira por la colección de contenedores de
la API compat, sin parámetros: ni forzado ni borrado
de volúmenes colgando. Volumen, red e imagen siguen
como hoy. El borrado por capas y Down no cambian de
contrato.

### Página diferida y externos con salida

Ruta diferida `/limpieza`, como el editor: su código
no entra en la primera carga y no estrena librería,
así que no gana presupuesto de bundle propio. Enlace
desde la cabecera de la pantalla principal y desde la
zona de externos, que pasa a decir que su única
salida es esta página y enlaza a ella, sin botones de
acción en externos.

La página pide el plan al abrir y al refrescar a
mano, sin sondeo. Categorías con lista exacta,
espacio estimado o desconocido, selección por
elemento y ningún botón de limpiar todo. Confirmación
por la instancia de `App` con lo seleccionado, el
total estimado si lo hay, lo que se respeta por
conteo y, por cada volumen, aviso de datos y campo
para escribir su nombre; confirmar se activa solo
con todos los nombres exactos. Reautenticación guiada
con retorno a la página y sin ejecutar sola al
volver: se selecciona y se confirma de nuevo. El
resultado se espera por el canal de trabajos y se
enseña por elemento; al terminar, el plan se refresca
para enseñar lo que queda, sin dar por borrado lo que
el trabajo no confirmó.

### Registro sin contenido

Plan registrado como `cleanup-plan` y cada elemento
como `cleanup` con objetivo categoría e identidad y
resultado estable; la aceptación del trabajo también.
Nunca contenido, nunca el nombre escrito como secreto
—es la identidad del objeto— y nunca salida de
Podman más allá del motivo recortado que el parcial
ya enseña. Etiquetas en llano en últimas acciones y
en el progreso del trabajo. El webhook no gana
eventos de limpieza.

### Frontera con la fase 5

La imagen anterior de una vuelta atrás queda
protegida hasta descartarla o que pase el plazo, pero
ese gobierno nace en la fase 5: aquí la limpieza
protege lo referenciado y lo que un contenedor
existente usa, y el cálculo deja el sitio para que la
fase 5 añada esa protección sin rehacerlo. No se
adelanta nada de auto-update ni de Ajustes.

### Lo que solo se prueba en máquina real

La forma exacta de montajes, redes, padre y tamaños
en el Podman de Lorenzo, la negativa al borrar lo
retenido en su versión y que la limpieza no toca lo
referenciado en su casa quedan en la puerta de
release, dichos en la guía. El parseo tolerante y el
bloqueo ante uso desconocido son la red mientras
tanto: si su API no trae lo esperado, el plan bloquea
dicho en vez de ofrecer a ciegas.

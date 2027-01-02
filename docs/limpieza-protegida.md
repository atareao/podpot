# Limpieza protegida

[English](limpieza-protegida.en.md)

La página de limpieza ofrece solo huérfanos reales, por
categoría y con lista exacta: contenedores parados que
ninguna unidad reclama, imágenes sin referencia, caché de
construcción como imágenes intermedias sin etiqueta una a
una, redes y volúmenes que ningún archivo menciona. Lo
que un Quadlet referencia queda fuera corra o no corra,
también por nombre crudo, y lo que cualquier contenedor
existente usa tampoco se ofrece. La imagen declarada de
un servicio parado y la de inicialización de un volumen
quedan protegidas. No hay botón de limpiar todo ni prune:
cada elemento confirmado es un elemento listado.

## Espacio estimado o desconocido

El plan se pide bajo demanda al abrir la página o al
refrescarla, sin sondeo. La imagen enseña el tamaño que
la API atribuye, etiquetado estimado porque las capas
compartidas hacen que borrarla recupere menos de lo que
su tamaño promete; el total suma estimados y se dice
estimado. El volumen enseña tamaño solo si el listado lo
da sin recorrer su contenido; si no, desconocido, fuera
del total y contado aparte. Podpot no recorre volúmenes
para medirlos ni pide la foto de disco de la API. Red y
contenedor parado: espacio no aplicable, sin cifra
inventada.

## Ante la duda, protege o bloquea

Sin foto completa no hay lista exacta: capa de archivos,
systemd o Podman degradada, archivo no soportado o
inválido, clave que puede referenciar objetos sin
modelar, referencia rota, ambigua o en conflicto,
identidades duplicadas o uso desconocido de un
contenedor existente bloquean el plan entero dicho, sin
lista a medias. Un contenedor parado seleccionado que
usa algo protege ese algo en el mismo plan; tras
borrarlo, una segunda pasada lo ofrecerá si queda
huérfano.

`PodmanArgs=` en un `.container` se juzga argumento a
argumento contra una lista cerrada de permitidos que
limitan o comportan sin nombrar ningún objeto ni ninguna
ruta, con la forma del valor comprobada: interruptores
como `--init`, límites como `--cpus`, comportamiento como
`--stop-timeout` y capacidades conocidas de Linux. Así,
`PodmanArgs=--init --cpus=2` no bloquea. Argumento fuera
de la lista, desconocido, con valor de forma inválida o
con tokenización dudosa bloquea entero nombrando el
argumento: la lista es de permitidos, nunca de bloqueo,
porque el argumento que se escape de una lista de
peligrosos referenciaría un objeto sin que el modelo lo
viera. `--cap-add=SYS_ADMIN` se enseña como aviso sin
bloquear. `PodmanArgs=` fuera de `.container` y
`GlobalArgs=`, `Rootfs=` y `VolumesFrom=` siguen
bloqueando enteros dichos.

## Ejecutar

Plan y ejecución piden reautenticación reciente. Cada
volumen seleccionado exige escribir su nombre exacto,
comprobado en servidor antes de crear trabajo, con aviso
de pérdida de datos. La ejecución re-resuelve contra el
modelo reconstruido y otra vez al arrancar si esperó en
cola: lo que dejó de ser huérfano no se borra y el
parcial lo dice, sin tumbar el resto. Ningún borrado
fuerza: el contenedor parado se retira sin sus
volúmenes, y si Podman se niega porque algo retiene el
objeto, su motivo se enseña por elemento. Ya ausente
termina bien. El trabajo no tiene tarjeta dueña y su
salida vive en el trabajo. El plan y cada elemento
quedan en últimas acciones con categoría, identidad y
resultado, sin contenido ni secretos; el webhook no
gana eventos de limpieza.

Los externos, en solo lectura, salen solo por esta
página. La imagen anterior y la candidata anotadas de
una actualización no se ofrecen mientras el plazo de
vuelta atrás o el bloqueo de revertida vigan; descartar
la vuelta atrás o caducar el plazo las libera —ver
`docs/vuelta-atras-manual.md`—. Con el estado de
actualizaciones ilegible no se ofrecen imágenes ni
caché, dicho, y el resto de categorías sigue.

## Puerta de release

La limpieza no se da por buena en producción hasta
probarla en la máquina de Lorenzo sin tocar lo
referenciado en su casa: forma exacta de montajes,
redes, padre y tamaños en su Podman, negativa al borrar
lo retenido en su versión y ligereza medida allí. La
puerta de release sigue abierta.

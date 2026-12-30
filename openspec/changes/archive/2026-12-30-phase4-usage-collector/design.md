# Design

## Contexto

El inventario ya lee la API compat `/v1.40` por el socket
de usuario con cliente propio por puerto: foto, borrado y
descarga viven separados y cada uno con su doble. El hub
de logs ya probó el patrón de dormir cuando nadie mira,
con suscriptores, gracia y suscriptor lento cerrado. El
modelo ya resuelve qué contenedor pertenece a qué
servicio, tarjeta o externo, y qué capa está degradada.
Este PR cuelga el consumo de esas tres piezas sin un
segundo modelo ni una segunda resolución de referencias.

La forma de la respuesta de estadísticas se verificó
contra la documentación de la API compat antes de fijar
el parseo: `GET /containers/{id}/stats` con `stream` y
`one-shot`, y un objeto con `cpu_stats`, `precpu_stats` y
`memory_stats`. Con `stream=false` y `one-shot=true`
contesta una sola muestra y desconecta, que es la
petición acotada que el plan pide; el flujo continuo por
contenedor queda fuera a propósito.

## Decisiones

### Puerto de medición con contadores crudos

El puerto `MedidorPodman` devuelve contadores crudos
—CPU total del contenedor en nanosegundos, CPU del
sistema, núcleos en línea, memoria en uso y límite— y no
un porcentaje ya calculado. El porcentaje es delta entre
muestras y quien guarda la muestra anterior es el
colector; si el cliente calculara con la muestra previa
que la respuesta trae, la primera cifra dependería de
cuándo muestreó Podman por su cuenta y no del ciclo del
panel. Cuando la respuesta trae `precpu_stats` con
contadores no nulos y el colector no tiene anterior, ese
delta sí se usa: es la excepción que el plan admite y
sale entera a la primera.

Base del porcentaje: delta del contenedor entre delta
del sistema, por núcleos en línea y por cien, así que
100 es un núcleo entero y una tarjeta con varios
servicios puede pasar de 100 sin mentir. Si la API no da
delta del sistema utilizable o no da núcleos —Podman
puede contestar `online_cpus` a cero—, se cae al delta de
reloj entre muestras del colector, que da la misma base
de un núcleo. Sin ninguna de las dos, CPU pendiente, no
cero. La guía lo dice con su base, como pide el riesgo
del plan: una cifra que no se puede explicar no se pinta.

Memoria: uso menos caché inactiva cuando la respuesta la
trae —`inactive_file`, `total_inactive_file` o `cache`
según la versión de cgroups—, que es lo que la cifra de
uso significa en la herramienta de referencia; sin ese
dato, el uso tal cual. El límite viaja si es mayor que
cero; agregado de tarjeta suma límites solo de los
servicios muestreados con límite y el parcial lo dice.

### Colector único con objetivos del modelo

Un solo colector para todo el panel. Cada ciclo
reconstruye la instantánea del modelo —la misma que
enseña el panel— y deriva los objetivos: servicios y
externos contenedor con su identidad del modelo, su
tarjeta si la tiene y si su contenedor corre según
Podman. Reconstruir por ciclo cuesta lo que cuesta una
instantánea; a cambio, membresía, arranque y parada se
ven sin un segundo vigilante y la identidad nunca es el
nombre crudo del contenedor como llave del panel. El
identificador que se mide es el del objeto real que el
modelo resolvió, o su nombre real si no hay identificador.

Solo se mide lo que corre. Parado, fallido o sin
contenedor: punto con hueco en la ventana y ausencia
dicha, sin petición. Capa Podman degradada: instantánea
de consumo degradada con el motivo del modelo, sin
cifras y sin peticiones de medición; las identidades se
enseñan degradadas, no ausentes, porque no se sabe si
corren. Un contenedor que corre pero cuya medición falla
queda degradado por elemento y hace parcial su tarjeta,
sin tumbar el ciclo de los demás.

### Dormir, gracia y ventana

El colector nace dormido: sin suscriptores no hay tarea
ni peticiones, comprobable contando llamadas al doble.
El primer suscriptor despierta la tarea y el primer ciclo
es inmediato, sin esperar el intervalo. Sin suscriptores
durante 15 segundos —la gracia de dockrs— la tarea se
apaga y suelta ventana, contadores previos y última
instantánea: al volver no hay gráfica vieja que enseñar
como actual y la primera CPU vuelve a estar pendiente si
la respuesta no trae previa. Si un suscriptor vuelve
dentro de la gracia, la ventana sigue viva y el ciclo se
adelanta a su llegada.

Cada ciclo publica la instantánea entera de consumo
—última muestra e historia de 60 puntos por servicio,
externo y tarjeta— por un canal acotado. Publicar entero
hace idempotente el duplicado de suscribirse entre
guardar y enviar, y el panel del PR 2 reemplaza sin
reconciliar deltas. Suscriptor lento que pierde eventos:
el flujo se cierra y el cliente reconecta a instantánea
fresca, como en el hub de logs, en vez de enseñar
muestras viejas en cola como si fueran de ahora.

### Agregación y parciales

La tarjeta suma CPU y memoria solo de sus servicios en
marcha con muestra; los recursos compartidos no suman.
El agregado lleva conteos —en marcha, con muestra y con
CPU— y marca parcial cuando falta alguno de los que
corren, incluida la primera muestra sin CPU. Sin
servicios en marcha no hay cifra de tarjeta: ausencia,
no cero. La historia de la tarjeta guarda el agregado de
cada ciclo con su marca de parcial, para que la gráfica
del PR 2 enseñe el hueco y el parcial sin recalcular
nada en el cliente. Externo en marcha: su cifra
individual, sin agregación global que nadie pidió.

### Canal y cerradura

`GET /api/v1/usage/stream` nace en la mitad de canales,
tras el gate y con la guarda de Origin de SSE, evento
`usage` con la envoltura de la casa, latido y `retry`
como los demás canales. El apagado ordenado cierra el
flujo y la tarea del colector. Ninguna muestra va al
registro de acciones: medir no es una acción de nadie.
Los errores de medición no publican la ruta del socket ni
el mensaje crudo de Podman al cliente; el motivo que
viaja es llano y de la casa.

## Huecos resueltos con criterio

- Ruta y evento en inglés como el resto de canales:
  `/api/v1/usage/stream` y evento `usage`.
- Plazo de medición de 1,5 segundos y cuerpo máximo de
  1 MiB: una muestra es un objeto corto y el ciclo es de
  2 segundos; un Podman que no contesta en ese plazo es
  un contenedor sin muestra ese ciclo, no un colector
  colgado.
- Concurrencia de cuatro con semáforo, la del plan; el
  ciclo espera a todas las mediciones y el siguiente
  ciclo se programa desde el fin del anterior más el
  intervalo, sin solapar ciclos aunque una medición se
  acerque al plazo.
- La identidad que desaparece del modelo sale de la
  ventana en el ciclo siguiente; su contador previo
  también, así que si vuelve, su primera CPU está
  pendiente salvo previa en la respuesta.
- Contenedor pausado no se mide: en marcha es `running`
  y lo demás es ausencia dicha con su estado.
- La instantánea lleva intervalo y tamaño de ventana
  declarados, para que el panel no suponga el contrato.

## Riesgos dichos

- Reconstruir el modelo cada 2 segundos con el panel
  abierto cuesta inventario y descubrimiento por ciclo.
  Es el precio de no tener un segundo vigilante; si en la
  máquina de Lorenzo duele, se mide y se decide con la
  cifra —objetivos cacheados entre avisos del modelo—
  antes de seguir, no se disimula.
- El porcentaje de CPU depende de la base y de cgroups;
  el contraste contra su Podman real va a la puerta de
  release, con la ligereza medida mirando y el colector
  despierto.
- La forma exacta de estadísticas puede variar entre
  versiones con suelo Podman 5.2: el parseo tolera campos
  ausentes y lo que no se puede leer degrada ese
  contenedor, no el ciclo entero.

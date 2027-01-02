# Build separado

[English](build-separado.en.md)

Build construye las imágenes de los `.build` referenciados por
una tarjeta, como en dockrs, y no reinicia ningún contenedor.
La imagen nueva espera a su próximo reinicio: quien quiera
aplicarla usa Update o Restart si ya sabe que cambió; ver
[`update-manual.md`](update-manual.md). La ficha de un `.build`
construye por la misma vía, con un solo elemento.

## Plan y confirmación

- El botón **Build** vive en la tarjeta y en su ficha. Sin
  `.build` referenciado aparece desactivado con el motivo
  escrito junto a él: no hay imagen que construir.
- Al abrirlo se pide el plan ligero al servidor y se enseña
  tal cual antes de actuar: `.build` a construir
  deduplicados —dos servicios que comparten el mismo lo
  construyen una sola vez—, su unidad, la imagen resultante
  si se conoce, si es compartido y con qué otras tarjetas, y
  los servicios que usarán la imagen nueva en su próximo
  reinicio.
- Ejecutar devuelve la lista confirmada y el servidor vuelve
  a resolver contra el modelo: si la membresía cambió desde
  el plan, bloquea con `409 build_plan_changed` sin construir
  nada y dice qué cambió. Se pide el plan de nuevo y se
  confirma la lista nueva.
- Un `.build` inválido, con conflicto de nombre, con la capa
  de systemd caída o con la unidad no cargada bloquea el plan
  entero con su motivo, y una referencia rota o ambigua en un
  servicio de la tarjeta también: la lista no sería fiable.
  Ejecutar un plan bloqueado contesta `409 build_blocked`.
- Sin reautenticación: construir no retira ni reinicia nada
  que corra. La tarjeta propia de podpot sí puede construir,
  con el aviso de que la imagen nueva afectará a podpot en su
  próximo reinicio.

## Qué referencia entra

Entra todo `.build` que el modelo resuelve como recurso
referenciado por la tarjeta: por archivo, con
`Image=app.build`, y por nombre de imagen que casa con su
`ImageTag=`. Es la misma resolución que alimenta los recursos
de la tarjeta, sin una segunda verdad.

## Ejecución como trabajo

Build nace como trabajo de acción: cada `.build` reinicia su
unidad por D-Bus en secuencia —reiniciar cubre la unidad
parada o terminada, y arrancar una ya activa no reconstruiría
nada— con resultado por elemento. Un build fallido se dice
con su unidad y su salida a la vista, y no detiene los demás;
el desenlace dice el parcial.

El plazo de espera de cada construcción es de 60 minutos, no
los 60 segundos ordinarios del job. Si vence, el elemento
termina en error avisando de que la construcción puede seguir
en systemd y de que su salida se lee en el flujo: ni fallo
fingido ni éxito fingido. El `TimeoutStartSec` de la propia
unidad manda sobre ese plazo.

La unidad del `.build` referenciado entra en el lector del
hub de logs de la tarjeta, así que la salida del journal de
la construcción se lee en el mismo flujo, mezclada con la
salida de la acción. Si el `.build` es compartido, la salida
se publica en el flujo de cada tarjeta afectada y el trabajo
se sigue desde todas ellas. Con filtro por un servicio
concreto, las líneas del build quedan fuera salvo las de
acción, que se quedan visibles.

Cada elemento se registra en el journal con usuario, tarjeta,
acción y resultado, sin contenido ni secretos. La línea final
del trabajo dice que ningún contenedor se reinició y que
aplicar la imagen nueva es Update o Restart. Construir no
toca archivos: no crea ni limpia marcas de cambio pendiente.

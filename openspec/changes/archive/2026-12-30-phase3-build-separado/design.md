# Design

## Contexto

La fase 3 deja Build como PR 4: construir las imágenes de los
`.build` referenciados por la tarjeta, sin reiniciar ningún
contenedor, con aviso de compartido y motivo de desactivado.
Update —PR 5— reutilizará esta vía. El molde es el del Down:
plan y ejecución en dos llamadas, listas confirmadas que
vuelven, preflight entero y trabajo de acción con resultado
por elemento. La ficha del `.build` sigue la misma vía con un
solo elemento.

## Decisiones

### Plan ligero, no plan exacto de retirada

- El plan lista los `.build` a construir deduplicados —la
  membresía sale de `resource_ids` de la tarjeta filtrada por
  tipo `build`, ya deduplicada por el modelo—, su unidad, la
  imagen resultante si el modelo la conoce, si es compartido
  y con qué otras tarjetas, las tarjetas afectadas y los
  servicios que usarán la imagen nueva en su próximo
  reinicio. No lista conservados: construir no retira nada.
- Ejecutar devuelve solo la lista de archivos `.build`
  confirmados; el servidor re-resuelve y compara entera. Si
  cambió, `409 build_plan_changed` diciendo qué entró o
  salió, sin construir nada.
- Sin `.build` referenciado, el botón nace desactivado con el
  motivo en tarjeta y ficha, derivado del modelo en el
  panel; el plan, si se pide igualmente, lo dice con bloqueo
  `no_builds` y no es ejecutable. Ejecutar un plan bloqueado
  contesta `409 build_blocked`, en el molde del Down.

### Qué referencia entra

- Entra todo `.build` que el modelo resuelve como recurso
  referenciado por la tarjeta: por archivo `Image=app.build`
  y por nombre de imagen que casa con su `ImageTag=`. Es la
  misma resolución que alimenta `resource_ids`, así que el
  plan no inventa una segunda verdad.
- Una referencia rota, ambigua o no soportada en un servicio
  de la tarjeta bloquea el plan entero: la lista de builds no
  sería fiable y construir a medias en silencio sería peor.
  El bloqueo nombra el servicio y el código del modelo.
- Un `.build` inválido, con conflicto de nombre, con la capa
  de systemd caída o con la unidad no cargada o de otra
  procedencia bloquea por preflight entero, con los mismos
  códigos que el resto de acciones sobre el grafo.

### Reiniciar la unidad, con plazo largo

- Construir es `RestartUnit` sobre la unidad del `.build`:
  arranca si está parada o terminada y reconstruye si ya
  corrió. `StartUnit` sobre una unidad activa saliente no
  reconstruiría nada y fingiría éxito.
- El plazo de espera del job ordinario es de 60 segundos,
  corto para construir. El puerto de systemd gana una acción
  con plazo explícito y Build espera hasta 60 minutos por
  unidad. Si el plazo vence, el elemento termina en error
  diciendo que la construcción puede seguir en systemd y que
  su salida se lee en el flujo: ni fallo fingido ni éxito
  fingido. La unidad puede además tener su propio
  `TimeoutStartSec`, que manda sobre este plazo.
- La secuencia no se detiene en el fallo de un build: cada
  elemento tiene su resultado y el desenlace dice el parcial.

### Salida en el flujo: la unidad entra en el hub

- La salida del journal de la unidad `.build` solo llega al
  flujo de la tarjeta si esa unidad es miembro del hub. La
  membresía de una tarjeta pasa a ser sus servicios más los
  `.build` que referencia, con el mismo criterio de
  procedencia que los servicios, y la comparten suscripción,
  acciones ordinarias, Down y Build: una sola lista, para que
  publicar nunca sustituya el hub que un visor abierto lee.
- Consecuencia asumida: la cola inicial de la tarjeta incluye
  las líneas recientes del `.build`, que es justo donde se
  lee la última construcción. Con filtro por un servicio
  concreto, las líneas del build quedan fuera salvo las de
  acción, que se quedan visibles como hasta ahora.
- `.image` no entra todavía: su descarga es de Update, y el
  PR 5 ampliará la membresía con el mismo gesto.

### Claves, destinos y registro

- Claves de exclusión: la entidad de cada `.build` y cada
  tarjeta afectada. Así dos tarjetas que comparten un build
  no lo construyen dos veces a la vez, y ninguna acción sobre
  una tarjeta afectada se cruza con su construcción.
- La salida se publica en el hub de cada tarjeta afectada,
  no solo en la que pidió construir. En la ficha de un
  `.build` sin uso, no hay tarjeta destino: la salida queda
  en el propio trabajo.
- Registro en el journal por elemento con usuario, tarjeta,
  acción `build`, archivo y resultado, sin contenido ni
  secretos. La línea final del trabajo dice que no se
  reinició ningún contenedor y que aplicar es Update o
  Restart.

### Propia, reautenticación y ficha

- La tarjeta propia protegida puede construir: Build no es
  Stop, Down ni borrar. El plan lleva un aviso escrito de
  que la imagen nueva afectará a podpot en su próximo
  reinicio y de que construir no lo reinicia.
- Sin reautenticación, ni en el plan ni en la ejecución: la
  decisión del plan de fase la reserva a Down siempre y al
  Update de la propia si va a reiniciarla.
- La acción de construir vive en la ficha del `.build` y en
  su fila de la lista de recursos, porque ambas comparten
  las acciones de entidad; el diálogo es el mismo y el aviso
  de compartido sale del plan, no de un Popconfirm genérico.
- La marca de cambio pendiente y el aviso de imagen nueva
  conviven sin confundirse: construir no toca archivos ni
  aplica nada, así que no crea ni limpia marcas pendientes.

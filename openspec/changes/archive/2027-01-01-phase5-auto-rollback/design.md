# Design

## Decisiones

- La observación vive en la anotación de imagen anterior del estado persistente: estado, inicio, fin, señal, mensaje, contenedor e imagen candidata observados y contador de reinicios base. Sobrevive a reiniciar podpot dentro de la ventana; al volver se retoma o se cierra caducada dicha.
- Se arma solo cuando una actualización de podpot reinicia un servicio que corría y cuya imagen cambió —o el reinicio falló con la candidata ya descargada—: descargar sin aplicar y lo parado no abren ventana, porque el contenedor nuevo aún no arrancó.
- La ventana manda desde Ajustes al armar; cambiarla no reescribe ventanas abiertas, igual que el plazo no reescribe bloqueos puestos.
- Inspección acotada por puerto separado: solo el contenedor observado, con contador de reinicios, salud, periodo de arranque declarado y hora de arranque. Sin healthcheck o sin periodo legible, *unhealthy* no se inventa; se espera a que el periodo declarado pase desde el arranque del contenedor.
- Bucle es contador de reinicios que crece dos o más desde la base tomada al armar, dentro de la ventana. Unidad fallida es señal inmediata. Activo y en marcha al cerrar es éxito; sin señal no hay vuelta.
- Parar o reiniciar a mano desde el panel —tarjeta, ficha o Down— cancela la observación antes de accionar y lo registra; la vuelta manual también la cierra, y la automática no duplica si la manual o el descarte llegaron antes: al ejecutar se re-resuelve y una anotación ya revertida o sin observación vigente bloquea dicho.
- La vigilancia duerme sin observaciones: se despierta con avisos del vigilante systemd, con el armado de una observación y con un temporizador hasta el próximo cierre o la próxima lectura acotada solo mientras haya ventana abierta. Fuera de ventana, coste cero de sondeo.
- Temporizador nativo: si una anotación vigente conoce la anterior y el contenedor pasa a otra imagen con política efectiva activa, se arma observación con origen nativo y candidata nueva. Sin anterior anotada no se arma ni se inventa: la ficha ya dice que no hay anterior guardada. Con podpot caído no se finge control: al volver, una ventana vencida se cierra dicha y la primera línea fue la vuelta nativa de Podman.
- Al volver se reutiliza la resolución y el trabajo del PR 6 con actor podpot y sin reautenticación —no hay persona—: compartidos incluidos y bloqueo si alguno no entra, dicho en registro y ficha en vez de reetiquetar a medias.
- Webhook `update_rolled_back` con claves exactas: tarjeta, servicio, unidad, señal, imagen declarada, digest de la candidata si se conoce y hora. Sin logs, contenido, secretos ni la URL. Una vez por vuelta, con el mismo plazo y un reintento.

## Riesgos

- El contador de reinicios y la salud salen de la API compat; su forma real se verifica contra el Podman de Lorenzo en la puerta de release.
- Detectar el nativo depende de ver el cambio de imagen en un aviso; si podpot estaba caído, no se promete lo no visto.
- Reetiquetar toca el almacén compartido, como en el PR 6; compartida que no entra bloquea la vuelta automática entera y se dice.

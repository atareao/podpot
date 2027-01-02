# Vuelta atrás automática

[English](vuelta-atras-automatica.en.md)

Estado: hecho en el PR 7 de la fase 5, fusionado en el
#118, con la fase 5 cerrada en `development` al
fusionar su cierre. La puerta de release sigue abierta sin
excepción: nada de esto autoriza fusionar a `main` ni
publicar release hasta probar el ejemplo en la máquina de
Lorenzo —vuelta automática contra su Podman real, forma
real del contador de reinicios, la salud y el periodo de
arranque en su API compat, detección del temporizador
nativo, webhook de vuelta contra su receptor real y
ligereza medida con vigilancia en ventana— y obtener su
aprobación expresa.

Si la imagen nueva rompe el servicio dentro de la ventana,
podpot vuelve atrás solo y avisa. La ventana manda desde
Ajustes: 10 minutos por defecto, entre 1 y 60, desde que
el contenedor nuevo arranca. Cambiarla no reescribe
ventanas abiertas.

## Cuándo se arma la observación

- Actualizaciones lanzadas por podpot —Update de tarjeta,
  actualización global y ficha que aplica reiniciando—:
  se arma cuando el servicio que corría se reinicia con
  imagen cambiada, o cuando ese reinicio falla con la
  candidata ya descargada. Descargar sin aplicar y lo
  parado no abren ventana: el contenedor nuevo aún no
  arrancó.
- Temporizador nativo, en lo observable: si podpot
  conocía la imagen anterior y el contenedor pasa a otra
  imagen con política efectiva activa, se arma con origen
  nativo y la que corría rota a anterior. Sin anterior
  guardada no se arma ni se inventa, y la ficha lo dice.
- La observación vive en el estado persistente y
  sobrevive a reiniciar podpot dentro de la ventana; al
  volver se retoma, y vencida se cierra dicha. Con podpot
  caído no se finge control.

## Qué es fallo

- La unidad pasa a fallida.
- El contenedor sale y systemd lo reinicia dos o más
  veces dentro de la ventana, por contador de reinicios
  desde la base tomada al armar.
- El healthcheck pasa a *unhealthy* tras su periodo de
  arranque declarado.

Sin señal no hay vuelta: un servicio lento sin
healthcheck y sin notificación de listo no se declara
roto por tardar. Activo al cerrar la ventana es éxito, y
la ventana se cierra dicha sin señal. La vuelta atrás
manual sigue disponible durante el plazo.

Parar o reiniciar a mano durante la ventana —tarjeta,
ficha o Down— cancela la observación antes de accionar,
dicho en la ficha y en el registro. La vuelta manual y
el descarte también la cierran: la automática re-resuelve
al ejecutar y no duplica si llegaron antes.

## Vigilancia acotada

La vigilancia duerme sin ventana: la despiertan los
avisos del vigilante systemd, el armado de una
observación y un temporizador hasta el próximo cierre o
la próxima lectura acotada solo mientras hay ventana
abierta. Las lecturas son solo de los contenedores
observados, por un puerto de inspección separado: sin
sondeo de todo el modelo ni colector despierto. Fuera de
ventana, coste cero de sondeo.

## Al volver

El mismo mecanismo de la vuelta manual, sin un segundo
que pueda divergir: reetiquetar la anterior sin tocar el
Quadlet, reiniciar lo que corría, marca de revertida con
bloqueo de la candidata durante el plazo y compartidos
incluidos o bloqueo entero dicho. Sin reautenticación
—no hay persona— y con actor *podpot* en trabajo y
registro. Si el plan bloquea al ejecutar, la observación
se cierra bloqueada con el motivo en la ficha y en el
registro, sin reetiquetar a medias.

El webhook avisa de la vuelta una vez por servicio
revertido, evento `update_rolled_back`, con claves
exactas: tarjeta, servicio, unidad, señal, imagen
declarada, digest de la candidata si se conoce y hora.
Sin logs, contenido, secretos ni la URL. Mismo plazo y
un reintento que el resto de eventos.

El resumen del trabajo de actualización dice la
observación abierta: el éxito no se cierra hasta que la
ventana pase sin señal. La tarjeta enseña la marca *En
observación* y la ficha el estado completo: en ventana
hasta cuándo, cancelada a mano o revertida automática
con su señal.

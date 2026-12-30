# Terminal en backend

La terminal entra solo dentro del contenedor de un
servicio en marcha, con la shell que el contenedor tenga
y el usuario que ya usa. Nada de terminal en el
anfitrión, nada en externos y nada en la tarjeta propia:
esa shell correría junto al socket, el bus y los
secretos. Este documento describe el backend hecho en el
PR 3 de la fase 4; el botón y la vista con xterm.js
diferido son el PR 4 y todavía no existen en el panel.

## La ruta y sus guardas

`GET /api/v1/model/entities/{file}/terminal/stream` es
un WebSocket tras la cerradura: gate con lista
revalidada, Host permitido, Origin juzgado y
reautenticación reciente —última autenticación hace
15 minutos como mucho— comprobada antes de aceptar el
upgrade y antes de crear exec alguno. Sin sesión en
loopback la guarda de reautenticación pasa, como en el
resto de acciones delicadas. Sin token en la URL: la
sesión viaja en su cookie como en el resto de canales.

La identidad es el archivo de servicio resuelta contra
el modelo, sin fallback al nombre crudo del contenedor.
Manda el contenedor real: archivo válido, sin bloqueo
por discrepancia, presente y en marcha. La unidad puede
estar inactiva si el contenedor corre; la realidad
manda.

La sesión se abre entera —sondas de shell y exec
arrancado— antes de aceptar el upgrade. Los rechazos
anteriores contestan en la envoltura habitual con
código estable, sin abrir flujo ni crear sesión:

- `404 unit_not_found`: desconocido o no servicio.
- `403 protected_unit`: la tarjeta propia.
- `403 reauth_required`: autenticación demasiado vieja.
- `409 terminal_container_not_running`: parado, fallido,
  pausado, sin contenedor o identidad no fiable.
- `409 terminal_session_already_open`: ese servicio ya
  tiene terminal.
- `409 terminal_session_limit`: ya hay cuatro abiertas.
- `422 terminal_no_shell`: ninguna shell de la lista.
- `503 terminal_unavailable`: Podman no contesta o su
  capa está degradada.

Ningún rechazo lleva la ruta del socket, credenciales
ni contenido.

## La shell

Se busca en orden fijo `/bin/bash`, `/bin/sh`,
`/bin/ash`, probando cada candidata con un exec corto
sin tty antes de abrir. Si ninguna existe se dice y no
se inventa una. La sesión corre sin usuario declarado
en el exec —el que el contenedor ya usa, sin elevar a
root por defecto—, sin privilegios y con entorno mínimo
de solo `TERM=xterm-256color`. Nada de heredar variables
de podpot ni pasar secretos.

## Protocolo de mensajes

El tamaño inicial viaja en la query —`cols` y `rows`,
defecto 80 por 24, cotas 2 a 500 columnas y 1 a 300
filas; fuera de cota, `400`— y el redimensionado lo
corrige después.

- Cliente a servidor, binario: entrada de la tty tal
  cual, con tope de 64 KiB por mensaje.
- Cliente a servidor, texto JSON: solo control de
  redimensionado, con columnas y filas dentro de cota.
  Control ilegible, desconocido o fuera de cota se
  ignora sin matar la sesión.
- Servidor a cliente, binario: salida de la tty en
  trozos de hasta 32 KiB, sin retener nada más allá del
  puente.
- Servidor a cliente, texto JSON: `ready` con la shell
  elegida al abrir y `closed` con motivo y explicación
  antes de un cierre iniciado por el servidor
  —`shell_exited`, `container_stopped` o `error`—.

## Límites y muerte de la sesión

Una sesión por servicio y cuatro en total, con el hueco
reservado antes de crear el exec y liberado también
cuando la apertura falla o el upgrade no se completa.
No hay límite de inactividad inventado.

La sesión muere al cerrar el WebSocket: cerrar la
pestaña cierra el flujo secuestrado —fin de entrada y
colgar para la shell— y retira la sesión exec con
forzado por la superficie libpod de la API, que es la
única vía de matar un exec por API. Si el contenedor se
para a mitad, el cierre se dice con motivo
`container_stopped` y no se reconecta solo a la
instancia nueva: abrir otra terminal es decisión de
quien mira, con su reautenticación si toca.

## Registro sin tecleo

La apertura y los rechazos por sin shell, contenedor
parado, propia y límites quedan en el registro de
acciones con actor, archivo de servicio y resultado, y
se enseñan en últimas acciones con la etiqueta
*Terminal*. Nunca lo tecleado, la salida, la shell
elegida ni el tamaño: qué servicio, no qué se hizo
dentro. El cierre no se registra; la apertura ya dice
quién entró y cuándo.

## Lo que falta por probar en máquina real

Esto forma parte de la puerta de release, que sigue
abierta: el exec con hijack por la API compat contra el
Podman real de Lorenzo —respuesta del arranque
secuestrado, tamaño inicial y retirada con forzado—,
una shell que ignore el colgar al cerrar la pestaña y
la ligereza con sesiones abiertas. Aquí se probó contra
un Podman de mentira sobre socket unix que habla el
protocolo fijado y contra el doble con eco; contra el
Podman de verdad solo se puede probar en su máquina.

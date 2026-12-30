# Design

## Contexto

Decisiones que mandan, cerradas en el grill y en el
plan de la fase 4: terminal solo dentro del contenedor
en marcha, con la shell que tenga y el usuario que ya
usa, nada en el anfitrión y muerte al cerrar la
pestaña; reautenticación si la última fue hace más de
15 minutos y apertura registrada; API REST de Podman
por el socket de usuario sin exponerlo jamás; y las
decisiones 5, 6, 7, 8 y 14 del plan —WebSocket propio
contra exec con gate, Origin y reautenticación antes
de aceptar y sin token en la URL; shell en orden fijo
`/bin/bash`, `/bin/sh`, `/bin/ash`; propia bloqueada
con motivo y externos sin terminal; una sesión por
servicio y cuatro en total, con cierre dicho si el
contenedor se para a mitad; registro sin tecleo,
salida ni contenido—.

El flujo de exec se verificó contra la documentación
y el registro de rutas de Podman v5 antes de fijar el
puente: crear con `POST /v1.40/containers/{id}/exec`
—`AttachStdin`, `AttachStdout`, `AttachStderr`, `Tty`,
`Cmd`, `Env`, `Privileged`, `User`—, arrancar con
`POST /v1.40/exec/{id}/start` —`Detach`, `Tty`— en
sesión interactiva secuestrada, redimensionar con
`POST /v1.40/exec/{id}/resize?h=&w=`, inspeccionar con
`GET /v1.40/exec/{id}/json` y retirar con forzado con
`POST /v1.40/libpod/exec/{id}/remove` —`Force`—, que
mata la sesión si sigue corriendo y existe desde
Podman 4.8, por debajo del suelo cerrado 5.2. La
superficie compat no tiene retirada: la libpod es la
única vía de matar una sesión exec por API.

## Decisiones

### Ruta y protocolo

`GET /api/v1/model/entities/{file}/terminal/stream`
con `cols` y `rows` opcionales en la query —defecto
80 por 24, cotas 2 a 500 columnas y 1 a 300 filas;
fuera de cota, `400 bad_request` antes de nada—. La
identidad es el archivo de servicio, como el resto de
rutas de entidad; un recurso o un externo no tienen
esta ruta y un archivo desconocido contesta
`404 unit_not_found`. El tamaño inicial viaja en la
query porque el panel del PR 4 conoce su tamaño al
abrir y el redimensionado corrige después; sin tamaño
declarado, el defecto dicho.

Mensajes del cliente al servidor: binario es entrada
de la tty tal cual, con tope de 64 KiB por mensaje
—el WebSocket se configura con ese máximo de mensaje
y de frame, y quien lo pasa se cierra con el código
de mensaje demasiado grande—; texto es control JSON y
solo se entiende
`{"type":"resize","cols":N,"rows":N}` dentro de las
cotas. Control ilegible, desconocido o fuera de cota
se ignora sin matar la sesión: un panel con un bug de
redimensionado no debe tumbar la shell de nadie, y el
tope de tamaño ya acota el abuso.

Mensajes del servidor al cliente: binario es salida
de la tty en trozos de hasta 32 KiB, sin retener nada
más allá del puente; texto JSON son dos eventos,
`ready` con la shell elegida al abrir y `closed` con
`reason` y `message` antes de un cierre iniciado por
el servidor —`shell_exited` cuando la shell termina,
`container_stopped` cuando el contenedor se para a
mitad y `error` cuando el puente falla—. El cierre
del cliente no lleva evento: quien cerró ya lo sabe.

### Guardas antes del upgrade

La ruta nace en su propia mitad del router, con la
misma capa de mutación o SSE que los canales —en un
GET esa capa juzga el Origin si viene— y bajo el gate
de sesión con lista revalidada en modo OIDC. Un
WebSocket del navegador no puede traer la cabecera
CSRF, así que la guarda aplicable es la de los
canales: gate, Host permitido, Origin juzgado y
reautenticación reciente. La reautenticación se
comprueba en el manejador antes de resolver el modelo
y antes de crear exec alguno, con el mismo ayudante
que editor, borrado y Down; sin sesión en loopback la
guarda pasa, como en el resto de acciones delicadas,
y se dice en la guía. Sin sesión en modo OIDC ni se
acepta el upgrade ni se crea exec.

El extractor de WebSocket rechaza antes que el
manejador una petición sin cabeceras de upgrade, así
que una petición pelada a la ruta no crea exec ni
reserva hueco. Los rechazos del manejador viajan en
la envoltura JSON habitual con códigos estables:
`404 unit_not_found` desconocido o no servicio,
`403 protected_unit` la propia,
`403 reauth_required` sin autenticación reciente,
`409 terminal_container_not_running` parado, fallido,
pausado o sin contenedor,
`409 terminal_session_already_open` segunda sesión
sobre el mismo servicio,
`409 terminal_session_limit` la quinta,
`422 terminal_no_shell` ninguna shell de la lista
existe y `503 terminal_unavailable` socket caído o
capa Podman degradada. Ningún rechazo lleva la ruta
del socket, credenciales ni contenido.

### Qué servicio acepta terminal

Manda el contenedor real resuelto por el modelo, no
el nombre crudo ni solo el estado visible: servicio
descubierto y válido, no protegido, sin bloqueo por
discrepancia y con capa Podman presente, con
identificador y estado `running`. Archivo inválido o
bloqueado se rechaza como no en marcha con el motivo
en el mensaje, porque la identidad del contenedor no
es fiable; capa Podman degradada es
`terminal_unavailable`, porque sin inventario no se
sabe si corre y no se adivina. La unidad puede estar
inactiva si el contenedor corre —la realidad manda— y
eso se acepta: la terminal entra en el contenedor que
existe. El identificador que viaja al puerto es el
del objeto real del modelo, nunca el nombre que
llegó en la URL.

### Shell probada antes de abrir

Crear el exec puede tener éxito y fallar al arrancar,
o arrancar y salir con 126 o 127 si la shell no
existe: distinguir eso de una shell que existió y
salió mirando solo el flujo secuestrado es una
carrera. En su lugar, cada candidata se prueba antes
de abrir la sesión con un exec corto sin tty,
`[shell, -c, exit 0]`, entrada cerrada y salida
descartada con tope: código de salida cero la da por
buena; 126, 127 o un arranque rechazado diciendo que
el ejecutable no existe pasa a la siguiente; contenedor
que deja de correr es `terminal_container_not_running`;
socket caído u otro fallo es `terminal_unavailable` y
no se sigue probando contra un Podman que no contesta.
La sonda no lee perfiles —`-c` no es interactivo— y
su salida nunca se registra ni se enseña. Plazo de
3 segundos por sonda; vencido, se retira con forzado
y se trata como no utilizable pasando a la siguiente,
porque una shell que no responde a `exit 0` no va a
atender una terminal.

Con la shell elegida se crea el exec de la sesión:
tty, entrada y salida adjuntas, `Cmd` la shell sola
—interactiva por tener tty—, sin `User` —corre el
usuario que el contenedor ya usa, sin elevar a root
por defecto—, `Privileged` falso y `Env` mínimo con
solo `TERM=xterm-256color`, acorde a la librería del
panel del PR 4. Nada de heredar variables de podpot
ni pasar secretos. El tamaño inicial viaja en
`ConsoleSize` al crear si la API lo acepta y se
refuerza con un redimensionado al arrancar; si el
redimensionado inicial falla, la sesión sigue con el
tamaño que tenga y el primer redimensionado del panel
lo corrige, sin fingir que se aplicó.

La sesión se abre entera —sondas y exec arrancado—
antes de aceptar el upgrade. Así el sin shell, el
parado que se paró entre el modelo y el exec y el
socket caído contestan en la envoltura JSON, donde el
panel del PR 4 puede enseñarlos y guiar a
reautenticarse sin reejecutar solo, en vez de abrir un
WebSocket para cerrarlo al instante. Si el upgrade no
llega a completarse, la sesión abierta se suelta y su
cierre retira el exec con forzado: no queda shell
huérfana esperando a nadie.

### Puente y muerte de la sesión

El arranque secuestrado habla HTTP a mano sobre una
conexión unix propia: petición con upgrade, cabeceras
de respuesta leídas con tope y el resto del flujo es
la tty cruda en ambas direcciones. Esa conexión nunca
vuelve a un pool, porque una conexión secuestrada en
un pool envenenaría la siguiente petición. Crear,
inspeccionar, redimensionar y retirar sí usan el
cliente con pool de la casa, con sus plazos y topes.
Se acepta respuesta `101` o `200` con el flujo a
continuación, que es lo que las versiones de la API
compat han contestado al secuestro; otra cosa es
rechazo dicho con el mensaje de Podman recortado.

El puente es un solo bucle con selección: entrada del
WebSocket a la tty, salida de la tty al WebSocket,
redimensionados al puerto, ping contestado con pong
y apagado ordenado del servidor cerrando la sesión.
Sin colas propias más allá de los búferes de cada
lado: si el cliente no lee, la salida espera en el
socket y la tty aplica su propia contrapresión, como
en cualquier terminal. No hay límite de inactividad
inventado.

Cerrar el WebSocket —pestaña cerrada, cierre limpio o
error de transporte— cierra el flujo secuestrado y
retira la sesión exec con forzado en tarea aparte,
con plazo corto y sin bloquear el cierre. Cerrar el
flujo ya manda fin de entrada y colgar a la shell; la
retirada forzada es el cinturón para la shell que
ignore el colgar. Si la retirada falla, se registra
sin contenido y no se reintenta en bucle: la sesión
exec caduca sola en Podman tras salir el proceso, y
lo que solo se puede probar contra el Podman real de
Lorenzo queda dicho para la puerta de release.

Si la salida de la tty termina a mitad, se inspecciona
la sesión y el contenedor se resuelve de nuevo contra
el modelo: si ya no corre, el cierre se dice
`container_stopped`; si corre y la shell salió,
`shell_exited`. No se reconecta solo a la instancia
nueva si el servicio se reinició: la terminal vieja
muere dicha y abrir otra es decisión de quien mira,
con su reautenticación si toca.

### Límites y reserva

El registro de sesiones vive en el estado, con una
por archivo de servicio y cuatro en total. El hueco
se reserva antes de sondear shells —dos aperturas
simultáneas sobre el mismo servicio o la quinta
compitiendo por el último hueco se resuelven en la
reserva, no tras crear dos exec— y la guarda de
reserva lo libera al caer, también cuando la apertura
falla o el upgrade no se completa. La segunda sobre
el mismo servicio y la quinta en total se rechazan
dichas antes de crear exec alguno.

### Registro sin tecleo

Apertura correcta y rechazos por sin shell,
contenedor parado, propia y límites se registran con
actor, archivo de servicio como objetivo y resultado
estable —`ok`, `no_shell`, `not_running`, `protected`,
`already_open`, `limit`—, con etiqueta en llano
`Terminal` en últimas acciones. Desconocido y
reautenticación pendiente no se registran: el primero
no es un servicio de la casa y la segunda ya tiene su
camino de step-up, y registrarlos llenaría la ventana
con ruido de sondeo. Nunca lo tecleado, la salida, la
shell elegida ni el tamaño: qué servicio, no qué se
hizo dentro. El cierre no se registra: la apertura ya
dice quién entró y cuándo; cuánto duró es del journal
de la unidad, no del registro de acciones.

### CSP y dependencia

La CSP vigente ya trae `connect-src 'self'`, que cubre
el WebSocket al mismo origen: no se toca. Axum gana
su feature `ws`, la vía que el plan anticipaba; el
lock gana solo los paquetes de esa feature y ninguna
versión ya fijada sube. Implementar el WebSocket a
mano sobre el upgrade de hyper se descartó: el
protocolo tiene frames, fragmentación, ping y cierre
que la feature ya resuelve probados, y la casa no
gana nada reescribiéndolos.

## Riesgos dichos

- Exec con hijack por la API compat entre versiones
  con suelo Podman 5.2: el arranque secuestrado, la
  respuesta `101` o `200`, el `ConsoleSize` al crear y
  la retirada libpod con forzado se prueban aquí
  contra un Podman de mentira sobre socket unix que
  habla el protocolo fijado; contra el Podman real de
  Lorenzo solo se puede probar en su máquina, y es
  elemento de la puerta de release.
- Sesiones huérfanas si el WebSocket no cierra limpio:
  el puente muere con el transporte, el flujo
  secuestrado se cierra y la retirada forzada mata la
  sesión; si podpot entero muere de golpe, la shell
  recibe el colgar del socket y la sesión exec caduca
  en Podman. Queda dicho para la puerta de release
  comprobarlo con una shell que ignore el colgar.
- La sonda de shell crea hasta tres exec cortos por
  apertura: coste acotado y dicho, a cambio de un sin
  shell determinista antes del upgrade en vez de una
  carrera sobre el flujo.

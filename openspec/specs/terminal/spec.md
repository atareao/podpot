# terminal Specification

## Purpose

Terminal dentro del contenedor de un servicio en
marcha, tras la cerradura y con reautenticación: shell
probada en orden fijo, WebSocket propio contra exec de
la API de Podman por el socket de usuario, límites de
sesión y registro sin tecleo. El panel la enseña con
botón por servicio y xterm.js diferido, y el diagnóstico
legible dice por qué una apertura se rechazaría sin
abrir sesión.

## Requirements

### Requirement: Puerto de terminal separado

El servidor SHALL tener un puerto de terminal separado
del inventario, del borrado, de la descarga y de la
medición, con abrir sesión en un contenedor resuelto
por el modelo, enviar, recibir, redimensionar y
cerrar. La implementación real SHALL hablar exec de
la API compat por el socket de usuario, con el flujo
secuestrado sobre una conexión propia que nunca vuelve
a un pool, y NO SHALL exponer el socket fuera de la
máquina. El doble de pruebas SHALL entregar una sesión
fabricada con eco, poder fallar como sin shell,
contenedor parado o socket caído y contar sesiones
abiertas y cerradas.

#### Scenario: Sesión contra el doble hace eco

- **WHEN** se abre una sesión contra el doble y se
  envía entrada
- **THEN** la salida SHALL devolver lo enviado y el
  doble SHALL contar una sesión abierta

#### Scenario: Cerrar mata la sesión

- **WHEN** se cierra la sesión
- **THEN** el doble SHALL contar el cierre y ninguna
  sesión SHALL quedar abierta

### Requirement: Shell probada en orden fijo

La shell SHALL buscarse en orden fijo `/bin/bash`,
`/bin/sh`, `/bin/ash`, probando cada candidata antes
de abrir la sesión. Si ninguna existe, la apertura
SHALL rechazarse dicha como sin shell y NO SHALL
inventarse una. La sesión SHALL correr con el usuario
que el contenedor ya usa —sin usuario declarado en el
exec y sin elevar a root por defecto—, sin privilegios
y con entorno mínimo de solo `TERM`, sin heredar
variables de podpot ni pasar secretos. NO SHALL haber
terminal en el anfitrión ni en externos.

#### Scenario: Primera shell que existe

- **WHEN** el contenedor tiene `/bin/sh` pero no
  `/bin/bash`
- **THEN** la sesión SHALL abrirse con `/bin/sh` y el
  evento de apertura SHALL decir esa shell

#### Scenario: Sin shell

- **WHEN** el contenedor no tiene ninguna shell de la
  lista
- **THEN** la apertura SHALL rechazarse con
  `422 terminal_no_shell` sin crear sesión

### Requirement: WebSocket tras la cerradura

La terminal SHALL servirse por WebSocket en
`GET /api/v1/model/entities/{file}/terminal/stream`,
tras el gate con lista revalidada, con Host permitido,
Origin juzgado y reautenticación reciente comprobada
antes de aceptar el upgrade y antes de crear exec
alguno, sin token en la URL. Sin sesión en loopback la
guarda de reautenticación SHALL pasar como en el resto
de acciones delicadas. La identidad SHALL resolverse
contra el modelo por archivo de servicio, sin fallback
al nombre crudo del contenedor.

#### Scenario: Sin reautenticación reciente

- **WHEN** la última autenticación fue hace más de
  15 minutos
- **THEN** la apertura SHALL rechazarse con
  `403 reauth_required` sin crear exec alguno

#### Scenario: Servicio parado, desconocido o propio

- **WHEN** se pide terminal de un servicio parado,
  desconocido o de la tarjeta propia
- **THEN** SHALL rechazarse dicho antes de crear exec
  alguno, con `409 terminal_container_not_running`,
  `404 unit_not_found` o `403 protected_unit` según el
  caso

#### Scenario: Sin sesión en modo OIDC

- **WHEN** en modo `oidc` se pide la terminal sin
  sesión válida
- **THEN** SHALL responder `401` con la envoltura
  `{error}` y NO SHALL aceptarse el upgrade ni crearse
  exec

### Requirement: Protocolo de mensajes

El binario SHALL ser entrada y salida de la tty tal
cual, con tope de 64 KiB por mensaje del cliente y
trozos de hasta 32 KiB del servidor, sin retener la
salida más allá del puente. El texto SHALL ser control
JSON: redimensionado del cliente con columnas y filas
dentro de cota, y eventos `ready` y `closed` del
servidor, este último con motivo cuando el servidor
inicia el cierre. El tamaño inicial SHALL admitirse en
la query con defecto dicho y cotas comprobadas antes
de abrir.

#### Scenario: Redimensionado aceptado

- **WHEN** el cliente manda un redimensionado válido
- **THEN** la sesión SHALL redimensionarse sin
  interrumpir la entrada ni la salida

#### Scenario: Contenedor parado a mitad

- **WHEN** el contenedor se para con la sesión abierta
- **THEN** el servidor SHALL decir el cierre con
  motivo `container_stopped` y NO SHALL reconectar
  solo a la instancia nueva

### Requirement: Límites de sesión

SHALL haber como mucho una sesión por servicio y
cuatro en total, con el hueco reservado antes de crear
el exec y liberado también cuando la apertura falla o
el upgrade no se completa. La segunda sesión sobre el
mismo servicio y la quinta en total SHALL rechazarse
dichas antes de crear exec alguno. La sesión SHALL
morir al cerrar el WebSocket, cerrando el flujo
secuestrado y retirando la sesión exec con forzado.

#### Scenario: Segunda sesión sobre el mismo servicio

- **WHEN** un servicio ya tiene terminal abierta y se
  pide otra
- **THEN** SHALL rechazarse con
  `409 terminal_session_already_open` sin crear exec

#### Scenario: Quinta sesión simultánea

- **WHEN** ya hay cuatro sesiones abiertas y se pide
  una quinta en otro servicio
- **THEN** SHALL rechazarse con
  `409 terminal_session_limit` sin crear exec

#### Scenario: Cerrar la pestaña mata la sesión

- **WHEN** el cliente cierra el WebSocket
- **THEN** la sesión exec SHALL cerrarse y su hueco
  SHALL quedar libre para abrir otra

### Requirement: Diagnóstico legible de rechazos

El servidor SHALL ofrecer
`POST /api/v1/model/entities/{file}/terminal/check`
tras el gate con lista revalidada, con Host permitido,
Origin juzgado, cabecera CSRF y reautenticación
reciente comprobada antes de resolver nada. El
diagnóstico SHALL repetir las comprobaciones de
apertura en el mismo orden —servicio conocido, propia
protegida, capa Podman presente, contenedor real en
marcha con archivo válido y sin bloqueo, límites de
sesión y shell probada en orden fijo— y SHALL
contestar el mismo código y mensaje que la apertura
cuando algo falla, o la shell que abriría cuando todo
pasa. El diagnóstico NO SHALL reservar hueco, abrir
sesión ni registrar acción alguna: quien registra la
apertura y sus rechazos es el intento de WebSocket,
una sola vez. El puerto de terminal SHALL poder
comprobar la shell sin abrir sesión, reutilizando la
sonda en orden fijo.

#### Scenario: Diagnóstico que pasa

- **WHEN** se diagnostica un servicio en marcha con
  shell y hueco libre
- **THEN** SHALL contestar la shell que abriría sin
  abrir sesión, sin reservar hueco y sin registrar

#### Scenario: Sin shell diagnosticado

- **WHEN** el contenedor no tiene ninguna shell de la
  lista
- **THEN** el diagnóstico SHALL contestar
  `422 terminal_no_shell` sin crear sesión

#### Scenario: Sin reautenticación reciente

- **WHEN** la última autenticación fue hace más de
  15 minutos
- **THEN** el diagnóstico SHALL contestar
  `403 reauth_required` sin sondear shell alguna

#### Scenario: Límites diagnosticados sin reservar

- **WHEN** el servicio ya tiene terminal o ya hay
  cuatro abiertas
- **THEN** el diagnóstico SHALL contestar
  `409 terminal_session_already_open` o
  `409 terminal_session_limit` sin tocar el registro
  de sesiones

# Proposal

## Why

La fase 4 ya enseña el consumo en el panel, pero la
paridad con dockrs sigue sin su pieza más delicada: la
terminal dentro del contenedor. Es el PR 3 de la fase 4 y
trae solo el backend —puerto de exec, WebSocket tras la
cerradura con reautenticación, límites de sesión y
registro sin tecleo— para que el PR 4 ponga el panel con
xterm.js diferido sobre un contrato ya probado. La
puerta de release sigue abierta: nada de esto se da por
bueno en producción hasta probarlo contra el Podman real
de Lorenzo.

## What Changes

- Puerto de terminal separado en `backend/src/podman/`,
  como el de medición: abrir sesión en un contenedor
  resuelto por el modelo, enviar, recibir, redimensionar
  y cerrar. La implementación real habla exec de la API
  compat `/v1.40` por el socket de usuario, con el
  flujo secuestrado sobre una conexión propia que nunca
  vuelve a un pool. El doble de pruebas entrega una
  sesión fabricada con eco, puede fallar como sin shell,
  contenedor parado o socket caído y cuenta sesiones
  abiertas y cerradas para los tests de límites.
- Shell buscada en orden fijo `/bin/bash`, `/bin/sh`,
  `/bin/ash`, probada antes de abrir la sesión con un
  exec corto sin tty: si ninguna existe se dice
  `terminal_no_shell` y no se inventa una. Sin usuario
  declarado en el exec —corre el que el contenedor ya
  usa, sin elevar a root por defecto—, sin privilegios
  y con entorno mínimo: solo `TERM`.
- Ruta WebSocket propia,
  `GET /api/v1/model/entities/{file}/terminal/stream`,
  en su mitad del router con guardas equivalentes a
  los canales: gate con lista revalidada, Host
  permitido, Origin juzgado y reautenticación reciente
  comprobada antes de aceptar el upgrade y antes de
  crear exec alguno. Sin token en la URL y sin exponer
  el socket. Identidad por archivo de servicio resuelta
  contra el modelo: desconocido, parado, fallido o
  propio se rechaza dicho antes de crear exec alguno,
  sin fallback al nombre crudo. Los externos no tienen
  ruta: no se les ofrece terminal.
- Protocolo de mensajes cerrado: binario es entrada y
  salida de la tty tal cual; texto JSON es control
  —redimensionado del cliente y eventos `ready` y
  `closed` del servidor—. Topes de tamaño de mensaje en
  ambas direcciones y ninguna retención de la salida
  más allá del puente.
- Límites de sesión: una por servicio y cuatro en
  total, con el hueco reservado antes de crear el exec
  para que dos aperturas simultáneas no se cuelen. La
  sesión muere al cerrar el WebSocket —cerrar el flujo
  secuestrado y retirar la sesión exec con forzado— y
  si el contenedor se para a mitad, el cierre se dice
  con su motivo y no se reconecta solo a la instancia
  nueva.
- Registro de apertura y de rechazos por sin shell,
  contenedor parado, propia y límites en el registro
  de acciones, con actor, servicio y resultado, y
  etiqueta en llano en últimas acciones. Nunca lo
  tecleado ni la salida.
- Documentación en estado hecho sin vender el panel
  del PR 4: guía de la terminal en backend, README
  EN/ES y `AGENTS.md` con el backend hecho y el panel
  nombrado como lo que falta, y `plans/PLAN-036.md`
  con el PR 2 fusionado en el #105 y el PR 3 hecho en
  local.

## Capabilities

### New Capabilities

- `terminal`: puerto de exec con shell probada en
  orden, WebSocket tras la cerradura con
  reautenticación, protocolo de mensajes, límites de
  sesión y cierre dicho.

### Modified Capabilities

- `api-shell`: ruta de terminal como superficie de
  negocio con sus guardas y rechazos en la envoltura
  habitual antes del upgrade.
- `registros`: apertura y rechazos de terminal en el
  registro de acciones, sin tecleo ni salida.

## Impact

- Backend: puerto y cliente de terminal en
  `backend/src/podman/`, doble en el fake, registro de
  sesiones y puente WebSocket en `backend/src/api/`,
  códigos de error nuevos, cableado en estado y
  arranque. Axum gana su feature `ws` —la vía que el
  plan anticipaba— y el lock gana solo los paquetes de
  esa feature.
- Frontend: solo la etiqueta en llano de la acción en
  últimas acciones. El botón y xterm.js diferido son
  el PR 4; no se adelantan.
- Fuera, con su fase: panel de terminal PR 4; limpieza
  protegida PR 5; gobierno del auto-update,
  comprobación, vuelta atrás y Ajustes fase 5;
  despliegue completo y bilingüismo fase 6.

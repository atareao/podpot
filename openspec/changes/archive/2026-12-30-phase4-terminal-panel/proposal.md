# Proposal

## Why

El backend de terminal del PR 3 ya abre una shell
dentro del contenedor tras la cerradura, pero el panel
todavía no la ofrece. Este PR 4 de la fase 4 pone el
botón donde se mira el servicio y la vista con
xterm.js cargada solo al abrirla, sin que la primera
carga pague la librería. La puerta de release sigue
abierta: nada de esto se da por bueno en producción
hasta probarlo contra el Podman real de Lorenzo.

## What Changes

- Botón *Terminal* por servicio en la tarjeta y en su
  ficha, desde el mismo bloque de acciones. En marcha
  abre el diálogo; parado, fallido, bloqueado, con el
  archivo inválido o propio se desactiva con el motivo
  escrito junto al botón, no solo en el aviso al pasar
  por encima. En recursos y externos no se ofrece.
- Diálogo de terminal con xterm.js y su addon de ajuste
  en carga diferida: la librería y su CSS solo entran
  al abrir el diálogo, en un chunk propio
  `vendor-terminal` con presupuesto guardado en el test
  de bundle y sin importación estática desde la entrada.
- Puente con el WebSocket del PR 3: tamaño inicial en
  la query desde el ajuste al contenedor, entrada
  binaria tal cual, salida binaria a la tty, control de
  redimensionado al cambiar el tamaño del diálogo o de
  la ventana, eventos `ready` con la shell y `closed`
  con su motivo enseñados en llano. Cerrar el diálogo
  desmonta la vista y cierra el WebSocket, que mata la
  sesión; no hay terminal minimizada ni reconexión sola.
- Reautenticación guiada en el molde de la casa: si la
  apertura se rechaza por falta de autenticación
  reciente, se guía al step-up y al volver se confirma
  de nuevo pulsando el botón, sin abrir sola.
- Diagnóstico legible de rechazos: un WebSocket de
  navegador no expone el cuerpo de la respuesta de
  rechazo previa al upgrade, así que el backend gana
  `POST /api/v1/model/entities/{file}/terminal/check`,
  tras gate, Host, Origin, cabecera CSRF y
  reautenticación, que repite las comprobaciones de
  apertura —modelo, propia, contenedor en marcha,
  límites y shell probada— sin reservar hueco, sin
  abrir sesión y sin registrar. El panel lo llama solo
  cuando el WebSocket se cierra antes del evento
  `ready`, para enseñar el motivo exacto en la
  envoltura habitual en vez de un error genérico.
- Dependencias nuevas declaradas con versión e
  integridad reales del registro: `@xterm/xterm`
  6.0.0 y `@xterm/addon-fit` 0.11.0, MIT y sin
  dependencias transitivas. El lock se edita a mano
  porque esta máquina no tiene pnpm; CI instala con
  lock congelado y ahí se comprueba.
- Documentación en estado hecho sin vender la
  limpieza: guía de la terminal actualizada con la
  vista de panel, README EN/ES, `AGENTS.md` y
  `plans/PLAN-036.md` con el PR 3 fusionado en el #106
  y el PR 4 hecho en local.

## Capabilities

### Modified Capabilities

- `terminal`: diagnóstico legible de rechazos sin abrir
  sesión y vista de panel sobre el contrato del PR 3.
- `ui`: botón por servicio con motivos, diálogo
  diferido, redimensionado, cierre que mata la sesión
  y reautenticación guiada sin abrir sola.
- `bundle`: chunk diferido de terminal con presupuesto
  propio y fuera de la primera carga.
- `api-shell`: ruta de diagnóstico como superficie de
  negocio con sus guardas.

## Impact

- Frontend: botón en acciones de entidad, diálogo con
  componente diferido, API de diagnóstico, estilos del
  contenedor, chunk `vendor-terminal` en Vite y
  presupuesto en el test de bundle. Tests con la
  librería sustituida por doble y el WebSocket por
  doble, sin depender del render real de xterm.js.
- Backend: una ruta de diagnóstico que reutiliza la
  resolución del modelo y el puerto de terminal gana
  comprobar la shell sin abrir sesión. El contrato del
  WebSocket del PR 3 no cambia.
- Fuera, con su fase: limpieza protegida PR 5, cierre
  de la fase PR 6, gobierno del auto-update y Ajustes
  fase 5, despliegue completo y bilingüismo fase 6.

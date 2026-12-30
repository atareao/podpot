# Proposal

## Why

La fase 3 deja el panel operando la casa —logs de journald,
trabajos, Down, Build, Update y últimas acciones— pero
nadie avisa cuando una unidad gobernada cae si no hay nadie
mirando el panel. La especificación pide un webhook
genérico opcional de unidad fallida y recuperación, sin
URL cero llamadas y sin telemetría. Es el PR 7 y último de
la fase: trae el webhook y cierra la fase en documentación,
plan archivado y retirada de restos. La puerta de release
sigue abierta y este cierre no la cierra.

## What Changes

- Webhook genérico opcional por `PODPOT_WEBHOOK_URL` hasta
  que existan Ajustes en la fase 5: sin URL, podpot no
  llama a nadie; con URL, avisa una vez por transición a
  fallida y una vez por recuperación desde fallida de los
  servicios gobernados, con tarjeta, servicio, unidad,
  estados y hora. Nunca del estado inicial al arrancar ni
  de reinicios rutinarios. Una URL inválida es error de
  arranque que nombra la variable sin publicar su valor.
- Detección extendiendo el fan-out: con webhook
  configurado, cada aviso del vigilante reconstruye la
  instantánea del modelo y compara el estado activo de
  cada servicio con la foto anterior; sin webhook, el
  fan-out sigue como hoy, sin reconstruir nada. La foto
  inicial siembra sin avisar.
- Envío con plazo corto y un reintento como mucho; el
  fallo del receptor se registra sin bucle, sin bloquear
  el panel ni el fan-out, y el desenlace queda en el
  registro de acciones sin la URL, que puede llevar
  credencial. El payload no lleva logs, contenido ni
  secretos.
- Retirada del vigilante interno de jobs de systemd que
  quedó sin consumidor en el PR 2: puerto, tipos, escucha
  de señales de job y doble fuera. La espera del resultado
  de una acción sigue oyendo el fin de su propio job, que
  es otra cosa y se queda.
- Cierre de la fase: README y `AGENTS.md` en estado hecho
  con lo que falta nombrado por fase, guía del webhook,
  ejemplo con la variable comentada, plan del repo
  archivado como `PLAN-035-ARCHIVED.md` con criterios de
  salida comprobados y puerta de release anotada abierta
  —con el journal montado y leído de verdad en la máquina
  de Lorenzo como elemento—, y guardas de la fase en la
  comprobación de publicación.

## Capabilities

### New Capabilities

- `alertas`: webhook genérico opcional de fallida y
  recuperación, con detección de transiciones, payload
  sin secretos y fallo del receptor sin bucle.

### Modified Capabilities

- `config`: `PODPOT_WEBHOOK_URL` opcional, validada al
  arrancar sin publicar su valor.
- `systemd-dbus`: fuera el puerto de eventos de progreso
  de job sin consumidor; el vigilante de cambios se queda
  alimentando modelo y webhook.
- `registros`: el desenlace de cada aviso de webhook en
  el registro de acciones y últimas acciones, sin la URL.

## Impact

- Backend: módulo de webhook con detector de transiciones
  y puerto de envío con doble, fan-out extendido solo con
  webhook configurado, configuración nueva y retirada del
  vigilante de jobs en cliente, doble y tipos. Sin
  dependencias nuevas: el envío usa el cliente HTTP que ya
  trae OIDC. Sin base de datos ni persistencia nueva: la
  foto anterior vive en memoria y reiniciar resiembra sin
  avisar.
- Frontend: solo la etiqueta en llano del aviso en
  últimas acciones si hace falta; sin pantalla nueva.
- Fuera, con su fase: consumo, terminal y limpieza fase
  4; gobierno del auto-update, comprobación, vuelta atrás
  y Ajustes —donde el webhook se mudará— fase 5;
  despliegue completo y bilingüismo fase 6. El webhook no
  avisa de actualización disponible ni de vuelta atrás.

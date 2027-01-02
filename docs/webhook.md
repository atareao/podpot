# Webhook de fallida, recuperación, disponible y vuelta atrás

[English](webhook.en.md)

Estado: hecho en el PR 7 de la fase 3, mudado a Ajustes
en el PR 1 de la fase 5 y con aviso de actualización
disponible una vez por digest nuevo desde el PR 5, solo
si se activa en Ajustes —ver
`docs/actualizacion-global-periodica.md`—, y con aviso de
vuelta atrás automática desde el PR 7 —ver
`docs/vuelta-atras-automatica.md`—.

Podpot puede avisar a una URL tuya cuando un servicio
gobernado pasa a fallida y cuando se recupera. El receptor
puede ser Matrix, ntfy o lo que ya tengas: podpot hace un
POST JSON y no sabe nada más de él. Sin URL configurada no
sale ninguna llamada: cero telemetría, como todo lo demás.

## Configuración

La URL vive en Ajustes, en la página del panel, y manda
al guardar sin reiniciar. Vacía apaga el webhook. Tiene
que ser una URL http o https con host; cambiarla pide
reautenticación reciente.

`PODPOT_WEBHOOK_URL` en el Quadlet queda como semilla
heredada: si Ajustes declara URL o apagado expreso, la
variable queda tapada; si Ajustes no dice nada, manda la
variable y su origen se enseña heredado. El primer
guardado desde Ajustes escribe valor o apagado y la
variable deja de mandar. Declarada vacía o inválida sigue
siendo error de arranque que nombra la variable sin
publicar su valor, porque la URL puede llevar credencial
en la ruta o la consulta. El volcado de arranque solo
dice si hay semilla, nunca la URL, y el registro de
acciones tampoco la lleva. Ver `docs/ajustes.md`.

## Qué avisa y qué no

- Una unidad gobernada —un `.container` descubierto en la
  raíz— que pasa a `failed` avisa una vez, y su salida de
  `failed` avisa una vez como recuperación.
- Arrancar podpot con una unidad ya fallida no avisa: la
  foto inicial se siembra en silencio. Su recuperación sí
  avisará. Reiniciar podpot resiembra, así que lo que falló
  con podpot caído no avisa al volver: es el precio de no
  alertar del estado inicial. Encender el webhook desde
  Ajustes siembra igual, sin avisar de lo ya fallido, y
  apagarlo suelta la foto y deja de comparar.
- Un reinicio rutinario no avisa: solo cuentan las
  transiciones que entran o salen de `failed`.
- Un recurso `.build` o `.image` fallido no avisa por aquí:
  su desenlace ya queda en el trabajo que lo accionó.
- Una unidad en bucle de fallos avisa en cada transición
  real. No hay silenciamiento inventado: si el bucle te
  inunda, el arreglo es la unidad, no el aviso.
- Si la capa systemd no responde, el estado desconocido no
  fabrica transiciones: la foto anterior se conserva y la
  transición real se compara cuando la capa vuelve.
- Avisa de actualización disponible una vez por digest
  nuevo, solo si se activa en Ajustes, y de vuelta atrás
  automática una vez por servicio revertido, con su
  señal.

La detección no sondea: compara la instantánea del modelo
en cada aviso del vigilante de systemd, el mismo que
refresca el panel. Sin URL no se compara nada y no se paga
ese coste.

## El payload

Exactamente estas claves, sin logs, contenido ni secretos:

```json
{
  "event": "unit_failed",
  "card_id": "label:web",
  "card_name": "web",
  "service": "web.container",
  "unit": "web.service",
  "previous_state": "active",
  "new_state": "failed",
  "timestamp_ms": 1767000000000
}
```

`event` es `unit_failed`, `unit_recovered`,
`update_available` o `update_rolled_back`. Disponible
lleva imagen declarada y digest nuevo en vez de estados;
vuelta atrás lleva señal, imagen declarada y digest de la
candidata si se conoce. `timestamp_ms` es la hora del
aviso en milisegundos desde la época.

## Entrega y registro

Cada aviso se envía con un plazo de 5 segundos por intento
y un reintento como mucho, tras una pausa corta, ante
fallo de red o respuesta de error del receptor. El segundo
fallo se registra y se acabó: sin bucle y sin bloquear el
panel, porque el envío va en una tarea aparte. La foto se
actualiza antes de enviar, así que un aviso perdido no se
repite en la siguiente comparación.

Cada desenlace queda en el registro de acciones —actor
`podpot`, acción `webhook`, objetivo el servicio, resultado
`ok` o `error`— y se ve en últimas acciones. Ver
`docs/ultimas-acciones.md`.

# Webhook de fallida y recuperación

Estado: hecho en el PR 7 de la fase 3, con lo que se cierra
la fase.

Podpot puede avisar a una URL tuya cuando un servicio
gobernado pasa a fallida y cuando se recupera. El receptor
puede ser Matrix, ntfy o lo que ya tengas: podpot hace un
POST JSON y no sabe nada más de él. Sin URL configurada no
sale ninguna llamada: cero telemetría, como todo lo demás.

## Configuración

La URL vive hoy en el Quadlet, en `PODPOT_WEBHOOK_URL`:

```ini
Environment=PODPOT_WEBHOOK_URL=https://avisos.example.test/podpot
```

Tiene que ser una URL http o https con host. Vacía o
inválida es error de arranque que nombra la variable sin
publicar su valor, porque la URL puede llevar credencial en
la ruta o la consulta. Por la misma razón el volcado de
arranque solo dice si el webhook está activado, nunca la
URL, y el registro de acciones tampoco la lleva.

Cuando existan Ajustes —fase 5— esta preferencia se mudará
allí y se podrá cambiar sin tocar el Quadlet. Hasta
entonces, cambiarla es editar el Quadlet y reiniciar podpot.

## Qué avisa y qué no

- Una unidad gobernada —un `.container` descubierto en la
  raíz— que pasa a `failed` avisa una vez, y su salida de
  `failed` avisa una vez como recuperación.
- Arrancar podpot con una unidad ya fallida no avisa: la
  foto inicial se siembra en silencio. Su recuperación sí
  avisará. Reiniciar podpot resiembra, así que lo que falló
  con podpot caído no avisa al volver: es el precio de no
  alertar del estado inicial.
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
- No avisa de actualización disponible ni de vuelta atrás:
  eso nace con la fase 5 si lo activas en Ajustes.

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

`event` es `unit_failed` o `unit_recovered`.
`timestamp_ms` es la hora de la comparación en milisegundos
desde la época.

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

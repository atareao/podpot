# Trabajos de acción

[English](trabajos-de-accion.en.md)

Accionar ya no bloquea la petición: Start, Stop y Restart de
tarjeta, servicio y recurso nacen como trabajos en segundo plano
con progreso en directo y salida mezclada en los logs de la
tarjeta, como en dockrs. Down también nace como trabajo, con
plan exacto confirmado antes; ver
[`down-con-lista-exacta.md`](down-con-lista-exacta.md). Build
nace igual, con plan ligero y sin reiniciar contenedores; ver
[`build-separado.md`](build-separado.md). Update también, con
plan exacto, fuentes en secuencia y reinicio solo de lo que
corría y cambió de digest; ver
[`update-manual.md`](update-manual.md).

## Cómo nacen y cómo contestan

- El preflight entero se juzga antes de crear nada: lo bloqueado
  —tarjeta propia parada, reautenticación pendiente, unidad no
  reconocida— contesta `200` con el resultado bloqueado por
  elemento, sin trabajo que finja ejecutarse.
- Lo que pasa el preflight contesta **`202`** con el trabajo en
  cola o ya en curso. Es ruptura de API documentada frente a la
  respuesta síncrona anterior.
- La tarjeta solo acciona sus `.container`; los recursos
  compartidos se accionan desde su ficha. El resultado sigue por
  elemento y un parcial se dice parcial, nunca éxito resumido.

## Cola, serialización y cancelación

- Los trabajos se serializan por claves de exclusión: la tarjeta
  accionada, la tarjeta del servicio, o para un recurso cada
  tarjeta que lo usa más el propio recurso. Dos trabajos con
  claves que se cruzan no corren a la vez; los demás sí, hasta
  cuatro en curso.
- La segunda acción sobre una tarjeta ocupada nace en cola y se
  dice en cola en su tarjeta, con botón para cancelarla. Solo se
  cancela lo encolado: lo empezado termina, y pedir cancelarlo
  contesta `409 job_not_cancellable`.
- `GET /api/v1/jobs/{id}` consulta el trabajo y
  `POST /api/v1/jobs/{id}/cancel` cancela lo encolado, con el
  actor registrado.

## Progreso, salida y registro

- El canal `GET /api/v1/jobs/stream` manda la instantánea de
  activos y recientes al conectar —recargar a mitad de trabajo lo
  reencuentra— y el trabajo entero en cada cambio.
- La salida del trabajo se retiene acotada —500 líneas, línea
  recortada a 8 KiB enseñando el recorte— y entra como líneas de
  acción en el flujo de logs de cada tarjeta afectada, con origen
  distinguible y sin escribirse en el journal. Un recurso sin
  tarjetas deja su salida solo en el trabajo.
- Cada elemento se registra en el journal de podpot con usuario,
  tarjeta, acción y resultado, sin contenido ni secretos. La
  vista de últimas acciones lo enseña en la principal.

## Ventana y reinicio

- Los trabajos viven en memoria acotada: los últimos 100, sin
  echar nunca a uno activo. Reiniciar podpot pierde la ventana y
  se dice: consultar un trabajo ausente contesta
  `404 job_not_found` sin fingir desenlace. El estado real se lee
  de las unidades y el registro quedó en el journal.
- La tarjeta propia sigue protegida: Stop y Down bloqueados con
  motivo y Restart con aviso de corte y reautenticación reciente.

# Design

## Contexto

El fan-out convierte avisos del vigilante en avisos al
modelo sin transportar datos: nadie sabe hoy qué unidad
cambió ni a qué estado. El modelo se reconstruye entero
al pedirlo y tras cada aviso si alguien mira. El webhook
necesita saber que una unidad gobernada acaba de fallar o
de recuperarse, una vez por transición, sin sondeo caro y
sin avisar del estado inicial. La decisión 12 del plan de
fase fija `PODPOT_WEBHOOK_URL` hasta Ajustes en la fase 5,
payload con evento, tarjeta, servicio, unidad, estados y
hora, plazo corto, un reintento como mucho y URL inválida
como error de arranque sin publicar su valor.

## Decisiones

- **Comparar instantáneas en el fan-out, solo con
  webhook.** Con URL configurada, el fan-out siembra la
  foto inicial al arrancar —reconstruir sin avisar— y en
  cada aviso del vigilante avisa al modelo como hoy y
  reconstruye para comparar. Sin URL no reconstruye nada:
  cero coste y cero llamadas, como manda el apagado por
  defecto. La reconstrucción es la del modelo entero, la
  misma que enseña el panel, así el webhook y el panel
  cuentan la misma historia y no nace una segunda lectura
  de systemd que pueda divergir.
- **Solo servicios gobernados.** La transición se juzga
  sobre los `.container` descubiertos en la raíz, que son
  los que tienen tarjeta y servicio para el payload. Un
  recurso `.build` o `.image` fallido ya deja su desenlace
  en el trabajo que lo accionó; un fallo ajeno a la raíz
  no es asunto del webhook. La identidad es el archivo del
  servicio; si un servicio aparece ya fallido tras el
  arranque, siembra en silencio —no se observó la
  transición— y su recuperación sí avisará.
- **Estado desconocido no mueve la foto.** Si la capa
  systemd no responde y el estado activo viene ausente, la
  foto anterior se conserva: una caída del bus no fabrica
  recuperaciones ni fallidas, y al volver la capa la
  transición real se compara contra el último estado
  conocido.
- **Envío fuera del camino del fan-out.** Los eventos de
  una comparación se envían en una tarea aparte, en orden,
  para que un receptor lento no retrase los avisos al
  modelo. La foto se actualiza antes de enviar: aunque el
  envío falle, la transición no se repite en la siguiente
  comparación. Plazo de 5 segundos por intento y un
  reintento tras una pausa corta, solo ante fallo de red o
  respuesta de error del receptor; el segundo fallo se
  registra y se acabó, sin bucle.
- **Registro sin la URL.** Cada aviso deja entrada en el
  registro de acciones con actor `podpot`, acción
  `webhook`, objetivo el servicio y resultado `ok` o
  `error`, visible en últimas acciones. La URL nunca se
  registra ni sale en el volcado de arranque —puede llevar
  credencial en la ruta o la consulta—: la configuración
  solo dice si el webhook está activado. El payload lleva
  exactamente evento, tarjeta, servicio, unidad, estado
  anterior, estado nuevo y hora; un test fija las claves.
- **Retirada del vigilante de jobs.** El puerto de
  progreso de job, sus tipos, la escucha de señales de
  alta y baja de job y el canal del doble se retiran
  enteros. La espera del fin del job propio al accionar
  una unidad no es ese vigilante: es cómo una acción sabe
  su desenlace y se queda intacta.
- **Sin subida de versión en este PR.** La fase rompe la
  API de accionar y eso pedirá minor al publicar, pero la
  puerta de release sigue abierta y las fases anteriores
  no subieron versión al cerrar sin release. La subida va
  con la release que Lorenzo apruebe, dicha en el plan
  archivado.

## Riesgos

- Reconstruir el modelo en cada aviso con webhook
  configurado cuesta lo que cuesta una instantánea; el
  vigilante ya coalesce ráfagas y sin webhook no se paga.
  Si el coste doliera en la máquina real, la salida es
  comparar solo la capa systemd, no sondear.
- Una unidad en bucle de fallos avisa en cada transición
  real a fallida y recuperación: es lo pedido —una vez por
  transición— y el receptor decide qué hace con la
  ráfaga. No se inventa un silenciamiento que la
  especificación no pide.
- Reiniciar podpot resiembra: una unidad que falló con
  podpot caído no avisa al volver. Es el precio de no
  avisar del estado inicial, dicho en la guía.

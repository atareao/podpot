# Proposal

## Why

El PR 1 de la fase 3 dejó los logs de journald por tarjeta con
un hub que ya sabe recibir líneas de acción. Queda el PR 2 del
plan (`plans/PLAN-035.md`): accionar sigue siendo una secuencia
síncrona que la petición HTTP espera entera, dos acciones sobre
la misma tarjeta se entrelazan sin serializar, cerrar la pestaña
no dice qué quedó hecho y el progreso que ve el panel es el job
crudo de systemd, sin tarjeta, sin elementos y sin salida. La
especificación manda trabajo con progreso visible, resultado por
servicio y salida mezclada en el flujo de logs de la tarjeta.

## What Changes

- Entidad `ActionJob` en backend, en memoria acotada: los
  últimos 100 trabajos con identificador, tipo, usuario,
  objetivo, tarjetas afectadas, estado —en cola, en curso,
  completado, completado con fallos, fallido o cancelado—,
  progreso y salida acotada por elemento, resultado final por
  elemento y horas de creación, inicio y fin. Reiniciar podpot
  pierde los trabajos recientes y pedir uno que ya no está lo
  dice, sin fingir resultado; la constancia durable sigue en el
  journal y la verdad en las unidades.
- Ejecutor con serialización por tarjeta y límite global de
  cuatro trabajos a la vez. El segundo trabajo sobre la misma
  tarjeta espera en cola dicho como en cola; el de un recurso
  espera a las tarjetas que lo usan si están accionando, y dos
  trabajos sobre el mismo recurso se serializan entre sí.
  Cancelar solo cancela lo encolado que no ha empezado; lo en
  curso termina y su resultado se enseña, sin botón de cancelar
  fingido.
- Preflight entero antes de nacer el trabajo: lo bloqueado no
  crea trabajo que finja ejecutarse y contesta bloqueado con su
  motivo y resultado por elemento, como hoy. Tarjeta propia
  protegida y reautenticación de su Restart se juzgan en el
  preflight, antes de que el trabajo exista.
- Start, Stop y Restart de tarjeta, servicio y recurso como
  trabajos, conservando bloqueos, confirmación de recurso
  compartido y resultado por elemento sin resumir parcial. Cada
  paso escribe su progreso y su resultado como líneas de acción
  en el hub de la tarjeta —o de cada tarjeta que usa el recurso—
  y se registra en el journal elemento a elemento.
- API: accionar contesta `202` con el trabajo creado cuando el
  preflight pasa; el trabajo se consulta por identificador en
  `GET /api/v1/jobs/{id}` y se cancela en cola con
  `POST /api/v1/jobs/{id}/cancel`. El canal
  `GET /api/v1/jobs/stream` empuja instantánea de trabajos
  activos y recientes al conectar y el trabajo entero en cada
  cambio después, sustituyendo las transiciones del job de
  systemd como contrato del panel.
- Panel: progreso por tarjeta y por servicio desde el trabajo,
  trabajo en cola dicho como en cola con su cancelar, resultado
  por elemento al terminar sin resumir parcial y aviso de
  desenlace que espera al trabajo, no a la petición. Recargar la
  página con un trabajo a medias lo reencuentra en la
  instantánea.

## Impact

Ruptura de API: accionar deja de contestar el resultado entero
en la misma petición —contesta `202` con el trabajo, o el
bloqueo con su resultado por elemento cuando el preflight no
pasa— y el canal de trabajos cambia de forma, de transiciones
de job de systemd a trabajos de podpot con instantánea. Mientras
la mayor sea 0, sube minor en la release que lo lleve, y las
notas lo dirán. Down, Build y Update no entran: nacen ya como
trabajos en sus PR. El vigilante de jobs de systemd queda
interno sin consumidor del panel; su retirada es el cierre de
la fase. La puerta de release sigue abierta.

# Design

## Contexto

La secuencia actual vive en `backend/src/api/modelo.rs`:
preflight entero, ejecución en orden esperando el job de
systemd de cada unidad, resultado por elemento y registro por
elemento. El hub de registros del PR 1 ya publica líneas de
acción por tarjeta con origen propio. El canal de trabajos
empuja transiciones del job de systemd sin instantánea. Este
change convierte la secuencia en trabajo sin cambiar sus
guardas: lo que cambia es quién espera —ya no la petición— y
dónde se sigue —el trabajo y el flujo de la tarjeta—.

## Decisiones

### El trabajo es entidad de memoria con ventana acotada

`backend/src/trabajos/` guarda los últimos 100 trabajos en un
registro compartido. Cada trabajo lleva identificador creciente
`job-<n>`, tipo, actor `sub` o `sin-sesion`, objetivo
—tarjeta o entidad con su identidad—, tarjetas afectadas,
estado, desenlace al terminar, elementos con su estado,
resultado y salida, y horas en milisegundos. La salida retenida
se acota a 500 líneas por trabajo con línea recortada a 8 KiB
como en el hub; pasar el tope suelta las líneas más antiguas y
lo dice con una marca de recorte. Al pasar de 100, salen los
terminados más antiguos; un trabajo en cola o en curso nunca
sale por ventana. Reiniciar el proceso pierde la ventana:
consultar un identificador ausente contesta `404` con código
`job_not_found` y el motivo dicho —no existe o se perdió al
reiniciar podpot—, sin fingir resultado.

### Serialización por claves, no por tarjeta a secas

Cada trabajo declara sus claves de exclusión: la tarjeta que
acciona, la tarjeta del servicio accionado, o —para un
recurso— cada tarjeta que lo usa más el propio recurso. El
planificador arranca trabajos en orden de llegada cuyo
conjunto de claves no choque con ninguno en curso, con un
máximo de cuatro en curso a la vez; el que no puede arrancar
queda en cola dicho como en cola. Así dos tarjetas distintas
corren en paralelo, la misma tarjeta se serializa, un recurso
compartido espera a sus tarjetas y dos trabajos sobre el mismo
recurso no se pisan. Un trabajo encolado cuyos elementos ya no
reflejen la casa al arrancar ejecuta lo que el preflight aprobó
al nacer: la membresía se juzgó entonces y el resultado por
elemento dirá lo que systemd contestó; re-resolver al arrancar
es del plan de Down, que confirma lista exacta.

### Preflight antes de nacer, bloqueo sin trabajo

El preflight es el de hoy, entero y antes de crear nada. Si un
elemento está bloqueado —incluida la propia protegida en Stop
y la reautenticación en Restart de la propia—, no nace trabajo:
la respuesta es el resultado bloqueado de hoy, con resultado
por elemento y registro por elemento, y estado HTTP `200`
porque no se aceptó trabajo alguno. Si el preflight pasa, nace
el trabajo y la respuesta es `202` con el trabajo en su estado
inicial, en cola o ya en curso. El panel distingue las dos
formas por su contenido: desenlace bloqueado o trabajo con
identificador y estado.

### Ejecución por cierre con control de progreso

El registro no sabe accionar unidades: quien crea el trabajo
le entrega el futuro que lo ejecuta y un control para contar
progreso —elemento en curso, línea de salida, elemento
terminado con su resultado—. El ejecutor de Start, Stop y
Restart vive en la API del modelo, donde ya vivía la secuencia,
y conserva orden, fallo por elemento sin detener a los demás,
registro por elemento y aviso de reconstruir el modelo. Down,
Build y Update entregarán su propio futuro al mismo registro
en sus PR: la puerta queda preparada sin inventarles vía
síncrona. Si el futuro entrara en pánico, el trabajo se cierra
fallido con el motivo dicho en su salida, sin tumbar el
proceso ni dejar la clave ocupada.

### Salida en el flujo y en el trabajo

Cada paso escribe línea de acción en el hub de cada tarjeta
afectada —la accionada, la del servicio o las que usan el
recurso— con el elemento como servicio cuando lo es, y la
misma línea queda en la salida del trabajo. Publicar crea el
hub si no existe, como dejó el PR 1: quien abra el flujo dentro
de la gracia ve la salida mezclada con el journal, y quien
llegue después la tiene en el trabajo mientras siga en la
ventana. Un recurso que ninguna tarjeta usa no tiene flujo:
su salida vive solo en el trabajo. Las líneas de acción no se
escriben en el journal del sistema; el registro de la acción
sí, elemento a elemento, como hoy.

### Canal con instantánea y trabajo entero por cambio

`GET /api/v1/jobs/stream` empuja al conectar un evento `jobs`
con la instantánea de activos y recientes, y después un evento
`job` con el trabajo entero en cada cambio —nace, arranca,
elemento en curso, línea, elemento terminado, termina, se
cancela—. El cliente reemplaza por identificador: idempotente
y sin deltas que reconciliar. Si un cliente se atrasa y el
canal tira cambios, el siguiente evento que reciba es una
instantánea fresca, no un hueco. Latido y `retry` como siempre
y cierre con el apagado. Las transiciones del job de systemd
dejan de ser contrato del panel; el vigilante interno queda
sin consumidor y su retirada es el PR de cierre de la fase.

### Cancelación solo en cola

`POST /api/v1/jobs/{id}/cancel` cancela el trabajo encolado:
estado cancelado, elementos sin ejecutar dichos cancelados,
línea de acción en el flujo y registro de la cancelación con
actor. Sobre un trabajo en curso o terminado contesta `409`
con código `job_not_cancellable` y el motivo: lo empezado
termina. El panel solo ofrece cancelar en el trabajo en cola.

### Panel: el aviso espera al trabajo

Accionar contesta el trabajo y el panel lo sigue por el canal:
progreso por unidad derivado de los elementos en curso,
trabajo de tarjeta en cola o en curso dicho en la tarjeta con
su cancelar si está en cola, y aviso de desenlace cuando el
trabajo lanzado desde esta sesión termina, con el resultado
por elemento sin resumir parcial. La instantánea al conectar
reencuentra trabajos a medias tras recargar, sin avisar de
desenlaces viejos que esta sesión no lanzó. Aplicar un cambio
pendiente reinicia servicio a servicio esperando cada trabajo,
como esperaba cada respuesta.

## Riesgos

- Trabajo perdido al reiniciar en plena acción: el estado real
  se lee de las unidades y el registro quedó en el journal; el
  panel dice que el trabajo ya no está en vez de inventar su
  desenlace.
- Salida de acción fuera de la gracia del hub: queda en el
  trabajo dentro de la ventana de 100; pasado eso, el journal
  de la unidad y el registro de la acción son la constancia.
- Cuatro trabajos en paralelo sobre tarjetas distintas pueden
  tirar de recursos compartidos a la vez vía systemd: es lo que
  systemd ya ordena por dependencias, y la serialización por
  claves cubre lo que podpot acciona directamente.

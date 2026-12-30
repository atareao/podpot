# progreso-de-trabajos Specification

## Purpose
Los trabajos de acción de podpot: accionar nace como trabajo en
segundo plano con progreso, salida y desenlace por elemento,
serializado por tarjeta y cancelable en cola, publicado por un
canal SSE con instantánea al conectar y trabajo entero en cada
cambio.

## Requirements

### Requirement: Canal SSE de progreso de jobs

El servidor SHALL exponer `GET /api/v1/jobs/stream` como un
flujo `text/event-stream` de trabajos de acción de podpot, no
de jobs de systemd. Al conectar SHALL emitir un evento `jobs`
con la instantánea de trabajos activos y recientes, y después
un evento `job` con el trabajo entero en cada cambio —nace,
arranca, elemento en curso, línea de salida, elemento
terminado, termina o se cancela—, para que el cliente
reemplace por identificador sin reconciliar deltas. Cada
trabajo SHALL llevar identificador, tipo, usuario, objetivo,
tarjetas afectadas, estado, progreso y salida por elemento,
resultado final por elemento y horas de creación, inicio y
fin. El flujo SHALL indicar un `retry` y SHALL enviar latidos
periódicos. Un cliente atrasado que pierda cambios SHALL
recibir una instantánea fresca en vez de un hueco.

#### Scenario: Instantánea al conectar

- **WHEN** un cliente abre `GET /api/v1/jobs/stream` con un
  trabajo en curso
- **THEN** el primer evento SHALL ser la instantánea con ese
  trabajo y su progreso, para reencontrarlo tras recargar

#### Scenario: Trabajo que cambia

- **WHEN** un trabajo arranca, un elemento termina o el
  trabajo termina
- **THEN** SHALL emitirse un evento `job` con el trabajo
  entero y su estado nuevo

#### Scenario: Latido y reconexión

- **WHEN** no hay cambios durante un tiempo
- **THEN** el flujo SHALL seguir enviando latidos y SHALL
  haber indicado un `retry` para que el cliente reconecte si
  la conexión se corta

### Requirement: El canal se alimenta de las señales de jobs de systemd

El canal SHALL alimentarse del registro de trabajos de acción
de podpot: cada trabajo que nace, progresa, termina o se
cancela SHALL publicarse en el canal con su estado entero.
Las transiciones del job de systemd NO SHALL ser contrato del
panel: el progreso que se enseña es el del trabajo, con su
tarjeta, sus elementos y su salida.

#### Scenario: Trabajo publicado en el canal

- **WHEN** una acción crea un trabajo
- **THEN** el servidor SHALL publicarlo en el canal en su
  estado inicial y en cada cambio posterior

#### Scenario: Job de systemd sin trabajo

- **WHEN** systemd crea un job que podpot no solicitó
- **THEN** el canal de trabajos NO SHALL emitirlo como
  trabajo de acción; el estado de la unidad viaja por el
  canal del modelo

### Requirement: Cierre ordenado del canal

El servidor SHALL terminar los flujos SSE de trabajos abiertos
al apagarse, sin bloquear el apagado ordenado.

#### Scenario: Apagado con un cliente conectado

- **WHEN** el servidor recibe una señal de terminación con un
  cliente suscrito al canal de trabajos
- **THEN** SHALL cerrar el flujo y completar el apagado sin
  quedarse esperando a la conexión

### Requirement: Trabajo de acción en memoria acotada

Los trabajos SHALL vivir en memoria del proceso, en una
ventana de los últimos 100 con su salida acotada, sin base de
datos ni archivo de estado. Un trabajo en cola o en curso NO
SHALL salir por ventana. Reiniciar podpot SHALL perder los
trabajos recientes, y consultar uno que ya no está SHALL
decirlo sin fingir resultado. La constancia durable SHALL
seguir en el registro del journal y la verdad en las unidades.

#### Scenario: Ventana acotada

- **WHEN** se crean más trabajos de los que caben en la
  ventana
- **THEN** los terminados más antiguos SHALL salir y los
  activos SHALL quedarse

#### Scenario: Trabajo perdido al reiniciar

- **WHEN** se consulta un trabajo tras reiniciar podpot
- **THEN** la respuesta SHALL decir que ya no está, sin
  inventar su desenlace

### Requirement: Serialización por tarjeta y límite global

Un trabajo por tarjeta SHALL correr a la vez: el segundo sobre
la misma tarjeta SHALL esperar en cola dicho como en cola. El
trabajo de un recurso SHALL esperar a las tarjetas que lo usan
si están accionando, y dos trabajos sobre el mismo recurso
SHALL serializarse. Tarjetas distintas SHALL poder correr en
paralelo con un límite global de cuatro trabajos a la vez.
Cancelar SHALL cancelar solo lo encolado que no ha empezado;
lo en curso SHALL terminar y enseñar su resultado.

#### Scenario: Segunda acción sobre la misma tarjeta

- **WHEN** se acciona una tarjeta con un trabajo en curso
- **THEN** el trabajo nuevo SHALL quedar en cola dicho como
  en cola hasta que el primero termine

#### Scenario: Cancelar lo encolado

- **WHEN** se cancela un trabajo en cola
- **THEN** SHALL quedar cancelado sin ejecutar ningún elemento

#### Scenario: Cancelar lo empezado

- **WHEN** se intenta cancelar un trabajo en curso
- **THEN** SHALL rechazarse con el motivo y el trabajo SHALL
  terminar enseñando su resultado

### Requirement: Trabajo de limpieza sin tarjeta dueña

La limpieza SHALL ejecutarse como trabajo de acción sin tarjeta
dueña, con tipo `cleanup`, objetivo de limpieza y sin tarjetas
afectadas fingidas. SHALL serializarse con clave global de
limpieza y con una clave por tarjeta del modelo, para no correr
a la vez que acciones de tarjeta que puedan crear o usar
objetos. Su salida SHALL vivir en el trabajo, sin mezclarse en
el flujo de logs de ninguna tarjeta. Solo lo encolado SHALL
poder cancelarse, como el resto.

#### Scenario: Limpieza espera a una tarjeta accionando

- **WHEN** una tarjeta tiene un trabajo en curso y se confirma
  una limpieza
- **THEN** el trabajo de limpieza SHALL esperar en cola dicho
  como en cola

#### Scenario: Parcial por elemento

- **WHEN** un elemento seleccionado deja de ser huérfano o
  Podman lo retiene y los demás se borran
- **THEN** el trabajo SHALL terminar parcial con el motivo por
  elemento

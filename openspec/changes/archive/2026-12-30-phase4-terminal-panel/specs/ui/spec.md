# ui Specification

## ADDED Requirements

### Requirement: Terminal en el panel

El panel SHALL ofrecer un botón *Terminal* por
servicio en su tarjeta y en su ficha, desde el mismo
bloque de acciones, y NO SHALL ofrecerlo en recursos
ni en externos. El botón SHALL estar activo solo con
el servicio en marcha, el archivo válido, sin bloqueo
por discrepancia y no propio; desactivado SHALL llevar
el motivo escrito junto a él —la propia porque esa
shell correría junto al socket, el bus y los secretos;
el parado o fallido con su estado; el bloqueado y el
archivo inválido con su bloqueo—. Al abrir SHALL
enseñar un diálogo con la terminal cargada en diferido,
tamaño inicial declarado en la query, entrada y salida
binarias tal cual, redimensionado al cambiar el tamaño
y estados enseñados sin fingir: conectando hasta el
evento de apertura, abierta con su shell, cerrada con
el motivo del servidor y rechazada con el motivo
diagnosticado. Cerrar el diálogo SHALL cerrar el
WebSocket y matar la sesión; NO SHALL haber terminal
minimizada ni reconexión sola si el contenedor se para
a mitad. Si el rechazo es por falta de reautenticación
reciente, el panel SHALL guiar al step-up y al volver
NO SHALL abrir la terminal sola: se confirma pulsando
el botón otra vez. La terminal NO SHALL escribir en el
flujo de logs de la tarjeta ni mezclarse con él.

#### Scenario: Abrir en un servicio en marcha

- **WHEN** se pulsa *Terminal* en un servicio en marcha
- **THEN** el diálogo SHALL abrir la sesión con el
  tamaño inicial en la query y enseñar la shell elegida
  al llegar el evento de apertura

#### Scenario: Parado, fallido o propio con motivo

- **WHEN** el servicio está parado, fallido o es el de
  podpot
- **THEN** el botón SHALL estar desactivado con el
  motivo escrito junto a él, en la tarjeta y en la
  ficha

#### Scenario: Externo sin terminal

- **WHEN** se mira un externo en marcha
- **THEN** NO SHALL ofrecerse botón de terminal

#### Scenario: Sin shell dicho al abrir

- **WHEN** el contenedor no tiene shell y la apertura
  se rechaza antes del evento de apertura
- **THEN** el diálogo SHALL enseñar el motivo
  diagnosticado sin fingir sesión viva

#### Scenario: Reautenticación guiada sin abrir sola

- **WHEN** la apertura se rechaza por falta de
  reautenticación reciente
- **THEN** el panel SHALL guiar al step-up y al volver
  la terminal NO SHALL abrirse sola

#### Scenario: Cerrar el diálogo mata la sesión

- **WHEN** se cierra el diálogo con la sesión abierta
- **THEN** el WebSocket SHALL cerrarse y la sesión
  SHALL morir con él

#### Scenario: Contenedor parado a mitad

- **WHEN** el contenedor se para con la sesión abierta
- **THEN** el diálogo SHALL enseñar el cierre con su
  motivo y NO SHALL reconectar solo

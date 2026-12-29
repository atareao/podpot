## MODIFIED Requirements

### Requirement: Hub de logs por tarjeta

Un lector SHALL compartirse por tarjeta entre sus
suscriptores, con anillo acotado a 2.000 líneas y 8 MiB —lo
que antes se alcance— y línea individual recortada a 8 KiB
enseñando el recorte. Sin suscriptores durante 30 segundos el
lector SHALL apagarse y el anillo soltarse; al volver SHALL
servirse cola inicial fresca con reinicio dicho. Las líneas de
acción de los trabajos SHALL entrar en el mismo anillo con
origen de acción distinguible, sin fingirse del journal ni
escribirse en él: cada paso del trabajo —arranque, elemento en
curso, resultado por elemento y desenlace— SHALL llegar como
línea de acción a la tarjeta afectada, o a cada tarjeta que
usa el recurso accionado. Ninguna línea de logs SHALL ir al
registro de acciones ni a errores genéricos.

#### Scenario: Lector compartido

- **WHEN** dos clientes abren el flujo de la misma tarjeta
- **THEN** SHALL existir un solo lector y ambos SHALL recibir
  la cola y el vivo

#### Scenario: Lectores dormidos

- **WHEN** el último suscriptor se va y pasa la gracia
- **THEN** el lector SHALL apagarse y el anillo SHALL
  soltarse

#### Scenario: Anillo acotado

- **WHEN** entran más líneas o bytes de los que caben en el
  anillo
- **THEN** las más antiguas SHALL salir y el anillo SHALL
  quedar dentro de su tope

#### Scenario: Línea de acción distinguible

- **WHEN** un trabajo publica su progreso en el hub de su
  tarjeta
- **THEN** la línea SHALL llegar con origen de acción,
  distinguible de las del journal

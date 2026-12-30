# registros Specification

## ADDED Requirements

### Requirement: Terminal en el registro de acciones

La apertura de terminal y sus rechazos por sin shell,
contenedor parado, tarjeta propia y límites de sesión
SHALL registrarse en el registro de acciones con
actor, archivo de servicio como objetivo y resultado
estable, y la vista de últimas acciones SHALL
enseñarla con etiqueta en llano. NO SHALL registrarse
lo tecleado, la salida, la shell elegida ni el tamaño
de la terminal, y ningún error o mensaje de rechazo
SHALL llevarlos tampoco, ni la ruta del socket ni
credenciales.

#### Scenario: Apertura registrada sin tecleo

- **WHEN** se abre una terminal y se teclea en ella
- **THEN** el registro SHALL llevar actor, servicio y
  resultado `ok`, y NO SHALL llevar nada de lo
  tecleado ni de la salida

#### Scenario: Rechazo registrado

- **WHEN** una apertura se rechaza por sin shell o
  por contenedor parado
- **THEN** el registro SHALL llevar el rechazo con su
  resultado estable y sin contenido

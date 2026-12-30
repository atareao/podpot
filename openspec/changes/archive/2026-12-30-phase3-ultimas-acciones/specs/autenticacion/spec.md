# autenticacion Specification

## ADDED Requirements

### Requirement: Sesión y denegaciones en el registro de acciones

El inicio de sesión, la reautenticación delicada, el
cierre de sesión con cookie que verifica y las
denegaciones por lista permitida —en el callback, en el
gate con sesión fuera de la lista actual y en el refresco
con identidad ya no permitida— SHALL registrarse en el
registro de acciones con el `sub` como actor y resultado
dicho, sin email, grupos ni credenciales. Un cierre sin
cookie o con cookie inválida SHALL NOT registrarse: no
hubo sesión que cerrar.

#### Scenario: Inicio y cierre registrados

- **WHEN** una persona entra y después cierra sesión
- **THEN** últimas acciones enseña el inicio y el cierre
  con su actor y resultado correcto

#### Scenario: Denegación por lista registrada

- **WHEN** una identidad autenticada no está en la lista
  permitida
- **THEN** la denegación queda registrada con su actor y
  sin revelar la lista en la respuesta

#### Scenario: Cierre sin sesión no registrado

- **WHEN** se pide el cierre sin cookie o con una inválida
- **THEN** la respuesta sigue siendo el acuse idempotente
  y no nace ninguna entrada de cierre

# registros Specification

## ADDED Requirements

### Requirement: Temporizador registrado
Activar, parar, cambiar o quitar la hora y lanzar la inmediata SHALL quedar en el registro de acciones con actor, objetivo y resultado, sin contenido de archivos, y últimas acciones SHALL enseñarlo en llano.

#### Scenario: Hora cambiada registrada
- **WHEN** se cambia la hora del temporizador
- **THEN** el registro SHALL decir la hora nueva sin llevar contenido del drop-in

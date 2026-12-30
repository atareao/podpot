# registros Specification

## ADDED Requirements

### Requirement: Cambios de Ajustes registrados sin la URL
Cada guardado de Ajustes SHALL quedar en el registro de acciones con actor y resultado, sin publicar la URL del webhook ni valores con credencial, y últimas acciones SHALL enseñarlo en llano.

#### Scenario: Cambio de URL registrado
- **WHEN** se cambia la URL del webhook
- **THEN** el registro SHALL decir que Ajustes cambió y NO SHALL llevar la URL

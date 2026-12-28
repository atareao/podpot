## MODIFIED Requirements

### Requirement: Registro de la creación

La aplicación SHALL registrar cada creación de quadlet como evento estructurado de tracing, que en despliegue Quadlet acaba en el journal de la unidad, con actor `sub` si hay sesión, nombre de fichero, acción y resultado. Nunca SHALL registrar contenido, secretos ni email o grupos completos.

#### Scenario: Creación registrada

- **WHEN** una quadlet se crea correctamente
- **THEN** SHALL emitirse un evento de registro con el nombre de fichero, la acción de creación y el resultado

#### Scenario: Creación fallida registrada como fallo

- **WHEN** la creación falla antes de completarse
- **THEN** SHALL emitirse un evento con el resultado de fallo, sin fingir una creación que no ocurrió

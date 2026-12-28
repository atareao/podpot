## MODIFIED Requirements

### Requirement: Registro de edición y borrado

La aplicación SHALL registrar cada edición y cada borrado como evento estructurado de tracing, que en despliegue Quadlet acaba en el journal de la unidad, con actor `sub` si hay sesión, nombre de fichero, acción y resultado. Nunca SHALL registrar contenido editado, secretos ni email o grupos completos.

#### Scenario: Edición registrada

- **WHEN** una edición termina con éxito
- **THEN** SHALL emitirse un evento de registro con la acción de edición y el nombre de fichero afectado

#### Scenario: Operación fallida registrada como fallo

- **WHEN** una edición o un borrado falla antes de completarse
- **THEN** SHALL emitirse un evento con el resultado de fallo, sin fingir una operación que no ocurrió

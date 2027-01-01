# modelo Specification

## ADDED Requirements

### Requirement: Marca caduca al actualizar desde la lista
Actualizar un servicio desde la lista SHALL hacer caducar su marca de disponible al cambiar la imagen del contenedor o la resuelta, y la lista SHALL enseñar imagen anterior guardada cuando el estado la tenga, sin ofrecer vuelta atrás en este paso.

#### Scenario: Actualizado desde la lista
- **WHEN** un servicio disponible se actualiza y se reinicia con la imagen nueva
- **THEN** su marca SHALL desaparecer hasta la siguiente comprobación

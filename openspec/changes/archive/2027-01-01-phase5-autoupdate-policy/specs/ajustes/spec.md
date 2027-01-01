# ajustes Specification

## ADDED Requirements

### Requirement: Política por defecto que manda
La política por defecto de Ajustes SHALL aplicarse a los servicios nuevos al crear y SHALL poder aplicarse a los existentes solo por botón aparte con lista exacta y confirmación. Guardar el defecto NO SHALL reescribir ningún Quadlet existente.

#### Scenario: Guardar el defecto no toca existentes
- **WHEN** se cambia la política por defecto en Ajustes
- **THEN** ningún Quadlet existente SHALL cambiar hasta pulsar aplicar a existentes

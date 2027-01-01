# ajustes Specification

## ADDED Requirements

### Requirement: Revertida y caducidad en el estado
El estado de actualizaciones SHALL guardar la marca revertida con su hora y el bloqueo de la candidata puesto al revertir según el plazo de Ajustes. La protección en limpieza SHALL durar hasta ese bloqueo si está revertida y hasta la actualización anotada más el plazo vigente si no; cambiar el plazo SHALL mover lo no revertido y NO SHALL reescribir bloqueos ya puestos. Descartar SHALL limpiar anterior, candidata, revertida y bloqueo conservando el digest avisado y las claves desconocidas.

#### Scenario: Plazo cambiado tras revertir
- **WHEN** se cambia el plazo con una actualización ya revertida
- **THEN** su bloqueo puesto SHALL seguir mandando y lo no revertido SHALL moverse con el plazo nuevo

# ui Specification

## ADDED Requirements

### Requirement: Selección, todo lo disponible y estado de la periódica
La página de actualizaciones SHALL ofrecer seleccionar servicios de la lista, actualizar seleccionados y actualizar todo lo disponible, con confirmación que enseña la lista exacta, fuentes compartidas, excluidos con motivo y aviso de corte si la propia entra expresa. SHALL enseñar el resumen final por servicio y el estado de la periódica: frecuencia y hora de Ajustes, última comprobación con origen, próxima calculada y omitidas por temporizador. NO SHALL ofrecer botón de vuelta atrás en este paso.

#### Scenario: Confirmar todo lo disponible
- **WHEN** se pide actualizar todo lo disponible
- **THEN** la confirmación SHALL listar los servicios y excluidos exactos antes de ejecutar

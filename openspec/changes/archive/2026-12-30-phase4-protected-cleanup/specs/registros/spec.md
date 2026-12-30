# registros Specification

## ADDED Requirements

### Requirement: Limpieza en el registro de acciones

El plan de limpieza y cada elemento limpiado SHALL registrarse
en el registro de acciones con actor, acción `cleanup-plan` o
`cleanup`, objetivo por categoría e identidad y resultado
estable, y la vista de últimas acciones SHALL enseñarlos con
etiqueta en llano. NO SHALL registrarse contenido, secretos ni
salida de Podman más allá del motivo recortado que el parcial ya
enseña, y el webhook NO SHALL ganar eventos de limpieza.

#### Scenario: Elemento limpiado registrado

- **WHEN** un huérfano seleccionado se borra
- **THEN** el registro SHALL llevar actor, categoría e identidad
  y resultado correcto, sin contenido

#### Scenario: Parcial registrado por elemento

- **WHEN** Podman se niega a borrar un elemento seleccionado
- **THEN** el registro SHALL llevar ese elemento con resultado de
  error y los demás con el suyo

## ADDED Requirements

### Requirement: Edición sin pérdida de contenido no modelado

Editar una Quadlet cuyo fichero actual difiera del render canónico de sus campos modelados SHALL bloquearse con `409` y código `unmodelled_content`, con el fichero intacto y sin recargar systemd. Esto SHALL incluir comentarios, claves desconocidas, secciones ajenas y formato no canónico: la edición tipada NO SHALL perder en silencio lo que el formulario no modela. Editar una Quadlet cuyo fichero sí es el render canónico de sus campos SHALL seguir funcionando, tras la reautenticación reciente que exige la acción delicada. La salida temporal para un fichero no canónico es editarlo fuera del panel hasta que llegue el editor seguro.

#### Scenario: Editar con clave no modelada

- **WHEN** el fichero actual lleva una clave que el formulario no modela y se intenta editar
- **THEN** SHALL responder `409` con código `unmodelled_content` y el fichero SHALL quedar intacto

#### Scenario: Editar con comentario o sección ajena

- **WHEN** el fichero actual lleva un comentario o una sección ajena al tipo y se intenta editar
- **THEN** SHALL responder `409` con código `unmodelled_content` y el fichero SHALL quedar intacto

#### Scenario: Editar un fichero canónico

- **WHEN** el fichero actual es exactamente el render canónico de sus campos modelados y la autenticación es reciente
- **THEN** la edición SHALL ejecutarse y recargar systemd como hasta ahora

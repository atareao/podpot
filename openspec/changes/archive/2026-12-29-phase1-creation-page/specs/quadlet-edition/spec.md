# quadlet-edition Specification

## MODIFIED Requirements

### Requirement: Edición sin pérdida de contenido no modelado

Editar una Quadlet cuyo fichero actual difiera del render canónico de sus campos modelados SHALL bloquearse con `409` y código `unmodelled_content`, con el fichero intacto y sin recargar systemd. Los campos modelados SHALL incluir la etiqueta `podpot.stack`, las referencias por archivo y los campos mínimos de `.image` y `.build`, para no bloquear de más ni perder el modelo al guardar. Todo lo demás —comentarios, claves desconocidas, secciones ajenas, formato no canónico— SHALL seguir bloqueando. Un `.pod` existente NO SHALL ser editable: su edición SHALL rechazarse con motivo y el fichero intacto. La salida temporal para un fichero no canónico es editarlo fuera del panel hasta que llegue el editor seguro.

#### Scenario: Editar con clave no modelada

- **WHEN** el fichero actual lleva una clave que el formulario no modela y se intenta editar
- **THEN** SHALL responder `409` con código `unmodelled_content` y el fichero SHALL quedar intacto

#### Scenario: Editar un servicio etiquetado

- **WHEN** el fichero lleva etiqueta de tarjeta y referencias por archivo en forma canónica y se edita otro campo
- **THEN** la edición SHALL conservar etiqueta y referencias

#### Scenario: Editar un `.pod` existente

- **WHEN** se intenta editar un archivo `.pod`
- **THEN** SHALL rechazarse con motivo y el fichero SHALL quedar intacto

#### Scenario: Editar un fichero canónico

- **WHEN** el fichero actual es exactamente el render canónico de sus campos modelados y la autenticación es reciente
- **THEN** la edición SHALL ejecutarse y recargar systemd como hasta ahora

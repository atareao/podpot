# modelo Specification

## ADDED Requirements

### Requirement: Marca de actualización disponible que caduca
Servicio y tarjeta SHALL enseñar marca de actualización disponible solo con resultado anotado vigente: misma imagen declarada y ni imagen del contenedor ni resuelta cambiadas desde la comprobación. Comprobar al día, actualizar o cambiar la imagen declarada SHALL hacer caducar la marca sin enseñar disponible viejo.

#### Scenario: Actualizado tras la marca
- **WHEN** la imagen del contenedor cambia después de comprobar disponible
- **THEN** la marca SHALL desaparecer hasta la siguiente comprobación

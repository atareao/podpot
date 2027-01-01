# limpieza Specification

## ADDED Requirements

### Requirement: Anterior y candidata protegidas en limpieza
La imagen anterior anotada y la candidata SHALL quedar fuera del barrido de limpieza por identificador y por digest de repositorio. Estado de actualizaciones ilegible SHALL bloquear las categorías de imágenes dicho como capa degradada, sin bloquear contenedores, redes ni volúmenes.

#### Scenario: Anterior huérfana anotada
- **WHEN** la imagen anterior ya no la usa ningún contenedor pero sigue anotada
- **THEN** la limpieza NO SHALL ofrecerla y SHALL contarla entre lo protegido

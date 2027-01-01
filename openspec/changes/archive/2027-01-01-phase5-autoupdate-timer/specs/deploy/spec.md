# deploy Specification

## ADDED Requirements

### Requirement: Montaje mínimo de drop-ins del temporizador
El ejemplo Quadlet SHALL montar el directorio de drop-ins del temporizador en la misma ruta dentro y fuera, sin HOME completo, y decir que sin ese montaje la hora se enseña en solo lectura con el montaje exacto.

#### Scenario: Ejemplo sin HOME completo
- **WHEN** se lee el ejemplo
- **THEN** SHALL llevar el montaje del directorio de drop-ins y NO SHALL montar HOME entero

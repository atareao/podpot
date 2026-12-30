# deploy Specification

## ADDED Requirements

### Requirement: Montajes mínimos de ajustes y estado
El Quadlet de ejemplo SHALL llevar montajes mínimos en la misma ruta para configuración y estado de podpot, sin adelantar HOME completo, y sin ellos Ajustes SHALL degradarse a solo lectura diciendo el montaje exacto.

#### Scenario: Ejemplo sin montaje de ajustes
- **WHEN** se arranca sin el montaje de configuración
- **THEN** el panel SHALL funcionar y Ajustes SHALL decir qué montar

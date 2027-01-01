# ajustes Specification

## ADDED Requirements

### Requirement: Última comprobación en el estado
El estado persistente SHALL anotar la última comprobación —hora, origen y resumen— y el resultado por servicio con imagen declarada, estado, motivo y digest o identificador conocido, conservando claves desconocidas. Sin montaje o con conflicto, la comprobación SHALL funcionar diciendo que no pudo anotar, sin fingir marca persistente. Ninguna credencial SHALL entrar en el estado.

#### Scenario: Sin montaje de estado
- **WHEN** se comprueba sin directorio de estado escribible
- **THEN** la lista SHALL enseñarse y SHALL decirse que no se pudo anotar con el montaje exacto

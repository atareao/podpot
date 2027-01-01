# ui Specification

## ADDED Requirements

### Requirement: Lista de comprobación con motivos
La página de actualizaciones SHALL ofrecer comprobar y en seco, enseñar la última comprobación con resumen y listar disponible, al día y no comprobable con motivo y salida por servicio. NO SHALL ofrecer actualizar desde la lista en este paso. La marca de disponible SHALL verse en tarjeta y servicio.

#### Scenario: No comprobable con salida
- **WHEN** un servicio no se puede comprobar por credencial no alcanzable
- **THEN** la lista SHALL decir el motivo y la salida junto a su nombre

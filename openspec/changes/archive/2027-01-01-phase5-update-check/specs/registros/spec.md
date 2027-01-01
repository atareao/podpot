# registros Specification

## ADDED Requirements

### Requirement: Comprobación registrada con resumen
La comprobación manual y la en seco SHALL registrarse con actor, origen y resumen por conteos, sin una línea por servicio y sin credenciales, digests con token ni contenido.

#### Scenario: Comprobación terminada
- **WHEN** una comprobación manual termina
- **THEN** últimas acciones SHALL enseñar una entrada con su resumen

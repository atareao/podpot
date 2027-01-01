# registros Specification

## ADDED Requirements

### Requirement: Periódica y global registradas
La comprobación periódica SHALL registrarse con actor `podpot`, origen y resumen por conteos incluidas las omitidas por temporizador, sin una línea por servicio. La actualización global SHALL registrarse por servicio con actor, servicio y resultado. Ningún registro SHALL llevar URL de webhook, credenciales ni contenido.

#### Scenario: Periódica terminada
- **WHEN** una comprobación periódica termina
- **THEN** últimas acciones SHALL enseñar una entrada con actor `podpot` y su resumen

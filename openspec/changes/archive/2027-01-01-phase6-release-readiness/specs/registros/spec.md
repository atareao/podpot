# registros Specification

## ADDED Requirements

### Requirement: Versión de podpot registrada con resumen

Cada comprobación de versión de podpot SHALL registrarse
con actor, objetivo y resultado resumido —al día,
disponible o no comprobable—, sin digest completo, sin
URL del registro y sin credenciales. La vista de
últimas acciones SHALL etiquetarla en llano.

#### Scenario: Comprobación registrada

- **WHEN** se pulsa el botón de versión y contesta el
  registro o falla
- **THEN** últimas acciones SHALL enseñar la
  comprobación con su resultado, sin digest completo

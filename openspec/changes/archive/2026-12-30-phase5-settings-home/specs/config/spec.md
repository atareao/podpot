# config Specification

## ADDED Requirements

### Requirement: Rutas de ajustes y estado al arrancar
La configuración SHALL resolver al arrancar las rutas de ajustes y estado desde XDG absoluto o HOME absoluto, ignorando XDG relativo y diciéndolo, sin impedir arrancar cuando no se resuelven. `PODPOT_WEBHOOK_URL` SHALL seguir validándose como semilla heredada sin publicar su valor.

#### Scenario: XDG relativo
- **WHEN** `XDG_CONFIG_HOME` es relativo
- **THEN** SHALL ignorarse, SHALL caerse al defecto de HOME si existe y el aviso SHALL enseñarse

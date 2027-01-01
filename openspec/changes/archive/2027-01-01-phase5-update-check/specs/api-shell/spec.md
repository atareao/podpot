# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de comprobación tras la cerradura
La lectura de la última comprobación SHALL vivir tras el gate y lanzar la manual o la en seco SHALL vivir en mutaciones con guarda CSRF, cuerpos cerrados y sin reautenticación reciente, contestando el trabajo aceptado.

#### Scenario: Comprobar sin reautenticar
- **WHEN** una sesión válida sin autenticación reciente pide comprobar
- **THEN** SHALL aceptarse como trabajo sin pedir reautenticación

# api-shell Specification

## ADDED Requirements

### Requirement: Rutas del temporizador nativo
La API SHALL servir la vista del temporizador en lectura tras el gate y activar, parar, lanzar la inmediata como trabajo y cambiar o quitar la hora en mutaciones tras la guarda CSRF, todas con reautenticación reciente. Los cuerpos SHALL ser cerrados y ningún nombre de unidad del cliente SHALL tener dónde entrar. Un temporizador degradado SHALL contestar el bloqueo dicho sin tocar nada y la hora sin montaje SHALL contestar el montaje exacto.

#### Scenario: Activar sin reautenticación
- **WHEN** se pide activar sin autenticación reciente
- **THEN** SHALL contestar `reauth_required` sin tocar el temporizador

# api-shell Specification

## ADDED Requirements

### Requirement: Rutas globales tras la cerradura
El plan y la ejecución de la actualización global SHALL vivir en mutaciones con guarda CSRF y cuerpos cerrados, contestando el trabajo aceptado. Reautenticación reciente SHALL pedirse solo cuando la propia en marcha entra seleccionada expresamente; actualizar seleccionados o todo sin ella NO SHALL pedirla.

#### Scenario: Seleccionados sin la propia
- **WHEN** una sesión válida sin autenticación reciente actualiza seleccionados sin la propia
- **THEN** SHALL aceptarse como trabajo sin pedir reautenticación

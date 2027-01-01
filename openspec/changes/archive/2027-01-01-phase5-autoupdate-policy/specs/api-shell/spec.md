# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de política de autoactualización
La API SHALL servir plan y ejecución de política por servicio y tarjeta y de aplicar el defecto a existentes, en mutaciones tras el gate y con la guarda CSRF. Aplicar a existentes y quitar la política de la propia SHALL pedir reautenticación reciente en plan y ejecución; el interruptor ordinario NO SHALL pedirla. Activar la propia SHALL contestar `protected_unit` y un plan cambiado NO SHALL escribir nada.

#### Scenario: Interruptor ordinario sin reautenticación
- **WHEN** se cambia la política de un servicio ordinario con sesión no reciente
- **THEN** el cambio SHALL aceptarse

#### Scenario: Aplicar el defecto sin reautenticación
- **WHEN** se pide el plan de aplicar el defecto sin autenticación reciente
- **THEN** SHALL contestar `reauth_required` sin tocar nada

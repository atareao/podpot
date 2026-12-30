# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de Ajustes
La API SHALL servir `GET /api/v1/settings` en lecturas y `PUT /api/v1/settings` en mutaciones, tras el gate y con la guarda CSRF de mutaciones. La lectura SHALL traer valores, origen por clave y degradado dicho; el guardado SHALL rechazar valores inválidos enteros con error por clave y SHALL pedir reautenticación reciente solo cuando cambia la URL del webhook.

#### Scenario: Guardar sin tocar la URL
- **WHEN** se guardan preferencias sin cambiar la URL del webhook con sesión no reciente
- **THEN** el guardado SHALL aceptarse

#### Scenario: Cambiar la URL
- **WHEN** se pone, cambia o apaga la URL del webhook sin autenticación reciente
- **THEN** SHALL contestar `reauth_required` sin guardar nada

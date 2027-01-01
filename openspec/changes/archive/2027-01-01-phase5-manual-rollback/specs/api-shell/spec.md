# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de vuelta atrás tras la cerradura
El plan y la ejecución de vuelta atrás y de su descarte SHALL vivir en las mutaciones tras la cerradura con CSRF y SHALL pedir reautenticación reciente en las dos llamadas. La membresía cambiada SHALL contestar `rollback_plan_changed` y el plan bloqueado `rollback_blocked`, sin reetiquetar nada en ninguno de los dos casos.

#### Scenario: Plan sin reautenticación reciente
- **WHEN** se pide el plan de vuelta atrás con autenticación antigua
- **THEN** SHALL bloquearse pidiendo reautenticarse sin enseñar el plan como ejecutable

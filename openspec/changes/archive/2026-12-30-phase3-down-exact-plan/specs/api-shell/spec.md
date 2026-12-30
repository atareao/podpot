# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de Down con plan exacto

`POST /api/v1/model/cards/{id}/down/plan` SHALL devolver el
plan exacto sin tocar nada y
`POST /api/v1/model/cards/{id}/down` SHALL ejecutar solo las
listas confirmadas, bloqueando con `409` si la membresía
cambió desde el plan o si el plan re-resuelto trae bloqueos.
Ambas rutas SHALL exigir autenticación reciente siempre,
también el plan, porque Down retira una red. La ejecución con
el preflight limpio SHALL contestar `202` con el trabajo de
acción, como el resto de acciones. La tarjeta propia SHALL
bloquear con `protected_unit` y una tarjeta desconocida con
`404`.

#### Scenario: Plan exacto antes de confirmar

- **WHEN** se pide el plan de Down de una tarjeta
- **THEN** la respuesta lista servicios, redes a retirar,
  redes respetadas con motivo y conservados, sin tocar nada

#### Scenario: Sin reautenticación reciente nada se toca

- **WHEN** se pide el plan o la ejecución sin autenticación
  reciente
- **THEN** la respuesta es `reauth_required` y nada se para
  ni se retira

#### Scenario: Ejecución como trabajo

- **WHEN** se ejecuta el Down confirmado con el preflight
  limpio
- **THEN** la respuesta es `202` con el trabajo y su progreso
  se sigue por el canal de trabajos

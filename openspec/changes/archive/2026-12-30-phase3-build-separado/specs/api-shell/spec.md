# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de Build

La API SHALL exponer plan y ejecución de Build de tarjeta y
de entidad `.build` como mutaciones con la cabecera CSRF y el
Origin juzgado, como el resto de acciones. Ejecutar con el
preflight entero en verde SHALL contestar `202` con el trabajo
de acción; un plan bloqueado SHALL contestar `409` sin crear
trabajo, y una membresía cambiada desde el plan SHALL
contestar `409` diciendo qué cambió. Build SHALL NOT pedir
reautenticación reciente: no retira ni reinicia nada.

#### Scenario: Build aceptado como trabajo

- **WHEN** se ejecuta un plan de Build confirmado y vigente
- **THEN** la respuesta es `202` con el trabajo y su progreso
  viaja por el canal de trabajos

#### Scenario: Plan cambiado

- **WHEN** la lista confirmada ya no casa con el modelo
- **THEN** la respuesta es `409` con el cambio dicho y no se
  crea trabajo

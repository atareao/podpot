# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de Update

La API SHALL exponer plan y ejecución de Update de tarjeta
y de entidad `.image` como mutaciones con la cabecera CSRF
y el Origin juzgado, como el resto de acciones. Ejecutar
con el plan vigente SHALL contestar `202` con el trabajo de
acción; un plan bloqueado SHALL contestar `409` sin crear
trabajo, y una membresía cambiada desde el plan SHALL
contestar `409` diciendo qué cambió. Update de la tarjeta
propia en marcha SHALL pedir reautenticación reciente en el
plan y en la ejecución, porque podría reiniciarla; parada
o desde la ficha del `.image` SHALL NOT pedirla.

#### Scenario: Update aceptado como trabajo

- **WHEN** se ejecuta un plan de Update confirmado y vigente
- **THEN** la respuesta es `202` con el trabajo y su progreso
  viaja por el canal de trabajos

#### Scenario: Plan cambiado

- **WHEN** las listas confirmadas ya no casan con el modelo
- **THEN** la respuesta es `409` con el cambio dicho y no se
  crea trabajo

#### Scenario: Propia en marcha sin reautenticación reciente

- **WHEN** se pide el plan o la ejecución de la tarjeta
  propia en marcha sin autenticación reciente
- **THEN** la respuesta es `reauth_required` y nada se
  descarga ni se reinicia

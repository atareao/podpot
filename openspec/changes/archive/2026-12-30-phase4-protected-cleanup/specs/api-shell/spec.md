# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de limpieza protegida

`POST /api/v1/cleanup/plan` y `POST /api/v1/cleanup` SHALL ser
superficie de negocio en la mitad de mutaciones: gate con lista
revalidada en modo OIDC, Host permitido, Origin juzgado y
cabecera CSRF de mutación, con reautenticación reciente en las
dos y rechazos en la envoltura habitual con códigos estables.
El plan SHALL contestar categorías con lista exacta, bloqueos y
si es ejecutable, sin tocar nada. Ejecutar SHALL recibir la
selección exacta y los nombres de volumen escritos, bloquear sin
crear trabajo si un nombre no casa, la selección trae duplicados
o desconocidos, o el plan reconstruido bloquea entero
—`cleanup_blocked` o `cleanup_plan_changed` en conflicto— y, con
eso superado, contestar `202` con el trabajo de limpieza.

#### Scenario: Plan sin cabecera CSRF

- **WHEN** se pide el plan de limpieza sin la cabecera
  `x-podpot-request`
- **THEN** SHALL rechazarse como el resto de mutaciones sin
  calcular elegibilidad

#### Scenario: Ejecución aceptada como trabajo

- **WHEN** la selección confirmada sigue siendo huérfana y los
  nombres de volumen casan
- **THEN** la respuesta SHALL ser `202` con el trabajo y su
  desenlace SHALL llegar por el canal de trabajos

#### Scenario: Nombre de volumen que no casa

- **WHEN** un volumen seleccionado llega sin su nombre exacto
- **THEN** SHALL bloquearse sin crear trabajo y sin borrar nada

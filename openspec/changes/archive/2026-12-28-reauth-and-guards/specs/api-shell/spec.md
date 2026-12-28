## ADDED Requirements

### Requirement: Guardas de acciones delicadas y unidad propia

La API SHALL proteger la unidad propia declarada con `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`: si se declara una de las dos variables SHALL declararse también la otra, y ambas SHALL validarse al arrancar. Parar la unidad propia SHALL responder `403` con código `protected_unit`; borrar o editar su Quadlet SHALL responder también `403` con código `protected_unit`; reiniciarla SHALL exigir autenticación reciente como acción delicada. Sin declaración, podpot NO SHALL adivinar la unidad propia por nombre. El listado de unidades y su stream SHALL publicar `protected: true` en la unidad propia declarada, para que el panel avise sin reconstruir la identidad.

Accionar una unidad que no sea una Quadlet reconocida SHALL responder `404` con código `unit_not_found` aunque systemd la conozca, sin llamar a `StartUnit`, `StopUnit` ni `RestartUnit`. Pedir los logs de una unidad que no sea Quadlet reconocida SHALL responder también `404` con código `unit_not_found` sin abrir el flujo. En binario de release, `PODPOT_SYSTEMD=fake` SHALL ser un error de configuración y el proceso NO SHALL arrancar; el fake SHALL seguir disponible en tests y desarrollo debug.

#### Scenario: Parar la unidad propia

- **WHEN** se para la unidad declarada en `PODPOT_SELF_UNIT`
- **THEN** SHALL responder `403` con código `protected_unit` y la unidad NO SHALL pararse

#### Scenario: Borrar la Quadlet propia

- **WHEN** se borra o edita el fichero declarado en `PODPOT_SELF_QUADLET`
- **THEN** SHALL responder `403` con código `protected_unit` y el fichero SHALL quedar intacto

#### Scenario: Identidad propia a medias

- **WHEN** se declara solo una de `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`
- **THEN** el arranque SHALL fallar nombrando la variable que falta

#### Scenario: Accionar una unidad no Quadlet

- **WHEN** se acciona una unidad que systemd conoce pero que no es una Quadlet reconocida
- **THEN** SHALL responder `404` con código `unit_not_found` sin llamar a `StartUnit`, `StopUnit` ni `RestartUnit`

#### Scenario: Logs de una unidad no Quadlet

- **WHEN** se piden los logs de una unidad que no es una Quadlet reconocida
- **THEN** SHALL responder `404` con código `unit_not_found` sin abrir el flujo

#### Scenario: Fake en release

- **WHEN** un binario de release arranca con `PODPOT_SYSTEMD=fake`
- **THEN** SHALL fallar como error de configuración; en tests y debug el fake SHALL seguir disponible

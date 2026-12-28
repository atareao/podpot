## ADDED Requirements

### Requirement: Acciones solo sobre Quadlets reconocidas

La capa de systemd SHALL comprobar que la unidad es una Quadlet reconocida —generada y con fichero de origen de Quadlet— antes de accionar: si no lo es, SHALL contestar la unidad como no encontrada (`unit_not_found`, `404`) sin llamar a `StartUnit`, `StopUnit` ni `RestartUnit`, aunque el gestor conozca la unidad. La comprobación SHALL vivir en la capa systemd —cliente D-Bus y doble fake con la misma regla— y no solo en la API, para que ningún llamador pueda accionar una unidad ajena a las Quadlets. El doble fake SHALL compilar solo en tests o debug: en release NO SHALL estar disponible como backend.

#### Scenario: Acción sobre unidad de escritorio o transitoria

- **WHEN** se acciona una unidad generada sin fichero de Quadlet o con fichero ajeno
- **THEN** la capa SHALL contestar `unit_not_found` sin pedir la operación al gestor

#### Scenario: Acción sobre Quadlet reconocida

- **WHEN** se acciona una unidad generada desde un fichero de Quadlet
- **THEN** la operación SHALL pedirse al gestor como hasta ahora

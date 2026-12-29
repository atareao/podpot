# systemd-dbus Specification

## MODIFIED Requirements

### Requirement: Acciones solo sobre Quadlets reconocidas

Solo SHALL accionarse lo descubierto en la raíz: la unidad SHALL
ser la esperada por un archivo descubierto en
`~/.config/containers/systemd` —o el directorio que resuelva la
configuración— y su procedencia SHALL casar con ese archivo. Una
unidad generada desde otra ruta SHALL contestarse como no
encontrada (`unit_not_found`, `404`) sin llamar a `StartUnit`,
`StopUnit` ni `RestartUnit`, aunque systemd la conozca; lo mismo
SHALL aplicar a pedir sus logs. Debajo, la capa de systemd SHALL
seguir comprobando que la unidad es una Quadlet reconocida —generada
y con fichero de origen de Quadlet— antes de accionar, con la misma
regla en el cliente D-Bus y en el doble fake, para que ningún
llamador pueda accionar una unidad ajena. El doble fake SHALL
compilar solo en tests o debug: en release NO SHALL estar disponible
como backend.

#### Scenario: Acción sobre unidad de otra ruta

- **WHEN** se acciona una unidad generada desde un archivo fuera de
  la raíz descubierta
- **THEN** SHALL contestarse `unit_not_found` sin pedir la operación
  al gestor

#### Scenario: Logs de unidad de otra ruta

- **WHEN** se piden los logs de esa unidad
- **THEN** SHALL contestarse `unit_not_found` sin abrir el flujo

#### Scenario: Acción sobre Quadlet descubierta

- **WHEN** se acciona la unidad de un archivo descubierto en la raíz
  con procedencia que casa
- **THEN** la operación SHALL pedirse al gestor como hasta ahora

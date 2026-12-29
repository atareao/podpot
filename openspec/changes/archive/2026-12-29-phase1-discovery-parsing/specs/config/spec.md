# Spec Delta

## MODIFIED Requirements

### Requirement: Directorio de quadlets

La configuración SHALL incluir la clave `PODPOT_QUADLET_DIR`, que indica
la raíz de descubrimiento y el directorio canónico donde se escriben
las quadlets nuevas. Cuando no esté definida, SHALL usar por defecto
`$HOME/.config/containers/systemd`. Definida expresamente, el valor
SHALL validarse como un directorio existente o el arranque SHALL
fallar nombrando la variable. Sin definir y con el directorio por
defecto ausente, el proceso SHALL arrancar con descubrimiento vacío y
error visible de directorio ausente: un usuario sin Quadlets todavía
no es un error de despliegue.

#### Scenario: Valor por defecto

- **WHEN** `PODPOT_QUADLET_DIR` no está definida
- **THEN** la raíz de descubrimiento y destino de escritura SHALL ser
  `$HOME/.config/containers/systemd`

#### Scenario: Valor explícito no es un directorio

- **WHEN** `PODPOT_QUADLET_DIR` apunta a una ruta que no es un
  directorio o que no existe
- **THEN** el arranque SHALL fallar nombrando `PODPOT_QUADLET_DIR`

#### Scenario: Directorio válido

- **WHEN** `PODPOT_QUADLET_DIR` apunta a un directorio existente
- **THEN** la aplicación SHALL usarlo como raíz de descubrimiento y
  destino de escritura de las quadlets nuevas

#### Scenario: Directorio por defecto ausente

- **WHEN** `PODPOT_QUADLET_DIR` no está definida y
  `$HOME/.config/containers/systemd` no existe
- **THEN** la configuración SHALL ser válida y el descubrimiento SHALL
  ser vacío con error visible de directorio ausente

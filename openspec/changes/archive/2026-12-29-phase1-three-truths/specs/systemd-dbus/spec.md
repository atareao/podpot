# systemd-dbus Specification

## ADDED Requirements

### Requirement: Lectura de unidades para el modelo

El cliente de systemd SHALL ofrecer una lectura para el modelo que
devuelva las unidades cargadas relevantes: las esperadas por los
archivos descubiertos, aunque no sean Quadlets reconocidas, y las
Quadlets generadas, con nombre, `LoadState`, estado activo, subestado,
`UnitFileState` y procedencia. La procedencia SHALL poder contrastarse
con el archivo descubierto para dar la unidad por suya o marcar
pendiente de daemon-reload. El listado viejo de Quadlets SHALL seguir
comportándose igual mientras conviva.

#### Scenario: Unidad esperada que no es Quadlet

- **WHEN** una unidad cargada lleva el nombre esperado por un archivo
  pero su procedencia no es ese archivo
- **THEN** la lectura SHALL devolverla para que el modelo enseñe el
  choque en vez de darla por ausente

#### Scenario: Unidad vieja tras cambiar ServiceName

- **WHEN** una Quadlet generada con la procedencia de un archivo lleva
  un nombre distinto del esperado
- **THEN** la lectura SHALL devolverla para marcar pendiente de
  daemon-reload

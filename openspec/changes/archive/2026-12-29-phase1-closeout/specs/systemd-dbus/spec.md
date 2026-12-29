## MODIFIED Requirements

### Requirement: Lectura de unidades para el modelo

El cliente de systemd SHALL ofrecer una lectura para el modelo que
devuelva las unidades cargadas relevantes: las esperadas por los
archivos descubiertos, aunque no sean Quadlets reconocidas, y las
Quadlets generadas, con nombre, `LoadState`, estado activo, subestado,
`UnitFileState` y procedencia. La procedencia SHALL poder contrastarse
con el archivo descubierto para dar la unidad por suya o marcar
pendiente de daemon-reload. Es la única lectura de conjunto del
puerto: NO SHALL existir un listado de Quadlets generadas como vía
de descubrimiento ni de gobierno, porque el descubrimiento es por
archivos en la raíz.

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

## REMOVED Requirements

### Requirement: Descubrimiento de quadlets

**Reason**: Descubrir por unidades generadas de cualquier ruta era el modelo anterior; el descubrimiento vigente escanea solo la raíz de archivos y la lectura para el modelo contrasta con systemd.
**Migration**: Usar la lectura de unidades para el modelo sobre lo descubierto en la raíz.

### Requirement: Nombre de fichero derivado de la procedencia

**Reason**: La identidad de cada entidad es el nombre de archivo que el descubrimiento y el modelo publican, no un basename derivado de la procedencia para el listado viejo.
**Migration**: Tomar el nombre de archivo de la instantánea del modelo.

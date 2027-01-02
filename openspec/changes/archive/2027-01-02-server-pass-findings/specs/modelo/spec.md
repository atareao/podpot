# modelo Specification

## MODIFIED Requirements

### Requirement: Referencias resueltas

Una referencia por archivo SHALL enlazar con la ficha del recurso
nombrado. Una referencia por nombre crudo que coincide con el nombre
real de un recurso declarado SHALL enlazar con su ficha, marcada por
nombre, con discrepancia por la dependencia systemd que no crea. Una
referencia que solo coincide con un objeto externo SHALL marcarse
externa. `Pod=` SHALL enseñarse como referencia no soportada. Una
referencia a archivo del sistema SHALL resolverse contra el disco
visible: `%h` y `~` con el HOME del despliegue, `%t` con su
directorio de ejecución, `%%` como porcentaje literal y relativos
contra la raíz de Quadlets; cualquier otro especificador, y `%h` o
`%t` sin el dato del despliegue que los expande, SHALL enseñarse no
accesible con su motivo, sin inventar el valor. La referencia SHALL
publicar ruta resuelta, ruta real si existe, si es editable, motivo
si no lo es, montaje exacto que falta cuando ni el directorio padre
existe, tamaño y fecha del destino. Lo accesible fuera de la raíz
SHALL enseñarse accesible; lo que existe y no es archivo regular
SHALL enseñarse no regular; lo ausente con padre existente SHALL
enseñarse roto; lo ausente sin padre SHALL enseñarse no accesible
con el montaje del padre en la misma ruta. Una referencia ambigua
SHALL marcarse en conflicto sin elegir candidato en silencio.

#### Scenario: Referencia por nombre crudo

- **WHEN** un servicio declara `Network=app` y el nombre real de
  `app.network` es `app`
- **THEN** la referencia SHALL enlazar con la ficha de la red,
  marcada por nombre y con su discrepancia

#### Scenario: Referencia a pod

- **WHEN** un servicio declara `Pod=app.pod`
- **THEN** la referencia SHALL aparecer como no soportada

#### Scenario: Ruta accesible fuera de la raíz

- **WHEN** un servicio declara un `EnvironmentFile=` absoluto fuera
  de la raíz que existe y es regular
- **THEN** la referencia SHALL enseñarse accesible y editable con su
  ruta resuelta y su ruta real

#### Scenario: Ruta fuera de montajes

- **WHEN** la ruta declarada no existe ni existe su directorio padre
  en el disco visible
- **THEN** la referencia SHALL enseñarse no accesible con el montaje
  exacto del padre, sin fingir que el archivo no existe

#### Scenario: Especificador no expandible

- **WHEN** la ruta declarada usa un especificador distinto de `%h`
  y `%t`, o usa `%t` sin directorio de ejecución conocido
- **THEN** la referencia SHALL enseñarse no accesible con el motivo y
  sin montaje inventado

#### Scenario: Montaje del directorio de ejecución

- **WHEN** el Quadlet propio declara `Volume=%t:%t` y el despliegue
  conoce su directorio de ejecución
- **THEN** la referencia SHALL resolverse a ese directorio sin
  discrepancia de no accesible

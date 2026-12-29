## MODIFIED Requirements

### Requirement: Referencias resueltas

Una referencia por archivo SHALL enlazar con la ficha del recurso
nombrado. Una referencia por nombre crudo que coincide con el nombre
real de un recurso declarado SHALL enlazar con su ficha, marcada por
nombre, con discrepancia por la dependencia systemd que no crea. Una
referencia que solo coincide con un objeto externo SHALL marcarse
externa. `Pod=` SHALL enseñarse como referencia no soportada. Una
referencia a archivo del sistema SHALL resolverse contra el disco
visible: `%h` y `~` con el HOME del despliegue, `%%` como porcentaje
literal y relativos contra la raíz de Quadlets; cualquier otro
especificador SHALL enseñarse no accesible con su motivo. La
referencia SHALL publicar ruta resuelta, ruta real si existe, si es
editable, motivo si no lo es, montaje exacto que falta cuando ni el
directorio padre existe, tamaño y fecha del destino. Lo accesible
fuera de la raíz SHALL enseñarse accesible; lo que existe y no es
archivo regular SHALL enseñarse no regular; lo ausente con padre
existente SHALL enseñarse roto; lo ausente sin padre SHALL enseñarse
no accesible con el montaje del padre en la misma ruta. Una
referencia ambigua SHALL marcarse en conflicto sin elegir candidato
en silencio.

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
- **THEN** la referencia SHALL enseñarse no accesible con el motivo y
  sin montaje inventado

### Requirement: Cambio pendiente de aplicar

La instantánea SHALL marcar servicio, recurso y tarjeta con
`pending_change`: estado `pending`, `unknown` o `none`, y tarjetas
y servicios afectados. Un servicio en marcha cuyo archivo o cuyo
referenciado editable es más nuevo que el arranque de su unidad
SHALL marcarse `pending` con la discrepancia `pending_apply`; si
corre y la fecha de arranque no se conoce, SHALL marcarse `unknown`
sin inventar; si no corre, SHALL marcarse `none`. Un recurso SHALL
marcarse según los servicios que lo usan y corren y según la fecha
de su archivo y de sus referenciados editables, listando todas las
tarjetas afectadas si es compartido; sin uso en marcha SHALL ser
`none`. La tarjeta SHALL agregar lo pendiente de sus servicios y
recursos referenciados. La comparación SHALL ser en segundos, como
la fecha que publica el modelo.

#### Scenario: Archivo más nuevo que el arranque

- **WHEN** un servicio corre y su archivo se guardó después de
  arrancar
- **THEN** servicio y tarjeta SHALL marcarse `pending` con la
  discrepancia explicada

#### Scenario: Referenciado más nuevo que el arranque

- **WHEN** un servicio corre y un archivo referenciado editable se
  guardó después de arrancar
- **THEN** servicio y tarjeta SHALL marcarse `pending` listando las
  afectadas, sin recarga de systemd de por medio

#### Scenario: Recurso compartido cambiado

- **WHEN** un recurso compartido es más nuevo que el arranque de
  los servicios que lo usan en varias tarjetas
- **THEN** el recurso SHALL listar todas las tarjetas afectadas

#### Scenario: Sin fecha de arranque

- **WHEN** un servicio corre y su fecha de arranque no se conoce
- **THEN** la marca SHALL ser `unknown`, sin inventar pendiente ni
  aplicado

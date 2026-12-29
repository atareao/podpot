## MODIFIED Requirements

### Requirement: Tarjetas por etiqueta y tarjeta propia

Las tarjetas SHALL agrupar `.container` solo por
`Label=podpot.stack=<nombre>`, clave fija y no configurable. Un
`.container` sin etiqueta SHALL obtener tarjeta propia nombrada por
su unidad, sin tarjeta común de no agrupados. Cada servicio y recurso
SHALL identificarse por su nombre de archivo. El estado agregado de
una tarjeta SHALL distinguir todo en marcha, todo parado, mezcla,
algún servicio fallido, discrepancia que impide actuar con seguridad
y estado desconocido por error de lectura; un agregado verde con un
servicio fallido dentro NO SHALL permitirse. Mover un servicio o
renombrar una tarjeta SHALL cambiar solo la etiqueta en el archivo:
la siguiente instantánea SHALL enseñar la agrupación nueva y lo que
corre SHALL seguir como estaba hasta su próximo reinicio.

#### Scenario: Dos servicios con la misma etiqueta

- **WHEN** dos `.container` llevan `Label=podpot.stack=atareao`
- **THEN** el modelo SHALL enseñar una tarjeta `atareao` con los dos
  servicios

#### Scenario: Servicio sin etiqueta

- **WHEN** un `.container` no lleva la etiqueta
- **THEN** SHALL aparecer en tarjeta propia, marcada como tal

#### Scenario: Agrupación nueva tras mover

- **WHEN** un servicio se mueve a otra tarjeta reescribiendo su
  etiqueta
- **THEN** la siguiente instantánea SHALL enseñarlo en la tarjeta
  destino sin que su contenedor se haya reiniciado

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
la fecha que publica el modelo. Mover o renombrar un servicio en
marcha SHALL marcarlo pendiente en su tarjeta destino, porque lo
que corre nació con la etiqueta anterior.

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

#### Scenario: Movido en marcha queda pendiente

- **WHEN** un servicio en marcha se mueve a otra tarjeta
- **THEN** SHALL enseñarse en la tarjeta destino marcado pendiente
  de aplicar hasta su próximo reinicio

## ADDED Requirements

### Requirement: Referencias de archivo accionables y editor de referenciado

La ficha de un servicio y la de un recurso SHALL enseñar sus
referencias de archivo con la ruta resuelta y su estado: si es
editable, acción de abrirla en el editor; si su destino es un
Quadlet descubierto, enlace a su editor de Quadlet; si no es
editable, el motivo y, cuando proceda, el montaje exacto que falta.
El editor de referenciado SHALL vivir en la ruta diferida del
editor, enseñar ruta y ruta real cuando hay enlace, avisar de que
guardar no valida con el generador ni recarga systemd ni reinicia
nada y de que quedará pendiente de aplicar, y NO SHALL nacer en solo
lectura por falta de generador. Conflicto con diferencia y tres
salidas, copias previas con restaurar confirmado y borrador de
reautenticación SHALL funcionar como en el editor de Quadlet. El
contenido NO SHALL viajar en la URL de la ruta del panel: la ruta
lleva entidad, clave y valor declarados.

#### Scenario: Abrir referenciado desde la ficha

- **WHEN** la ficha enseña un `EnvironmentFile=` accesible y se pulsa
  abrir
- **THEN** el editor SHALL precargarse con su texto y su huella tras
  la reautenticación que pida abrir

#### Scenario: No accesible con montaje

- **WHEN** la referencia queda fuera de los montajes visibles
- **THEN** la ficha SHALL enseñar el motivo y el montaje exacto que
  falta, sin acción de abrir

#### Scenario: Guardar referenciado marca pendiente

- **WHEN** se guarda un referenciado de un servicio en marcha
- **THEN** el editor SHALL decir que quedó guardado sin recarga y el
  modelo refrescado SHALL marcar pendiente la tarjeta afectada

## MODIFIED Requirements

### Requirement: Ficha con tres verdades

La ficha de un servicio y la de un recurso SHALL enseñar las tres
verdades: archivo y ruta, unidad esperada con su estado de carga y
actividad, y objeto real con su nombre y estado, incluidos los
tres nombres cuando difieren. SHALL enseñar imagen declarada,
política `AutoUpdate=` declarada en el servicio, referencias
resueltas —por nombre marcada como tal y de archivo accionables con
su ruta, motivo o montaje—, marca de cambio pendiente y
discrepancias con su explicación y acción posible. La ficha de un
recurso SHALL listar quién lo usa, con enlaces a las fichas de esos
servicios, y la referencia desde una tarjeta SHALL enlazar con la
ficha del recurso. La ficha SHALL listar las copias previas del
archivo con fecha y quién guardó, y restaurar SHALL pedir
confirmación diciendo qué se sustituye y que lo sustituido también
se copia. Logs y edición SHALL abrirse desde la ficha, con sus
guardas.

#### Scenario: Tres nombres distintos

- **WHEN** un servicio declara `ContainerName=` distinto del nombre
  por defecto
- **THEN** su ficha SHALL enseñar archivo, unidad y contenedor real

#### Scenario: Quién usa un recurso

- **WHEN** el usuario abre la ficha de un recurso usado por dos
  tarjetas
- **THEN** SHALL ver ambos usos y la marca de compartido con quién

#### Scenario: Restaurar desde la ficha

- **WHEN** el usuario restaura una copia previa desde la ficha
- **THEN** SHALL pedirse confirmación y la versión sustituida SHALL
  quedar copiada a su vez

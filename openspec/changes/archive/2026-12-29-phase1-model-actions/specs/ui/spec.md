# ui Specification

## MODIFIED Requirements

### Requirement: Acciones masivas por stack

Arrancar, parar y reiniciar una tarjeta SHALL actuar solo sobre sus
servicios, nunca sobre los recursos referenciados. Parar una tarjeta
SHALL pedir confirmación listando los servicios que se paran y
diciendo qué recursos compartidos se respetan. El resultado SHALL
enseñarse por servicio: un parcial NO SHALL resumirse como éxito.
La tarjeta propia protegida NO SHALL poder pararse en lote y su
reinicio SHALL avisar del corte del panel y pedir reautenticación
como la acción individual. Lo bloqueado SHALL desactivarse con su
motivo visible.

#### Scenario: Parar tarjeta con compartido

- **WHEN** el usuario para una tarjeta que referencia una red
  compartida
- **THEN** la confirmación SHALL listar los servicios y decir que la
  red compartida se respeta

#### Scenario: Resultado parcial enseñado

- **WHEN** un servicio falla y otro no al accionar la tarjeta
- **THEN** el aviso SHALL decir el desenlace de cada servicio sin
  resumirlo como éxito

### Requirement: Bloqueos dichos sin fingir

Lo que el modelo aún no acciona SHALL desactivarse diciendo por qué:
editar y borrar `.image` y `.build` hasta el PR 5, actuar sobre una
entidad bloqueada por discrepancia, con el archivo con errores o con
la unidad no cargada, y parar, editar o borrar la unidad propia de
podpot, cuyo reinicio SHALL pedir confirmación avisando del corte
del panel. Accionar un recurso compartido desde su ficha SHALL
pedir confirmación listando las tarjetas y servicios afectados.

#### Scenario: Recurso image sin edición todavía

- **WHEN** el usuario ve un recurso `.image`
- **THEN** editar y borrar SHALL estar desactivados con el motivo
  visible o en el aviso del control

#### Scenario: Recurso compartido accionado desde su ficha

- **WHEN** el usuario acciona un recurso que usan varias tarjetas
- **THEN** la confirmación SHALL listar las tarjetas y servicios
  afectados antes de ejecutar

# modelo Specification

## ADDED Requirements

### Requirement: Cambio pendiente de aplicar

La instantánea SHALL marcar servicio, recurso y tarjeta con
`pending_change`: estado `pending`, `unknown` o `none`, y tarjetas
y servicios afectados. Un servicio en marcha cuyo archivo es más
nuevo que el arranque de su unidad SHALL marcarse `pending` con la
discrepancia `pending_apply`; si corre y la fecha de arranque no se
conoce, SHALL marcarse `unknown` sin inventar; si no corre, SHALL
marcarse `none`. Un recurso SHALL marcarse según los servicios que
lo usan y corren, listando todas las tarjetas afectadas si es
compartido; sin uso en marcha SHALL ser `none`. La tarjeta SHALL
agregar lo pendiente de sus servicios y recursos referenciados. La
comparación SHALL ser en segundos, como la fecha que publica el
modelo.

#### Scenario: Archivo más nuevo que el arranque

- **WHEN** un servicio corre y su archivo se guardó después de
  arrancar
- **THEN** servicio y tarjeta SHALL marcarse `pending` con la
  discrepancia explicada

#### Scenario: Recurso compartido cambiado

- **WHEN** un recurso compartido es más nuevo que el arranque de
  los servicios que lo usan en varias tarjetas
- **THEN** el recurso SHALL listar todas las tarjetas afectadas

#### Scenario: Sin fecha de arranque

- **WHEN** un servicio corre y su fecha de arranque no se conoce
- **THEN** la marca SHALL ser `unknown`, sin inventar pendiente ni
  aplicado

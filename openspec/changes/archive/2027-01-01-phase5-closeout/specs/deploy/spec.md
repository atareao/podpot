# deploy Specification

## MODIFIED Requirements

### Requirement: Estado hecho de la fase 4 guardado

El escaparate SHALL decir consumo, terminal y limpieza
protegida como hechos, con sus guías presentes y
enlazadas desde ambos README, y el plan de la fase 4
archivado y enlazado. Ningún texto del escaparate SHALL
vender esas piezas como no hechas. La puerta de release
SHALL seguir anotada abierta hasta probar el ejemplo en
la máquina de Lorenzo y medir la ligereza allí.

#### Scenario: Consumo, terminal o limpieza vendidos como no hechos

- **WHEN** un README o `AGENTS.md` vende consumo,
  terminal o limpieza como pendiente o no hecho
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Guía o plan archivado ausente o sin enlazar

- **WHEN** falta una guía de la fase 4, falta
  `plans/PLAN-036-ARCHIVED.md` o un README no los enlaza
- **THEN** la comprobación de publicación SHALL fallar

## ADDED Requirements

### Requirement: Estado hecho de la fase 5 guardado

El escaparate SHALL decir Ajustes en HOME, política
`AutoUpdate=` gobernada, temporizador nativo gobernado,
comprobación sin descargar, actualización global y
periódica y vuelta atrás manual y automática como
hechos, con sus guías presentes y enlazadas desde ambos
README, y el plan de la fase 5 archivado y enlazado con
la puerta de release anotada abierta. Ningún texto del
escaparate SHALL vender esas piezas ni la fase 5 como
no hechas o en curso, ni la fase 6 —despliegue
especificado completo y bilingüismo— como hecha, ni la
release como autorizada. La puerta de release SHALL
seguir anotada abierta sin excepción hasta probar el
ejemplo en la máquina de Lorenzo, medir la ligereza allí
—también con la periódica armada, durante una
comprobación y con vigilancia en ventana— y obtener su
aprobación expresa.

#### Scenario: Fase 5 vendida como no hecha o en curso

- **WHEN** un README o `AGENTS.md` vende el gobierno del
  auto-update, la comprobación, la vuelta atrás o los
  Ajustes como pendiente, o la fase 5 como en curso
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Guía o plan archivado ausente o sin enlazar

- **WHEN** falta una guía de la fase 5, falta
  `plans/PLAN-037-ARCHIVED.md` o un README no los enlaza
- **THEN** la comprobación de publicación SHALL fallar

#### Scenario: Fase 6 o release vendidas como hechas

- **WHEN** el escaparate presenta el despliegue
  especificado completo, el bilingüismo o una release
  como estado hecho o autorizado
- **THEN** la comprobación de publicación SHALL fallar

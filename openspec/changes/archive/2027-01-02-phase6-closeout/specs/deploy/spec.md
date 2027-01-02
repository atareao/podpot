# deploy Specification

## MODIFIED Requirements

### Requirement: Estado hecho de la fase 5 guardado

El escaparate SHALL decir Ajustes en HOME, política
`AutoUpdate=` gobernada, temporizador nativo gobernado,
comprobación sin descargar, actualización global y
periódica y vuelta atrás manual y automática como
hechos, con sus guías presentes y enlazadas desde ambos
README, y el plan de la fase 5 archivado y enlazado con
la puerta de release anotada abierta. Ningún texto del
escaparate SHALL vender esas piezas ni la fase 5 como
no hechas o en curso, ni la release como autorizada.
La puerta de release SHALL seguir anotada abierta sin
excepción hasta probar el ejemplo en la máquina de
Lorenzo, medir la ligereza allí —también con la
periódica armada, durante una comprobación y con
vigilancia en ventana— y obtener su aprobación expresa.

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

## ADDED Requirements

### Requirement: Estado hecho de la fase 6 guardado

El escaparate SHALL decir las fases 0 a 6 cerradas en
`development` al fusionar el cierre, con el despliegue
completo, el generador gobernado, el diagnóstico
SELinux, la identidad propia automática, la
publicación preparada con botón de versión, el panel
entero bilingüe y las guías vivas bilingües como
hechos, con sus guías presentes y enlazadas desde
ambos README en su idioma, y el plan de la fase 6
archivado y enlazado con la puerta de release anotada
abierta. Ningún texto del escaparate SHALL vender esas
piezas ni la fase 6 como no hechas, en curso o con el
cierre pendiente, ni la release como hecha o
autorizada, ni la puerta como pasada. La puerta de
release SHALL seguir anotada abierta sin excepción
hasta probar el ejemplo completo en la máquina de
Lorenzo, medir la ligereza allí con todas sus
condiciones, rellenar la tabla y obtener su aprobación
expresa antes de `main` o release.

#### Scenario: Fase 6 vendida como pendiente

- **WHEN** un README o `AGENTS.md` vende el despliegue
  completo, el bilingüismo o la fase 6 como pendiente,
  en curso o con el cierre por hacer
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Release o puerta vendidas como hechas

- **WHEN** el escaparate presenta una release como
  publicada o autorizada, o la puerta de release como
  pasada o cruzada
- **THEN** la comprobación de publicación SHALL fallar

#### Scenario: Plan archivado ausente o sin enlazar

- **WHEN** falta `plans/PLAN-038-ARCHIVED.md`, un README
  no lo enlaza o el plan archivado no anota la puerta
  de release abierta
- **THEN** la comprobación de publicación SHALL fallar

## ADDED Requirements

### Requirement: Estado hecho de la fase 4 guardado

El escaparate SHALL decir consumo, terminal y limpieza
protegida como hechos, con sus guías presentes y
enlazadas desde ambos README, y el plan de la fase 4
archivado y enlazado. Ningún texto del escaparate SHALL
vender esas piezas como no hechas ni la fase 5
—gobierno del auto-update, comprobación, vuelta atrás
y Ajustes— como hecha. La puerta de release SHALL
seguir anotada abierta hasta probar el ejemplo en la
máquina de Lorenzo y medir la ligereza allí.

#### Scenario: Consumo, terminal o limpieza vendidos como no hechos

- **WHEN** un README o `AGENTS.md` vende consumo,
  terminal o limpieza como pendiente o no hecho
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Guía o plan archivado ausente o sin enlazar

- **WHEN** falta una guía de la fase 4, falta
  `plans/PLAN-036-ARCHIVED.md` o un README no los enlaza
- **THEN** la comprobación de publicación SHALL fallar

#### Scenario: Fase 5 vendida como hecha

- **WHEN** el escaparate presenta el gobierno del
  auto-update, la comprobación, la vuelta atrás o los
  Ajustes como estado hecho
- **THEN** la comprobación de publicación SHALL fallar

# Proposal

## Why

La fase 4 ya entregó consumo que solo muestrea si se
mira, terminal solo dentro del contenedor y limpieza
protegida por referencias en los PR #104, #105, #106,
#107 y #109. Queda el cierre documental: que el
escaparate diga ese estado sin venderlo como pendiente,
que lo que falta siga nombrado por fase y que el plan
quede archivado con la puerta de release abierta. La
fase 5 no se adelanta.

## What Changes

- README EN/ES y `AGENTS.md` en estado hecho: fases 0 a
  4 cerradas en `development` al fusionar este PR,
  consumo, terminal y limpieza como hechos con sus guías
  enlazadas, y lo que falta nombrado por fase —gobierno
  del auto-update, comprobación, vuelta atrás y Ajustes
  fase 5; despliegue especificado completo y bilingüismo
  fase 6—.
- Barrido de restos y promesas torcidas de la fase:
  nada que venda consumo, terminal o limpieza como
  pendiente, externos sin salida, consumo como recuento
  o limpieza por prune; los documentos históricos de
  fases anteriores se dejan como historia de su fase.
- Guardas nuevas en `scripts/check-publication.sh`:
  guías de consumo, terminal y limpieza presentes y
  enlazadas desde ambos README, plan de la fase 4
  archivado y enlazado, y frases concretas que vendan
  esas piezas como no hechas o la fase 5 como hecha,
  con prueba negativa.
- `plans/PLAN-036.md` archivado como
  `plans/PLAN-036-ARCHIVED.md` con criterios de salida
  comprobados uno a uno y la puerta de release anotada
  abierta con sus elementos nuevos.
- Sin subida de versión: sigue 0.3.1 y la minor por las
  rupturas va con la release aprobada. Sin código nuevo
  salvo resto sin consumidor que el barrido destape.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `deploy`: la línea base de publicación guarda también
  el estado hecho de la fase 4 y el plan archivado.

## Impact

- Solo documentación, plan archivado y comprobación de
  publicación. Sin API, sin frontend y sin workflows.
- Fuera, con su fase: gobierno del auto-update,
  comprobación, vuelta atrás y Ajustes fase 5;
  despliegue especificado completo y bilingüismo fase 6.
- Puerta de release abierta, sin excepción: ejemplo
  probado en la máquina de Lorenzo —`%h`/`%t`, generador
  montado contra su Podman real, journal montado leído
  de verdad, consumo y terminal contra su Podman real,
  limpieza sin tocar lo referenciado en su casa—,
  ligereza medida en reposo y mirando con el colector
  despierto, tabla de `docs/ligereza.md` rellenada y
  aprobación expresa antes de `main` o release.

# Proposal

## Why

La fase 5 ya entregó Ajustes y estado en HOME con el
webhook mudado, política `AutoUpdate=` gobernada,
temporizador nativo gobernado, comprobación sin
descargar, actualización global y periódica y vuelta
atrás manual y automática en los PR #111, #112, #113,
#114, #116, #117 y #118. Queda el cierre documental:
que el escaparate diga ese estado sin venderlo como
pendiente, que lo que falta siga nombrado por fase y
que el plan quede archivado con la puerta de release
abierta. La fase 6 no se adelanta y cerrar la fase no
autoriza `main` ni release.

## What Changes

- README EN/ES y `AGENTS.md` en estado hecho: fases 0 a
  5 cerradas en `development` al fusionar este PR,
  gobierno del auto-update, comprobación, actualización
  global y periódica, vuelta atrás manual y automática
  y Ajustes como hechos con sus guías enlazadas, y lo
  que falta nombrado por fase —despliegue especificado
  completo y bilingüismo fase 6—.
- Barrido de restos y promesas torcidas de la fase:
  nada que venda esas piezas como pendientes o que
  lleguen después, textos de PR en local o cierre
  pendiente corregidos, y specs vigentes que aún
  contradicen lo construido alineadas; los documentos
  históricos de fases anteriores se dejan como historia
  de su fase.
- Guardas nuevas en `scripts/check-publication.sh`:
  guías de la fase 5 presentes y enlazadas desde ambos
  README, plan de la fase archivado y enlazado con la
  puerta anotada, y frases concretas que vendan la
  fase 5 como no hecha o en curso, la fase 6 como
  hecha o la release como autorizada, con prueba
  negativa. La guarda que prohibía vender la fase 5
  como cerrada se retira: cerrada es ahora el estado.
- `plans/PLAN-037.md` archivado como
  `plans/PLAN-037-ARCHIVED.md` con criterios de salida
  comprobados uno a uno y la puerta de release anotada
  abierta con sus elementos de la fase.
- Sin subida de versión: sigue 0.3.1 y la minor por las
  rupturas va con la release aprobada. Sin código nuevo
  salvo resto sin consumidor o comentario torcido que
  el barrido destape.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `deploy`: la línea base de publicación guarda también
  el estado hecho de la fase 5 y el plan archivado, y
  deja de prohibir venderla como hecha.
- `config`: `PODPOT_WEBHOOK_URL` queda como semilla
  heredada de Ajustes, no como vía hasta que existan.
- `ui`: la plantilla de creación aplica el defecto de
  Ajustes y la página de Ajustes ya lo dice; fuera los
  escenarios de la era anterior a la fase 5.

## Impact

- Solo documentación, plan archivado, specs alineadas y
  comprobación de publicación. Sin API, sin frontend y
  sin workflows.
- Fuera, con su fase: despliegue especificado completo
  y bilingüismo fase 6.
- Puerta de release abierta, sin excepción: ejemplo
  probado en la máquina de Lorenzo —`%h`/`%t`, generador
  montado contra su Podman real, journal montado leído
  de verdad, consumo y terminal contra su Podman real,
  limpieza sin tocar lo referenciado en su casa, ajustes
  persistidos en su HOME, temporizador contra su systemd
  real, comprobación contra sus registros, vuelta atrás
  contra su Podman real y limpieza sin ofrecer la
  anterior protegida—, ligereza medida allí en reposo,
  mirando, con la periódica armada, durante una
  comprobación y con vigilancia en ventana, tabla de
  `docs/ligereza.md` rellenada y aprobación expresa
  antes de `main` o release.

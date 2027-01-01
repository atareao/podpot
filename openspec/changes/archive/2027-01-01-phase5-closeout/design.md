# Design

## Contexto

Las guías de la fase 5 ya existen y los README ya las
enlazan desde sus PR. Lo que queda torcido es el estado
de fase: `AGENTS.md` dice fase 5 en curso con el PR 7
hecho en local, los README cierran solo las fases 0 a 4
y dicen que la ventana automática empezará a mandar, las
cabeceras de las guías nombran el cierre como PR 8
pendiente, el plan del repo sigue sin archivar con el
PR 7 pendiente de subida y el cierre pendiente, y la
comprobación de publicación guarda la fase 5 a trozos,
incluida la guarda que prohíbe venderla como cerrada.
El barrido destapa además specs vigentes de eras
anteriores que contradicen lo construido: la plantilla
que no escribe `AutoUpdate=`, el escenario de Ajustes
que aún no aplica el defecto y la variable del webhook
como vía hasta que existan Ajustes.

## Decisiones

- **Frases concretas, no palabras sueltas.** Las guardas
  nuevas siguen el molde de las fases anteriores: frases
  de estado que venden la fase 5 como no hecha o en
  curso, la fase 6 como hecha o la release como
  autorizada, más presencia y enlace de las guías y del
  plan archivado con la puerta anotada. La historia
  puede nombrar la fase sin prometerla.
- **La guarda vieja se invierte, no se apila.** La que
  prohibía vender la fase 5 como cerrada y las que
  prohibían vender sus piezas como hechas se retiran o
  se reescriben; dejarlas haría imposible el estado
  hecho que este cierre declara.
- **Históricos intactos.** Los documentos de feature y
  migración de fases anteriores describen lo que su fase
  no entregaba; reescribirlos falsearía la historia. El
  barrido corrige solo escaparate vigente: README,
  `AGENTS.md`, guías vivas, specs vigentes y comentarios
  de código.
- **Criterios comprobados, no copiados.** El plan
  archivado marca cada criterio de salida con la
  evidencia que lo sostiene —PR fusionado, guía o CI— y
  deja la puerta de release abierta con sus elementos.
  Lo que solo la máquina de Lorenzo puede probar se dice
  como pendiente de la puerta, no como hecho.
- **Sin versión nueva.** Sigue 0.3.1; la minor por las
  rupturas acumuladas va con la release aprobada, como
  en los cierres anteriores.
- **Hueco funcional no se tapa.** Si el barrido destapa
  un resto sin consumidor se retira entero con sus
  tests; si destapa un hueco funcional queda escrito en
  el plan archivado y en el informe, sin taparlo aquí.

## Riesgos

- Una guarda demasiado ancha puede fallar por historia
  legítima; se acota a frases de estado del escaparate.
- Decir fase cerrada antes de fusionar este PR sería
  vender humo: el texto dice cerrada en `development`
  al fusionar el cierre, como en fases anteriores.

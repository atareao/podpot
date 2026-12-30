# Design

## Contexto

Las guías de consumo, terminal y limpieza ya existen y
los README ya las enlazan desde sus PR. Lo que queda
torcido es el estado de fase: `AGENTS.md` dice fase 4 en
curso con el PR 5 hecho en local, los README cierran
solo las fases 0 a 3 y no enlazan el plan archivado de
la fase 4, y el plan del repo sigue sin archivar con el
PR 5 en local y el PR 6 pendiente. La comprobación de
publicación guarda las fases 0 a 3 y nada de la 4.

## Decisiones

- **Frases concretas, no palabras sueltas.** Las guardas
  nuevas siguen el molde de las fases anteriores: frases
  de estado que venden consumo, terminal o limpieza como
  no hechos, o la fase 5 como hecha, más presencia y
  enlace de las tres guías y del plan archivado. La
  historia puede nombrar la fase 4 sin prometerla.
- **Históricos intactos.** Los documentos de feature y
  migración de fases anteriores describen lo que su fase
  no entregaba; reescribirlos falsearía la historia. El
  barrido corrige solo escaparate vigente: README,
  `AGENTS.md`, guías vivas y comentarios de código.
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

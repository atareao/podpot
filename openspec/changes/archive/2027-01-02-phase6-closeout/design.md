# Design

## Contexto

Las piezas de la fase 6 ya existen y los README ya
las enlazan desde sus PR. Lo que queda torcido es el
estado de fase: los README cierran solo las fases 0 a
5 y dicen la 6 en curso con solo el cierre pendiente,
`AGENTS.md` dice la fase 6 en curso con el PR 6 hecho
en local y el cierre por hacer, el plan del repo sigue
sin archivar con el PR 6 en local y el cierre
pendiente, la comprobación de publicación prohíbe
vender el cierre como hecho y la spec de despliegue
prohíbe vender el bilingüismo y el cierre como hechos.
El barrido destapa además notas de idioma caducadas
tras enlaces que ya van a la gemela inglesa y el
enlace del panel a la guía de publicación fijo en
español, anotado en el PR 6 para este cierre.

## Decisiones

- **Frases concretas, no palabras sueltas.** Las
  guardas nuevas siguen el molde de las fases
  anteriores: frases de estado que venden la fase 6
  como pendiente o en curso, la release como hecha o
  autorizada o la puerta como pasada, más presencia y
  enlace del plan archivado con la puerta anotada. La
  historia puede nombrar la fase sin prometerla.
- **La guarda vieja se invierte, no se apila.** Las que
  prohibían vender el cierre de la fase 6 como hecho
  se retiran o se reescriben; dejarlas haría imposible
  el estado hecho que este cierre declara. Las que
  prohíben vender la release o la puerta como hechas
  se quedan y se refuerzan.
- **Enlace del panel por idioma: sí, mínimo.** El
  contexto de idioma ya expone el idioma efectivo, así
  que el enlace al procedimiento apunta a la gemela
  del idioma enseñado sin clave nueva ni ruta nueva.
  Se afirma el destino en los tests en español y en
  inglés que ya recorren esa sección. Es el único
  código de producto del cierre.
- **Históricos intactos.** Los documentos de feature,
  migración y diseño interno describen lo que su fase
  no entregaba; reescribirlos falsearía la historia.
  El barrido corrige solo escaparate vigente: README,
  `AGENTS.md`, guías vivas, specs vigentes y el enlace
  del panel.
- **Criterios comprobados, no copiados.** El plan
  archivado marca cada criterio de salida con la
  evidencia que lo sostiene —PR fusionado, guía, cifra
  de CI o guarda— y deja la puerta de release abierta
  como único criterio sin marcar, con todos sus
  elementos. Lo que solo la máquina de Lorenzo puede
  probar se dice pendiente de la puerta, no hecho.
- **Sin versión nueva.** Sigue 0.3.1; la minor por las
  rupturas acumuladas va con la release aprobada tras
  la puerta, como en los cierres anteriores.
- **Hueco funcional no se tapa.** Si el barrido
  destapa un resto sin consumidor se retira entero con
  sus tests; si destapa un hueco funcional queda
  escrito en el plan archivado y en el informe, sin
  taparlo aquí.

## Riesgos

- Una guarda demasiado ancha puede fallar por historia
  legítima; se acota a frases de estado del escaparate.
- Decir fase cerrada antes de fusionar este PR sería
  vender humo: el texto dice cerradas en `development`
  al fusionar el cierre, como en fases anteriores.
- El frontend no se ejecuta en local por falta de pnpm
  y `node_modules`: el enlace por idioma se revisa a
  mano y lo verifica CI con la suite completa.

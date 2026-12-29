# Design

## Contexto

Tras el PR 5, la escritura tipada ya no existe: crear y
editar son texto entero por el pipeline seguro, mover y
renombrar reescriben solo la etiqueta y borrar va por capas
con plan. Lo que queda del mundo tipado es un nombre: el tipo
que lee la definición para la ficha de inspección se sigue
llamando borrador y conserva piezas de cuando era el cuerpo
de escritura —deserialización con campos desconocidos
rechazados y resolución de fichero y unidad—. Ningún
consumidor de producción usa esas piezas; solo sus tests.

## Decisiones

- El tipo pasa a llamarse definición leída y pierde la
  deserialización y los resolvedores de escritura. La ficha
  sigue publicando los mismos campos con la misma forma: es
  retirada interna, no cambio de contrato. Los tests que
  probaban la cara de escritura se retiran con ella; los que
  prueban la lectura y la identidad por nombre de fichero se
  quedan, reapuntados a la identidad que sí vive.
- Las specs vigentes de creación y edición ya describen el
  pipeline seguro y no prometen render tipado: el delta de
  este change añade a `editor` el requisito de que no queda
  vía de escritura por campos modelados, para que la
  retirada sea verificable y no solo costumbre.
- La comprobación de publicación gana guardas concretas de
  la fase, en el molde de la fase 1: frases de estado en los
  README —la fase 2 cerrada y el plan archivado enlazado—,
  la guía del editor presente y enlazada, y la ausencia de
  promesas del formulario provisional o de la guarda
  canónica como vigentes. Se guardan frases, no palabras
  sueltas: la historia puede nombrar lo retirado.
- El plan del repo se archiva renombrado, nunca borrado, con
  el checklist cerrado, los criterios de salida comprobados
  contra el código de hoy y la puerta de release anotada
  como abierta con su elemento nuevo: el generador montado
  probado contra el Podman real de Lorenzo.

## Huecos resueltos con criterio

- El documento de cierre de fase sigue el molde de
  `docs/FEATURE-004-phase1-model.md` como
  `docs/FEATURE-005-phase2-editor.md`: qué entrega PR a PR,
  qué no entrega con su fase y la puerta de release.
- Donde un documento viejo describe lo que ya no es y aún no
  lleva nota de histórico, se le añade la nota en vez de
  reescribirlo: la historia se marca, no se falsifica.

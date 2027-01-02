# Proposal

## Why

El PR 5 de la fase 6 dejó el panel entero bilingüe y
dijo que las guías seguían en español hasta este PR 6.
Quien llega en inglés instala desde el README, pero la
guía de despliegue, el riesgo del socket, la
publicación preparada y el resto de guías vivas solo
existen en español: la puerta está traducida y la casa
no.

## What Changes

- README en inglés como puerta principal con la versión
  en español enlazada, en estado hecho de este PR sin
  vender el cierre de la fase ni la release.
- Guías vivas en ambos idiomas: cada guía viva con su
  gemela inglesa enlazada al principio de ambas, y
  paridad guardada por la comprobación de publicación
  —gemela ausente, enlace entre gemelas ausente o
  secciones que no casan en número ponen la publicación
  en rojo, con prueba negativa—.
- Documentos históricos e internos solo en español con
  nota de archivo, sin fingirlos bilingües: traducir el
  archivo entero es volumen sin lector, decisión 8 del
  plan.
- Enlaces desde el README y el ejemplo a la guía en su
  idioma, sin enlaces muertos dentro del repo.
- Guardas de publicación del estado hecho con prueba
  negativa doble: vender el cierre como hecho falla y
  vender las guías como pendientes también.

## Capabilities

### Modified Capabilities

- `idiomas`: documentación bilingüe con paridad
  guardada e históricos dichos como tales.

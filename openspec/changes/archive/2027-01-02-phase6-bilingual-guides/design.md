# Design

## Decisiones del plan aplicadas

La 8 —puerta y guías vivas en ambos idiomas,
históricos solo en español con nota de histórico— y la
14 en lo que toca: ninguna salida nueva, cero
telemetría y la versión solo al pulsar, dichos igual en
ambos idiomas.

## Qué es guía viva y qué es archivo

Guías vivas son las de uso vigente creadas como guía
de su PR en las fases 2 a 6, agrupadas por las áreas
de la decisión 8 —despliegue, ajustes, editor seguro,
logs, limpieza, actualizaciones, vuelta atrás, webhook
y ligereza— más las que esas áreas arrastran para no
dejar una zona a medias: publicación, trabajos de
acción, Down, Build, Update manual, últimas acciones,
consumo y terminal. La lista cerrada vive en la guarda
de publicación; añadir una guía viva sin gemela pone
la publicación en rojo.

El resto —documentos de feature superados, migraciones
de fase y notas internas de diseño anteriores a la
especificación— queda solo en español con nota de
archivo al principio. No se reescribe su contenido:
traducir no es mejorar en silencio, y si una guía viva
dice algo torcido se corrige en ambos idiomas o se
anota.

## Convención de gemelas

La guía española conserva su nombre y la inglesa es
su gemela con sufijo de idioma, como el README:
`docs/despliegue.md` y `docs/despliegue.en.md`. Cada
una enlaza la otra al principio. La paridad guardada
es de existencia, enlace mutuo y número de secciones:
la traducción es fiel al contenido vigente, sin
prometer en un idioma lo que el otro no promete —la
puerta de release, el workflow de release sin aplicar
y lo no probado en la máquina de Lorenzo se dicen
igual en ambos—.

## Huecos resueltos con criterio

- El panel enlaza la guía de publicación en español
  desde actualizaciones; enlazar por idioma de panel
  exige tocar frontend y este PR no toca código de
  producto salvo enlaces. Se enlaza la gemela inglesa
  desde la propia guía y el README en inglés; el
  enlace del panel por idioma queda anotado para el
  cierre si merece la pena, sin venderlo hecho.
- La paridad de secciones cuenta encabezados de nivel
  dos en adelante; el título y la nota de gemela no
  cuentan, para que la guarda mida contenido y no
  andamio.

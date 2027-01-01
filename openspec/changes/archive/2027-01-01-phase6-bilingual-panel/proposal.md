# Proposal

## Why

El PR 4 de la fase 6 dejó los cimientos de traducción
con el shell, la principal sin tarjetas y Ajustes
bilingües, y dijo que el resto seguía en español hasta
este PR 5. Tarjetas y ficha, editor, crear, limpieza,
actualizaciones, terminal y diálogos enseñan hoy textos
incrustados en español: recorrer el panel en inglés
enseña una mezcla que no es bilingüismo, es andamio.

## What Changes

- Extracción y traducción de todas las zonas que
  quedan, con diccionarios por idioma y zona nuevos y
  paridad tipada como en el PR 4: clave ausente o
  sobrante no compila, texto vacío o parámetros que no
  casan fallan en el test de paridad.
- Errores de usuario traducidos por código en todo el
  panel, con el mensaje del servidor como respaldo;
  mensajes compuestos del servidor tal cual como
  respaldo y salida cruda de las herramientas nunca
  traducida, marcada como tal.
- Fechas, números, unidades y plurales por idioma en
  todo lo extraído, sin cambiar el dato.
- Suite existente verde en español por defecto sin
  debilitar aserciones y tests nuevos en inglés para
  las zonas grandes: tarjeta y ficha, editor, limpieza
  y actualizaciones.
- Presupuesto de chunk de idioma guardado como en el
  PR 4; si los diccionarios crecen past el presupuesto,
  se dice con la cifra y se ajusta con motivo escrito,
  no en silencio. Solo el diccionario propio va al
  chunk de idioma.
- Guardas de publicación del estado hecho con prueba
  negativa: vender el panel entero bilingüe como
  pendiente o la documentación bilingüe como hecha
  falla.

## Capabilities

### Modified Capabilities

- `idiomas`: panel entero bilingüe, errores por código
  en todo el panel y barrido de textos sin clave.
- `ui`: todas las zonas enseñadas en el idioma elegido.
- `bundle`: presupuesto de idioma con los diccionarios
  enteros medidos en CI.

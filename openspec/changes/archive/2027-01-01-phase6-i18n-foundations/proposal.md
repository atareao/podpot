# Proposal

## Why

Los PR 1 a 3 de la fase 6 dejaron el despliegue
completo, el generador gobernado con identidad
automática y la publicación preparada, pero el panel
sigue solo en español: textos incrustados, sin archivos
de traducción, sin selector y sin preferencia de idioma
en Ajustes. Extraer el panel entero sin mecanismo sería
excavar dos veces. Este PR 4 construye los cimientos
bilingües de punta a punta en una zona acotada —shell,
pantalla principal sin las tarjetas y página de Ajustes
entera— con su peso medido, y dice que el resto sigue en
español hasta el PR 5.

## What Changes

- Mecanismo de traducción propio, sin librería pesada:
  diccionarios español e inglés por zona, claves
  estables en inglés, interpolación con parámetros
  nombrados y plurales por clave. Una clave que falta
  en un idioma es error de tipos y de test, no hueco en
  pantalla. Cada diccionario viaja en su chunk
  diferido por idioma, con presupuesto medido en CI.
- Preferencia `language` en Ajustes, guardada en HOME
  como el resto: automático según el navegador en el
  nacimiento, español o inglés expresos. Selector en la
  cabecera y campo en Ajustes mandando sobre la misma
  preferencia, aplicada al instante sin reiniciar ni
  recargar, con origen enseñado y degradado dicho si no
  se puede guardar. Sin cookie separada que divergir.
- Shell bilingüe entero: cabecera, navegación, sesión y
  portada, pantalla principal sin las tarjetas
  —recuentos, últimas acciones y zona de despliegue— y
  página de Ajustes entera, con locale de Ant Design y
  fechas y números por idioma. Errores de usuario de
  esa zona traducidos por código; el mensaje del
  servidor queda como respaldo y la salida cruda de las
  herramientas se enseña tal cual.
- Guardas de publicación del estado hecho con prueba
  negativa: vender los cimientos como pendientes o el
  panel entero bilingüe como hecho falla.

## Capabilities

### New Capabilities

- `idiomas`: mecanismo propio, diccionarios por zona e
  idioma, selector y preferencia aplicada sin reiniciar.

### Modified Capabilities

- `ajustes`: preferencia de idioma persistente con
  origen y degradado dicho.
- `api-shell`: ruta acotada de idioma tras el gate y la
  guarda CSRF, sin reautenticación.
- `bundle`: chunk diferido por idioma con presupuesto.
- `registros`: cambio de idioma registrado sin secretos.
- `ui`: shell y Ajustes bilingües sin vender el panel
  entero.

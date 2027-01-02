# idiomas Specification

## MODIFIED Requirements

### Requirement: Panel entero bilingüe sin vender la documentación

El panel entero SHALL enseñarse en el idioma elegido:
cabecera, navegación, sesión y portada, pantalla
principal con tarjetas y ficha, editor, crear,
limpieza, actualizaciones, ajustes, terminal,
diálogos, estados vacíos, motivos de bloqueo y
avisos, con locale de Ant Design y fechas, números y
unidades por idioma sin cambiar el dato. Recorrer el
panel en inglés SHALL no enseñar texto en español que
no sea dato —nombre, ruta, digest— o salida cruda de
herramienta marcada como tal, y en español SHALL verse
como antes de la extracción. Los errores de usuario de
todo el panel SHALL traducirse por código con el
mensaje del servidor como respaldo, y la salida cruda
de las herramientas SHALL enseñarse tal cual. La
documentación bilingüe SHALL decirse en curso hasta su
PR, sin venderse hecha.

#### Scenario: Recorrer el panel en inglés

- **WHEN** el idioma elegido es inglés y se recorren
  tarjetas, ficha, editor, limpieza, actualizaciones
  y diálogos
- **THEN** cada texto de usuario SHALL salir en inglés
  y solo el dato y la salida cruda marcada SHALL
  conservar su forma original

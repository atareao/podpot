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
documentación bilingüe y el cierre de la fase 6 SHALL
decirse hechos solo con las guías vivas emparejadas,
la paridad guardada y el plan archivado, sin vender la
release ni la puerta como pasada. El enlace del panel
a una guía viva SHALL seguir el idioma del panel
cuando la guía exista en ese idioma.

#### Scenario: Recorrer el panel en inglés

- **WHEN** el idioma elegido es inglés y se recorren
  tarjetas, ficha, editor, limpieza, actualizaciones
  y diálogos
- **THEN** cada texto de usuario SHALL salir en inglés
  y solo el dato y la salida cruda marcada SHALL
  conservar su forma original

#### Scenario: Enlace a guía en el idioma del panel

- **WHEN** el panel se enseña en inglés y se sigue el
  enlace al procedimiento de actualización y vuelta
  atrás de podpot
- **THEN** el destino SHALL ser la gemela inglesa de la
  guía de publicación, y en español la española

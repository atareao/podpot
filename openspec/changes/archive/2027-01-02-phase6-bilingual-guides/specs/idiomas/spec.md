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
documentación bilingüe SHALL decirse hecha solo con
las guías vivas emparejadas y la paridad guardada, sin
vender el cierre de la fase ni la release.

#### Scenario: Recorrer el panel en inglés

- **WHEN** el idioma elegido es inglés y se recorren
  tarjetas, ficha, editor, limpieza, actualizaciones
  y diálogos
- **THEN** cada texto de usuario SHALL salir en inglés
  y solo el dato y la salida cruda marcada SHALL
  conservar su forma original

### Requirement: Documentación bilingüe con paridad guardada

El README en inglés SHALL ser la puerta principal con
la versión en español enlazada, y cada guía viva
SHALL tener su gemela en el otro idioma enlazada al
principio de ambas. La comprobación de publicación
SHALL fallar si una guía viva existe sin gemela, si
falta el enlace entre gemelas o si el número de
secciones no casa entre idiomas. Los documentos
históricos e internos SHALL quedarse solo en español
con nota de archivo, sin fingirse bilingües. Ningún
idioma SHALL prometer lo que el otro no promete: la
puerta de release abierta, el workflow de release sin
aplicar y lo no probado en la máquina de Lorenzo se
dicen igual en ambos.

#### Scenario: Guía viva sin gemela

- **WHEN** una guía viva se añade o se queda sin su
  gemela en el otro idioma
- **THEN** la comprobación de publicación SHALL fallar
  nombrando la guía, antes de vender paridad

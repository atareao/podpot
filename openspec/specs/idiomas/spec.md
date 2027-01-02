# idiomas Specification

## Purpose
Traducción del panel a español e inglés con mecanismo propio y preferencia guardada.

## Requirements

### Requirement: Mecanismo propio con paridad guardada

La traducción SHALL ser un mecanismo propio sin
librería pesada: diccionarios español e inglés por
zona, claves estables en inglés, interpolación con
parámetros nombrados y plurales por clave. Una clave
que falte o sobre en un idioma, un texto vacío o
parámetros que no casen entre idiomas SHALL ser error
de tipos o de test en CI, nunca hueco ni clave cruda
en pantalla.

#### Scenario: Clave sin traducción

- **WHEN** una clave existe en español y no en inglés
- **THEN** la comprobación de tipos o el test de
  paridad SHALL fallar antes de llegar a pantalla

### Requirement: Selector y preferencia única

La preferencia de idioma SHALL vivir en Ajustes con
valores automático, español e inglés; el automático
SHALL resolver por el navegador solo como nacimiento.
El selector de la cabecera y el campo de Ajustes
SHALL mandar sobre la misma preferencia guardada,
aplicada al instante sin reiniciar ni recargar, con
origen enseñado. Sin sesión o con Ajustes en solo
lectura, el selector SHALL enseñarse desactivado con
el motivo, sin fingir persistencia ni cookie separada.

#### Scenario: Cambiar en la cabecera

- **WHEN** se elige inglés en la cabecera con sesión y
  Ajustes escribible
- **THEN** el shell SHALL repintar en inglés al
  instante y la elección SHALL seguir vigente tras
  reiniciar, con origen archivo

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

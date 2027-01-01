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
documentación bilingüe SHALL decirse en curso hasta su
PR, sin venderse hecha.

#### Scenario: Recorrer el panel en inglés

- **WHEN** el idioma elegido es inglés y se recorren
  tarjetas, ficha, editor, limpieza, actualizaciones
  y diálogos
- **THEN** cada texto de usuario SHALL salir en inglés
  y solo el dato y la salida cruda marcada SHALL
  conservar su forma original
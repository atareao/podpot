# Design

## Decisiones del plan aplicadas

La 9 —archivos por idioma y por zona, claves estables
en inglés, paridad como error de CI—, la 10 —idioma en
Ajustes y selector en la cabecera sobre la misma
preferencia, automático solo en el nacimiento—, la 11
—traducción en casa sin librería pesada, diccionario
diferido por idioma y presupuesto medido en CI—, la 12
en la zona de este PR —errores por código con el
mensaje del servidor como respaldo y salida cruda
marcada tal cual—, la 13 —fechas y números por idioma
sin cambiar el dato— y la 14 —cambiar idioma no pide
reautenticación y queda registrado—.

## Mecanismo propio acotado

Diccionarios por zona en `frontend/src/i18n/es/` y
`frontend/src/i18n/en/`: `shell`, `home`, `settings` y
`errors`. El diccionario español define la forma; el
inglés se tipa contra ella, así una clave que falta o
sobra en inglés no compila, y un test de paridad
comprueba además que ningún texto queda vacío y que
los parámetros nombrados coinciden entre idiomas.

La función de traducción interpola parámetros
nombrados entre llaves y resuelve plurales con las
formas `one` y `other` de la propia clave, elegidas
por `Intl.PluralRules` del idioma vigente. No hay
motor de mensajes: dos idiomas y textos de la casa no
piden más, y si el PR 5 lo tuerce se para y se propone
librería con su peso medido, como dice el plan.

Cada idioma carga en diferido: el proveedor importa el
diccionario y el locale de Ant Design del idioma
efectivo, y Vite los agrupa en `locale-es` o
`locale-en`, fuera de la primera carga. Al cambiar, el
diccionario anterior sigue en pantalla hasta que el
nuevo llega; en el nacimiento, la marca y una carga
breve. El presupuesto es de 96 KiB raw por chunk de
idioma, guardado en el test de bundle junto al de la
terminal: la cifra real la mide CI en su build y se
dice en el informe del PR. Sin diccionario cargado no
se finge texto: no hay claves crudas en pantalla.

## Preferencia, selector y ruta acotada

`language` vive en `settings.toml` con valores `auto`,
`es` y `en`; sin clave manda `auto`, que resuelve por
el navegador —español si el navegador lo pide, inglés
en otro caso— solo como nacimiento: en cuanto alguien
elige, la elección guardada manda. El origen se enseña
como el resto de Ajustes.

El selector de la cabecera y el campo de Ajustes
guardan al instante por una ruta acotada,
`PUT /api/v1/settings/language`, que toca solo esa
clave sobre el conjunto vigente con la misma
atomicidad, huella y degradado de Ajustes. Guardar el
conjunto entero desde la cabecera arrastraría el
webhook heredado y pediría reautenticación por cambiar
de idioma, que es justo lo contrario de la decisión
14. La página de Ajustes sigue guardando el conjunto
entero con su botón, idioma incluido en el cuerpo, y
su campo de idioma guarda al instante por la misma
ruta acotada para repintar al momento. Sin sesión o
con Ajustes en solo lectura, el selector se enseña
desactivado con el motivo y manda el navegador o lo
guardado, sin fingir persistencia.

## Alcance exacto de la zona bilingüe

Entra: cabecera con selector, sesión y portada,
navegación de la principal, recuentos, últimas
acciones con sus etiquetas en llano, zona de
despliegue, página de Ajustes entera y errores de esa
zona por código. No entra: tarjetas y ficha, editor,
crear, limpieza, actualizaciones, terminal y diálogos,
que siguen en español hasta el PR 5 y se dicen así en
el escaparate. Los mensajes que el servidor compone
—motivos de degradado, identidad, SELinux, errores por
clave de Ajustes— se enseñan tal cual como respaldo
hasta que el PR 5 los traduzca por código; la salida
cruda de generador, systemd y Podman nunca se traduce.

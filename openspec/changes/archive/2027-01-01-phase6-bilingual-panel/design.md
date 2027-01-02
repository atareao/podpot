# Design

## Decisiones del plan aplicadas

La 9 —archivos por idioma y por zona, claves estables
en inglés y paridad como error de CI—, la 11
—traducción en casa sin librería pesada, diccionario
diferido por idioma y presupuesto medido—, la 12
—errores por código con el mensaje del servidor como
respaldo y salida cruda marcada tal cual— y la 13
—fechas, números y unidades por idioma sin cambiar el
dato—.

## Zonas nuevas de diccionario

A las zonas del PR 4 —`shell`, `home`, `settings` y
`errors`— se suman zonas por área del panel:
tarjetas y ficha, diálogos, editor y crear,
actualizaciones, limpieza, terminal y registros. El
español define la forma y el inglés se tipa contra
ella, como hasta ahora. Los textos que el servidor
compone —discrepancias, motivos y mensajes de detalle—
se enseñan tal cual como respaldo cuando no hay código
estable que traducir, y la salida cruda de generador,
systemd y Podman nunca se traduce.

## Errores por código en todo el panel

El diccionario de errores crece con los códigos
estables que el backend ya contesta y el panel enseña
por `mensajeError` en todas las zonas, no solo en el
shell. Un código sin traducción enseña el mensaje del
servidor, nunca una clave cruda ni un hueco.

## Presupuesto

El presupuesto de 96 KiB raw por chunk de idioma del
PR 4 se guarda con los diccionarios enteros. Solo el
diccionario propio va al chunk de idioma; el locale de
Ant Design viaja con su vendor, lección pagada en el
PR 4. Si la cifra real de CI se pasa, el presupuesto
se ajusta con la cifra y el motivo escritos aquí y en
el test de bundle, no en silencio.

## Tests

La suite existente corre en español por defecto, como
desde el PR 4, sin debilitar aserciones: donde un texto
cambia por la extracción, la aserción se reescribe
contra lo que afirmaba. Las zonas grandes ganan tests
en inglés con texto exacto, roles y consultas acotadas.

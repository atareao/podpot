# Colector de consumo

Estado: backend hecho en el PR 1 de la fase 4. El panel
todavía no enseña cifras ni gráfica; eso es el PR 2 y hasta
entonces el consumo no se vende como hecho en la interfaz.
Lo que aquí se describe es el contrato que ese panel va a
consumir.

## Qué se muestrea y cuándo duerme

- Con al menos un suscriptor del canal de consumo, cada
  2 segundos se miden los contenedores en marcha del modelo:
  servicios gobernados y externos contenedor. La tarjeta
  propia también, con su consumo visible como cualquier
  tarjeta.
- Sin suscriptores durante 15 segundos, el colector duerme:
  deja de pedir estadísticas a Podman y suelta la ventana.
  Al volver, la primera lectura es inmediata y la ventana
  nace vacía; ninguna gráfica de antes se enseña como si
  fuera de ahora.
- La ventana guarda 60 muestras por contenedor y por
  tarjeta: los últimos 2 minutos. No hay histórico más allá
  ni persistencia de muestras; quien necesite horas, su
  sistema de monitorización.
- La medición va por la API de Podman en el socket de
  usuario, una petición acotada por contenedor y como mucho
  cuatro a la vez. Sin CLI de Podman en la imagen y sin
  exponer el socket fuera de la máquina.

## Qué significa cada cifra

- CPU en porcentaje de un núcleo: 100 es un núcleo entero y
  una tarjeta con varios servicios puede pasar de 100 sin
  mentir. Se calcula por delta entre muestras —delta del
  contenedor entre delta del sistema por núcleos, o entre
  delta de reloj si la API no da el del sistema utilizable—.
- La primera muestra de un contenedor enseña memoria y CPU
  pendiente hasta la segunda, salvo que la respuesta traiga
  la muestra anterior utilizable y el cálculo salga entero.
  Pendiente no es cero.
- Memoria en uso en bytes, sin la caché inactiva cuando la
  respuesta la trae, con su límite si la API lo da.
- La tarjeta suma solo sus servicios en marcha con muestra;
  los recursos compartidos no suman. Si falta alguno de los
  que corren, el agregado se marca parcial y lleva el conteo
  de en marcha, con muestra y con CPU.
- Parado o fallido enseña ausencia con hueco en la ventana,
  nunca cero pintado como medición. Externo en marcha, su
  cifra individual en su zona, sin acciones nuevas.

## Canal y degradado

`GET /api/v1/usage/stream` tras el gate y con las guardas
SSE de la casa: evento `usage` con la instantánea entera al
conectar y en cada ciclo, latido y reconexión como los
demás canales. Suscribirse despierta el colector; soltar el
flujo lo duerme tras la gracia. Un cliente atrasado que
pierde instantáneas se cierra para reconectar fresco.

Sin socket de Podman alcanzable, el canal abre degradado
con el motivo y sin cifras inventadas, y el resto del panel
sigue habitable. Un contenedor cuya medición falla queda
degradado por elemento y hace parcial su tarjeta, sin
tumbar el ciclo de los demás. Ninguna muestra va al
registro de acciones: medir no es una acción de nadie, y
los errores no publican la ruta del socket.

## Lo que falta por probar en máquina real

El contraste contra el Podman real de Lorenzo va a la
puerta de release: estadísticas que cuadran con su suelo de
versión, coste del muestreo con sus tarjetas y ligereza
medida mirando con el colector despierto, además de en
reposo. Cerrar este PR no cierra esa puerta.

# Colector de consumo

[English](consumo-colector.en.md)

Estado: hecho en los PR 1 y 2 de la fase 4. El colector
mide en el backend y el panel enseña cifras por tarjeta,
servicio y externo, con gráfica de los últimos 2 minutos
en la tarjeta y en la ficha de servicio.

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

## Cómo se ve en el panel

- Abrir la pantalla principal suscribe el canal y eso
  despierta el colector; salir de la pantalla lo suelta y
  tras la gracia duerme. Al volver, la primera lectura es
  inmediata y la gráfica nace de la ventana nueva, sin la
  de antes pintada como actual. Si el canal se cae, las
  cifras viejas se sueltan y se enseña la espera hasta que
  la reconexión trae instantánea fresca.
- La tarjeta enseña su agregado y su gráfica; cada
  servicio, sus cifras en su fila y cifras con gráfica en
  su ficha; el externo contenedor, sus cifras en su zona,
  sin acciones nuevas. Los recursos no enseñan consumo:
  su peso es el de los servicios que los usan.
- La gráfica se dibuja en casa con SVG propio, sin
  librería de gráficas: CPU y memoria en dos series, hueco
  donde no hubo muestra sin línea que atraviese un parado,
  máximos de la ventana en texto y resumen accesible con
  actual, máximo y servicios que faltan.
- CPU con un decimal y memoria en la unidad binaria que
  toque, con su límite cuando la API lo dio. Parcial con
  su conteo, ausencia con guion y motivo, primera CPU
  pendiente dicha como pendiente y canal degradado con
  aviso y motivo, sin cifras inventadas y con el resto
  del panel habitable.
- Los recuentos de la cabecera —total, en ejecución,
  paradas y fallidas— cuentan servicios por estado y se
  titulan como recuentos: no son consumo y no se confunden
  con las cifras de cada tarjeta.

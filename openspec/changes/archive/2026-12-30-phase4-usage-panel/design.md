# Design

## Contexto

El PR 1 dejó el contrato entero: canal SSE
`GET /api/v1/usage/stream`, evento `usage` con la
instantánea completa en cada ciclo —agregado por tarjeta
con conteos y marca de parcial, consumo por servicio y
por externo con estado y motivo, historia de 60 puntos
con huecos, estado del canal con degradado dicho— y un
colector que solo muestrea con suscriptores. Este PR
consume ese contrato sin tocar el backend: la
suscripción del panel es el interruptor, y pintar es
reemplazar instantáneas, no reconciliar deltas.

El panel ya tiene el molde: `useTrabajosEnVivo` y
`useModelo` abren su `EventSource`, desenvuelven la
envoltura de la casa, ignoran lo ilegible y cierran al
desmontar, con reconexión nativa guiada por el `retry`
del servidor. `PanelDelModelo` enseña tarjetas con sus
servicios, recursos, externos y la ficha en modal, y
`MetricasDelPanel` cuenta servicios por estado en la
cabecera de la pantalla.

## Decisiones

### Suscripción en la pantalla, cifras por prop

El hook `useConsumoEnVivo` vive en la pantalla principal
junto a los canales del modelo y de trabajos: montar la
pantalla despierta el colector, salir la suelta y el
colector duerme tras su gracia de 15 segundos. La
instantánea baja a `PanelDelModelo` como prop opcional:
sin prop no se pinta consumo —las pruebas y usos del
panel sin canal no cambian—, con prop a `null` se
enseña la espera de la primera lectura y con
instantánea se pintan cifras. Así el panel sigue
presentacional y el canal tiene un solo dueño.

Cada evento reemplaza la instantánea entera. Al
reconectar, la primera instantánea fresca sustituye a la
que hubiera: entre la caída y la reconexión las cifras
viejas no se repintan como actuales porque el hook las
suelta en cuanto el canal avisa de error, y hasta que
llega la fresca se enseña la espera dicha, no la gráfica
de antes. Evento ilegible se ignora, como en los demás
canales, sin tumbar lo ya pintado de ese ciclo.

### Dónde va cada cifra y dónde la gráfica

Tarjeta: cifras agregadas y gráfica de 2 minutos en su
bloque, bajo las acciones y antes de los servicios, que
es donde se lee de un vistazo cuánto pesa la tarjeta
entera. Servicio: cifras en su fila, junto a sus datos,
y cifras con gráfica en su ficha, donde hay sitio para
leerla. Externo contenedor: sus cifras en su zona, sin
gráfica y sin acciones nuevas; externo que no es
contenedor no enseña consumo, porque no lo hay. Recurso:
sin consumo, como manda el modelo; su peso es el de los
servicios que lo usan.

La gráfica va en tarjeta y ficha de servicio, no en cada
fila: sesenta puntos en una fila de servicio serían
ruido ilegible repetido por servicio, y la cifra de la
fila ya dice el ahora. La ventana que se dibuja es la
que trae la instantánea, sin pedir historial al servidor
ni acumular muestras en el cliente: si el colector
durmió, la ventana nace vacía en el servidor y la
gráfica crece desde ahí, sin memoria vieja del cliente
que la rellene.

### Formato de cifras, parciales y ausencias

CPU en porcentaje de un núcleo con un decimal —100 es un
núcleo entero y una tarjeta puede pasar de 100—, memoria
en la unidad binaria que toque —B, KiB, MiB, GiB— con un
decimal salvo bytes enteros, y límite tras la memoria
cuando la API lo dio. El formato vive en un módulo
propio con pruebas, no repartido por los componentes.

Parcial de tarjeta dicho con su conteo: cuántos corren,
cuántos tienen muestra y cuántos tienen CPU, en el
resumen de la gráfica y junto a las cifras cuando falta
alguno de los que corren. Ausencia con guion y motivo:
parado o fallido enseña el motivo que trae el canal,
primera muestra enseña CPU pendiente y memoria ya, y
degradado por elemento enseña su motivo sin cifra. Canal
degradado entero: aviso con el motivo del servidor y
ninguna cifra, con el resto del panel habitable. Ningún
cero se pinta como medición: cero solo si la muestra
dice cero.

### Gráfica SVG propia con huecos y resumen

Dos series de 60 puntos en un SVG propio, sin librería:
CPU y memoria cada una con su escala —el máximo de su
ventana, con suelo para que una serie plana no se pegue
al borde— y su color del tema. Donde un punto no tiene
valor, la línea se corta: ningún trazo atraviesa un
parado fingiendo continuidad, y un punto suelto entre
huecos se marca como punto. Ejes dichos en texto: máximo
de CPU y de memoria de la ventana junto a la gráfica, y
resumen accesible —valor actual, máximo y servicios que
faltan— como texto y como etiqueta del dibujo, para que
el dato no viva solo en el trazo.

La geometría —puntos, segmentos entre huecos, escalas—
vive en un módulo propio con pruebas sin pintar: es la
parte que puede mentir en silencio y se prueba como
cálculo, no como foto.

### Recuentos del panel, titulados como recuentos

`MetricasDelPanel` no se retira: total, en ejecución,
paradas y fallidas siguen diciendo de un vistazo cómo
está la casa, y eso no lo dice ninguna cifra de consumo.
Lo que cambia es el título visible del bloque, que pasa
a decir recuentos de servicios, para que nadie lea esas
cuatro tarjetas como consumo. Su requisito de interfaz
se actualiza en el mismo sentido.

## Huecos resueltos con criterio

- Sin instantánea todavía —canal abriendo o reconectando—
  se enseña espera dicha en el bloque de consumo de la
  tarjeta y guion en filas, no cifras de la sesión
  anterior: el hook nace a `null` en cada montaje.
- Identidad que el consumo trae y el modelo ya no enseña
  —o al revés, servicio nuevo aún sin muestra— no rompe
  nada: se busca por identidad del modelo y lo que falta
  se enseña como espera o ausencia, nunca como cero.
- La memoria de la gráfica se escala por su máximo de
  ventana y no por el límite del contenedor: el límite
  puede ser la memoria entera de la máquina y aplastaría
  la serie contra el suelo; el límite se dice en la cifra.
- El resumen en texto lleva actual y máximo de CPU y
  memoria y el conteo del parcial cuando lo hay; sin
  muestras, dice que no hay muestra y por qué, si el
  canal lo sabe.

## Riesgos dichos

- Pintar cada 2 segundos tarjetas, filas y gráficas
  puede costar en un panel con muchas tarjetas. La
  instantánea reemplaza estado una vez por ciclo y los
  componentes son presentacionales; si en la máquina de
  Lorenzo duele, se mide y se decide con la cifra
  —memoizar por tarjeta— antes de seguir.
- El frontend no se ejecuta en la máquina de Bautista
  sin pnpm: tipos, imports y consultas de prueba se
  revisan a mano y la primera prueba entera es CI, como
  en los PR anteriores de panel.

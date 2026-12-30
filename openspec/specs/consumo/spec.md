# consumo Specification

## Purpose

Consumo de CPU y memoria por contenedor y por tarjeta,
muestreado solo si se mira: colector que duerme sin
suscriptores, ventana de 2 minutos y agregación honesta
sin ceros inventados ni datos viejos como actuales.

## Requirements

### Requirement: Puerto de medición separado

Podpot SHALL medir el consumo por un puerto de medición
separado del inventario, del borrador y del descargador,
sobre la API de Podman por el socket de usuario, con una
petición acotada por contenedor en marcha, plazo corto,
cuerpo acotado y concurrencia máxima de cuatro. NO SHALL
añadir CLI de Podman a la imagen ni exponer el socket
fuera de la máquina. El error de medición NO SHALL
publicar la ruta del socket al cliente.

#### Scenario: Medición de un contenedor en marcha

- **WHEN** el colector muestrea un contenedor en marcha
- **THEN** SHALL pedir sus estadísticas una vez, con
  plazo y cuerpo acotados, y obtener CPU y memoria o un
  fallo dicho para ese contenedor

#### Scenario: Concurrencia acotada

- **WHEN** hay más de cuatro contenedores en marcha que
  medir en un ciclo
- **THEN** NO SHALL haber más de cuatro peticiones de
  medición a la vez

### Requirement: Colector que duerme

Con al menos un suscriptor del canal de consumo, podpot
SHALL muestrear cada 2 segundos los contenedores en
marcha del modelo —servicios y externos— y guardar 60
muestras por contenedor y por tarjeta. Sin suscriptores
durante 15 segundos SHALL dejar de muestrear y soltar la
ventana. Al volver un suscriptor, la primera lectura
SHALL ser inmediata y NO SHALL enseñar muestras de antes
de dormir como actuales. Un suscriptor lento SHALL
cerrarse para que reconecte con instantánea fresca.

#### Scenario: Sin suscriptores no se mide

- **WHEN** no hay suscriptores del canal de consumo
  pasados 15 segundos
- **THEN** NO SHALL salir ninguna petición de medición y
  la ventana SHALL haberse soltado

#### Scenario: Primera lectura al volver

- **WHEN** un suscriptor se conecta tras dormir el
  colector
- **THEN** la primera muestra SHALL llegar sin esperar el
  ciclo y la ventana SHALL nacer vacía

### Requirement: Agregación honesta por tarjeta

El consumo de tarjeta SHALL sumar CPU y memoria solo de
sus servicios en marcha con muestra válida, sin recursos
compartidos. Si un servicio en marcha no tiene muestra
válida, el agregado SHALL enseñarse parcial con el
conteo de los que faltan. Parado o fallido SHALL enseñar
ausencia con hueco en la ventana, nunca cero. La primera
muestra de un contenedor SHALL enseñar memoria inmediata
y CPU pendiente hasta la segunda, salvo que la respuesta
traiga la muestra anterior y el cálculo salga entero. La
identidad de cada muestra SHALL ser la del modelo, nunca
el nombre crudo del contenedor como llave del panel.

#### Scenario: Tarjeta con un servicio parado

- **WHEN** una tarjeta tiene un servicio en marcha con
  muestra y otro parado
- **THEN** el agregado SHALL sumar solo el que corre, el
  parado SHALL enseñar ausencia y no cero, y el conteo
  SHALL decir cuántos corren y cuántos tienen muestra

#### Scenario: Primera muestra sin CPU

- **WHEN** un contenedor se mide por primera vez y la
  respuesta no trae muestra anterior utilizable
- **THEN** SHALL enseñar memoria y CPU pendiente, no CPU
  cero, y su tarjeta SHALL marcarse parcial

#### Scenario: Externo en marcha

- **WHEN** un contenedor externo está en marcha
- **THEN** SHALL enseñar su cifra individual en la zona de
  externos, sin acciones de ciclo de vida nuevas

### Requirement: Degradado dicho

Sin socket de Podman alcanzable o con la capa Podman
degradada, el canal de consumo SHALL abrirse degradado
con el motivo y sin cifras inventadas, y el resto de la
API SHALL seguir habitable. Un contenedor cuya medición
falla SHALL quedar degradado por elemento y hacer
parcial su tarjeta, sin tumbar el ciclo de los demás.
Ninguna muestra SHALL ir al registro de acciones.

#### Scenario: Capa Podman caída

- **WHEN** la capa Podman está degradada y un suscriptor
  abre el canal de consumo
- **THEN** el flujo SHALL abrirse con el estado degradado
  y su motivo, sin cifras, y sin peticiones de medición

#### Scenario: Una medición falla

- **WHEN** la medición de un servicio en marcha falla y
  la de otro acierta
- **THEN** el que falla SHALL enseñarse degradado, su
  tarjeta parcial y el otro con su muestra

### Requirement: Consumo en el panel

El panel SHALL enseñar CPU y memoria por tarjeta, por
servicio y por externo contenedor, actualizados con cada
instantánea del canal de consumo, y la gráfica de los
últimos 2 minutos en la tarjeta y en la ficha de
servicio. La suscripción del panel SHALL ser la que
despierta el colector al montar la pantalla principal y
la que lo suelta al salir. Al reconectar, la instantánea
fresca SHALL sustituir a la vieja y el panel NO SHALL
pintar datos viejos como actuales. La gráfica SHALL
dibujarse sin librería de gráficas, con hueco donde no
hubo muestra, valores extremos en texto y resumen
accesible con valor actual, máximo de la ventana y
servicios que faltan.

#### Scenario: Abrir el panel enseña consumo

- **WHEN** el usuario abre la pantalla principal con
  servicios en marcha
- **THEN** SHALL ver CPU y memoria por tarjeta, servicio
  y externo en marcha, actualizados cada 2 segundos, y
  la gráfica de la tarjeta creciendo hasta 2 minutos sin
  pedir historial al servidor

#### Scenario: Cerrar y reabrir no enseña lo viejo

- **WHEN** el usuario sale de la pantalla principal y
  vuelve pasado el dormir del colector
- **THEN** la primera lectura SHALL llegar inmediata y
  la gráfica SHALL nacer de la ventana nueva, sin la de
  antes pintada como actual

#### Scenario: Parcial y ausencia enseñados

- **WHEN** una tarjeta tiene un servicio en marcha con
  muestra, otro en marcha sin ella y otro parado
- **THEN** el agregado SHALL enseñarse parcial con su
  conteo, el sin muestra SHALL decir su motivo y el
  parado SHALL enseñar ausencia con guion, nunca cero

#### Scenario: Primera CPU pendiente en el panel

- **WHEN** un contenedor acaba de medirse por primera
  vez y su CPU aún no se puede calcular
- **THEN** el panel SHALL enseñar su memoria y la CPU
  como pendiente, no como cero

#### Scenario: Canal degradado en el panel

- **WHEN** el canal de consumo llega degradado por la
  capa Podman
- **THEN** el panel SHALL avisar con el motivo, no
  SHALL enseñar cifras inventadas y SHALL seguir
  sirviendo para lo demás

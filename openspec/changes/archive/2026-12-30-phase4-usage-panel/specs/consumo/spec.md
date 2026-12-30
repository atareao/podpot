# consumo Specification

## ADDED Requirements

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

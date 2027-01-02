# registros Specification

## MODIFIED Requirements

### Requirement: Últimas acciones desde el journal propio

La lectura de últimas acciones SHALL leer la cola del
journal de la unidad propia declarada por el puerto de
journald, con escaneo, plazo y salida acotados, quedarse
solo con las entradas con marca y fusionarlas con la
ventana en memoria sin duplicar por identificador,
acotada a las últimas 100 de más reciente a más antigua.
La cola SHALL pedir solo los campos que el análisis lee y
drenar la salida entera descartando más allá del tope, sin
dejar al proceso bloqueado en el tubo hasta vencer el
plazo. Sin journal alcanzable o sin unidad propia
declarada, la lectura SHALL entregar la ventana en memoria
etiquetada como tal, con el motivo y el montaje exacto que
falta si falta uno, sin fingir historia completa.

#### Scenario: Historia desde el journal

- **WHEN** el journal propio se alcanza y hay acciones de
  antes del arranque
- **THEN** las últimas acciones incluyen las de antes del
  arranque y la fuente dice journal

#### Scenario: Sin journal alcanzable

- **WHEN** el journal no está montado
- **THEN** se enseñan solo las acciones desde el arranque,
  la fuente dice memoria y el degradado nombra el montaje
  que falta

#### Scenario: Sin unidad propia declarada

- **WHEN** el despliegue no declara su unidad propia
- **THEN** se enseña la ventana en memoria y el motivo
  dice que falta declarar la identidad, sin adivinar
  ninguna unidad por nombre

#### Scenario: Cola que pasa del tope

- **WHEN** la cola del journal propio emite más bytes que
  el tope de lectura
- **THEN** la lectura SHALL terminar drenando el resto y
  entregar lo leído hasta el tope, sin vencer el plazo por
  tubo bloqueado

# modelo Specification

## ADDED Requirements

### Requirement: Update resuelto contra el grafo

Update SHALL resolverse contra el modelo reconstruido en
dos llamadas: un plan que lista por servicio su imagen
declarada y su vía —registro, `.image`, `.build` o local
sin registro—, si corre y el identificador resuelto actual
si se conoce, con las fuentes compartidas deduplicadas y
las tarjetas afectadas listadas; y una ejecución que
devuelve las listas confirmadas y bloquea sin ejecutar si
la membresía cambió desde el plan. La ejecución SHALL
descargar y construir primero en secuencia —registro por
la API de Podman, `.image` y `.build` reiniciando su unidad
por D-Bus— y reiniciar después solo los servicios que
corrían y cuyo identificador resuelto cambió frente al que
usa su contenedor, como trabajo de acción con resultado
por servicio. Si nada cambió, nada SHALL reiniciarse; una
tarjeta parada SHALL quedarse parada; un pull o build
fallido SHALL nombrar el servicio, SHALL NOT reiniciar ese
contenedor y SHALL NOT detener el resto. Un servicio de
registro con `AuthFile=` SHALL entrar bloqueado con el
motivo y la salida de declarar un `.image`, porque el pull
por API no hereda esa credencial. Digest no comprobable
SHALL NOT reiniciar y SHALL decirse como tal. La imagen
vieja SHALL quedar en disco como huérfana para la limpieza.
La ficha de un `.image` SHALL descargar por la misma vía
sin reiniciar servicios.

#### Scenario: Cambiado que corría se reinicia

- **WHEN** se confirma el Update de una tarjeta cuyo
  servicio en marcha recibe una imagen con identificador
  distinto
- **THEN** la fuente se ejecuta una vez, el servicio se
  reinicia y el resultado lo dice actualizado y reiniciado

#### Scenario: Sin cambio nada se reinicia

- **WHEN** el identificador resuelto tras descargar es el
  que ya usa el contenedor
- **THEN** ningún contenedor se reinicia y el resultado dice
  sin cambio

#### Scenario: Parada descargada sin levantarse

- **WHEN** la tarjeta está parada y su imagen cambia al
  descargar
- **THEN** la tarjeta se queda parada y el resultado dice
  descargado sin reiniciar por estar parado

#### Scenario: Pull fallido no detiene el resto

- **WHEN** un pull falla y hay otro servicio en el mismo
  trabajo
- **THEN** el servicio fallido se nombra sin reiniciarse y
  el otro resultado se enseña igualmente

#### Scenario: Fuente compartida una sola vez

- **WHEN** un `.image` o `.build` lo usan servicios de
  varias tarjetas
- **THEN** se ejecuta una vez por trabajo, el plan avisa de
  las afectadas y su fallo se atribuye a cada servicio que
  dependía de él

#### Scenario: AuthFile bloqueado con salida

- **WHEN** un servicio de registro declara `AuthFile=`
- **THEN** el plan lo bloquea diciendo que el pull por API
  no hereda la credencial y que la salida es declarar un
  `.image`

#### Scenario: No comprobable no reinicia

- **WHEN** el identificador no se puede comprobar antes o
  después
- **THEN** el servicio en marcha no se reinicia y el
  resultado lo dice no comprobable, sin fingir sin cambio

#### Scenario: Grafo cambiado desde el plan

- **WHEN** la membresía de servicios o fuentes cambió entre
  el plan y la ejecución confirmada
- **THEN** la ejecución bloquea sin descargar nada y dice
  qué cambió

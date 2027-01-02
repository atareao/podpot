# limpieza Specification

## MODIFIED Requirements

### Requirement: Ante la duda se protege y foto incompleta bloquea

Con capa de archivos, systemd o Podman degradada,
archivo no soportado, excluido o inválido, clave no
modelada que puede referenciar objetos, referencia
rota, ambigua o en conflicto, identidades duplicadas
o vacías en el inventario, o uso desconocido de algún
contenedor existente, el plan SHALL bloquear entero
dicho con su motivo y NO SHALL ofrecer lista a
medias. Lo ambiguo, en conflicto o roto SHALL
proteger el objeto que nombra.

`PodmanArgs=` en un `.container` SHALL juzgarse
argumento a argumento contra una lista cerrada de
permitidos que limitan o comportan sin nombrar ningún
objeto de Podman ni ninguna ruta, con la forma del
valor comprobada en cada argumento. Argumento fuera
de la lista, desconocido, con valor de forma inválida
o con tokenización dudosa SHALL bloquear entero
nombrando el argumento concreto en el idioma del
panel. `PodmanArgs=` fuera de `.container` y
`GlobalArgs=`, `Rootfs=` y `VolumesFrom=` SHALL
seguir bloqueando enteros dichos. `--cap-add` con
`SYS_ADMIN` NO SHALL bloquear ni pasar en silencio:
el plan SHALL enseñarlo como aviso en el idioma del
panel.

#### Scenario: Capa degradada bloquea entero

- **WHEN** la capa Podman o la de archivos llega
  degradada al pedir el plan
- **THEN** el plan SHALL decirse bloqueado sin ofrecer
  ningún elemento

#### Scenario: Ambiguo protege

- **WHEN** una referencia coincide con varios
  candidatos y no se elige ninguno en silencio
- **THEN** el objeto nombrado NO SHALL ofrecerse

#### Scenario: PodmanArgs seguro no bloquea

- **WHEN** un `.container` declara
  `PodmanArgs=--init --cpus=2`
- **THEN** la limpieza NO SHALL bloquear por esa clave

#### Scenario: PodmanArgs peligroso bloquea nombrado

- **WHEN** un `.container` declara un argumento que
  nombra un objeto o una ruta, o uno desconocido
- **THEN** el plan SHALL bloquear entero y el motivo
  SHALL nombrar ese argumento

#### Scenario: Valor inválido o tokenización dudosa

- **WHEN** un argumento permitido lleva un valor que
  no encaja en su forma, o el valor de `PodmanArgs=`
  no se puede tokenizar sin adivinar
- **THEN** el plan SHALL bloquear entero nombrando el
  argumento o la tokenización dudosa

#### Scenario: SYS_ADMIN avisa sin bloquear

- **WHEN** un `.container` declara
  `PodmanArgs=--cap-add=SYS_ADMIN`
- **THEN** el plan SHALL enseñarlo como aviso y NO
  SHALL bloquear por ello

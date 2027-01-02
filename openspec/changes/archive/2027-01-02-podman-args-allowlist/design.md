# Design

## Contexto

Hoy `backend/src/quadlet/parse.rs` marca `PodmanArgs`,
`GlobalArgs`, `Rootfs` y `VolumesFrom` como riesgos de
limpieza si el valor no está vacío, y
`construir_para_limpieza` convierte cada riesgo en un
bloqueo `unmodelled_reference` con el mensaje compuesto
del servidor. El panel enseña ese mensaje tal cual, también
en inglés.

## La lista cerrada aprobada

Solo en `.container`, porque son argumentos de
`podman run`. En `.volume`, `.network`, `.image` y
`.build`, `PodmanArgs=` alimenta otro comando y sigue
bloqueando entero dicho, como `GlobalArgs=`, `Rootfs=` y
`VolumesFrom=` en cualquier tipo.

- Interruptores sin valor: `--init`, `--oom-kill-disable`,
  `--read-only`, `--tty`, `--interactive`. Con valor
  pegado o separado no encajan y bloquean nombrados:
  `--privileged` queda fuera porque cambia la frontera.
- Límites numéricos: `--cpus`, `--cpu-shares`,
  `--cpu-period`, `--cpu-quota`, `--cpuset-cpus`,
  `--cpuset-mems`, `--memory`, `--memory-swap`,
  `--memory-reservation`, `--pids-limit`, `--blkio-weight`,
  `--oom-score-adj`, `--shm-size`. `--ulimit` queda fuera
  porque nombra un recurso del sistema.
- Comportamiento: `--stop-timeout`, `--stop-signal`,
  `--health-interval`, `--health-timeout`,
  `--health-retries`, `--health-start-period`, `--tz` con
  valor de zona, `--hostname` y `--domainname` con valor
  simple. `--log-level` queda fuera porque puede nombrar
  destino y `--workdir` porque es una ruta.
- Capacidades: `--cap-add` y `--cap-drop` con nombre de
  capacidad individual conocida de Linux, con prefijo
  `CAP_` opcional. `ALL` no es una capacidad individual:
  añadirla bloquea nombrado y soltarla con `--cap-drop`
  se permite, porque no añade frontera.

Formas admitidas para argumentos con valor:
`--arg=valor` y `--arg valor`. Argumentos repetidos y
líneas `PodmanArgs=` repetidas se juzgan uno a uno y se
acumulan; un `PodmanArgs=` vacío no borra lo declarado
antes, porque ante la duda se protege y no se asume un
reinicio que el generador no promete aquí.

## Forma del valor comprobada

- Decimales e enteros con signo solo donde Podman lo
  admite: cuota y límite de procesos admiten `-1`,
  `--memory-swap` admite `-1`, `--oom-score-adj` va de
  `-1000` a `1000` y `--blkio-weight` es `0` o de `10` a
  `1000`. El resto no admite negativos.
- Conjuntos de CPU y memoria: listas de números y rangos
  crecientes separados por comas, sin huecos.
- Tamaños: número no negativo con sufijo opcional de
  bytes —`b`, `k`, `kb`, `kib`, `m`, `mb`, `mib`, `g`,
  `gb`, `gib`, sin importar mayúsculas—.
- Duraciones de salud: `0` o una o más parejas de número
  y unidad —`ns`, `us`, `ms`, `s`, `m`, `h`—, como las
  entiende Podman. `--stop-timeout` es entero de segundos.
- Señal: nombre conocido con prefijo `SIG` opcional o
  número de `1` a `64`.
- Zona: `UTC`, `local` o ruta de zona IANA con segmentos
  simples, sin barra inicial ni segmentos de puntos.
- Nombre de máquina y dominio: etiquetas DNS de letras,
  dígitos y guiones interiores, separadas por puntos.

Valor ausente, vacío o que no encaja bloquea nombrando el
argumento. No se valida semántica más allá de la forma:
eso lo juzga el generador, no este parser.

## Tokenización conservadora

`PodmanArgs=` es una lista separada por espacios que el
generador puede escapar por argumento. Se admiten tokens
sin comillas y tokens enteros entre comillas simples o
dobles, con escapes solo de espacio, tabulador, comilla o
barra invertida. Comilla pegada a mitad de token, comilla
sin cerrar, escape de otra clase, especificador `%` o
variable `$` en un token: tokenización dudosa, y bloquea
dicha sin adivinar cómo lo leería el generador. Un token
posicional o una forma corta tampoco están en la lista y
bloquean nombrados.

## Motivo enseñado y aviso de SYS_ADMIN

El riesgo viaja estructurado —clave, argumento y clase de
motivo— y el bloqueo publica código estable, mensaje del
servidor como respaldo y los datos para traducirlo. El
panel traduce el motivo de `PodmanArgs=` por código en
español e inglés con archivo y argumento como datos; el
resto de bloqueos sigue enseñando el mensaje compuesto
como hasta ahora.

`--cap-add=SYS_ADMIN` merece aviso, no silencio, y cabe
sin inventar superficie desproporcionada: el plan gana una
lista de avisos que la página enseña sin bloquear la
ejecución, traducida por código en ambos idiomas. El
aviso nace de la foto de limpieza, como los bloqueos, y no
se repite por archivo y argumento idénticos.

## Huecos y confirmación en su máquina

- La lista es cerrada a propósito: un argumento inocente
  nuevo de Podman bloqueará hasta entrar en la lista con
  su forma comprobada. Es el precio de no barrer a ciegas.
- Repetir la pasada en su máquina: la limpieza deja de
  bloquear por `--init` y `--cpus=2`, y un argumento
  peligroso de prueba bloquea nombrado. La puerta sigue
  abierta con todo lo demás.

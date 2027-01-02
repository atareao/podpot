# Proposal

## Why

La primera pasada en el servidor de Lorenzo, el 2027-01-02
con Arch, Podman 6.2.1 y systemd 263, dejó la limpieza
bloqueada por foto incompleta: `centinela-app.container` y
`centinela-db.container` declaran `PodmanArgs=`, y hoy la
clave entera bloquea porque puede referenciar objetos sin
que el modelo lo vea. Sus valores reales son
`PodmanArgs=--init` y `PodmanArgs=--init --cpus=2`: ninguno
nombra un objeto de Podman ni una ruta. Es un falso positivo
que apaga la limpieza en su casa.

Lorenzo aprobó una lista cerrada de permitidos: solo entra
lo que limita o comporta sin nombrar ningún objeto ni
ninguna ruta, con la forma del valor comprobada. Todo lo
demás bloquea dicho con el argumento nombrado. La lista es
de permitidos, nunca de bloqueo: el argumento que se escape
de una lista de peligrosos referenciaría un objeto sin que
el modelo lo viera y la limpieza barrería a ciegas.

## What Changes

- En `.container`, `PodmanArgs=` se tokeniza y se juzga
  argumento a argumento contra la lista cerrada aprobada:
  interruptores sin valor, límites numéricos,
  comportamiento y capacidades conocidas de Linux.
- Argumento fuera de la lista, desconocido, con valor de
  forma inválida o tokenización dudosa: la limpieza bloquea
  entera y el motivo nombra el argumento concreto, en el
  idioma del panel.
- `--cap-add=SYS_ADMIN` no bloquea ni pasa en silencio: el
  plan de limpieza lo enseña como aviso en ambos idiomas.
- `GlobalArgs=`, `Rootfs=` y `VolumesFrom=` siguen
  bloqueando como hoy, y `PodmanArgs=` fuera de
  `.container` también: la lista aprobada es de argumentos
  de `podman run`, no de crear redes, volúmenes o builds.
- Guías de limpieza en ambos idiomas actualizadas con la
  lista y el criterio. Sin subida de versión y sin
  workflows.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `limpieza`: `PodmanArgs=` seguro deja de bloquear;
  peligroso, desconocido, inválido o dudoso bloquea
  nombrando el argumento; `SYS_ADMIN` avisa sin bloquear.
- `descubrimiento`: el parseo juzga `PodmanArgs=` solo
  para el juicio de limpieza, sin convertirse en segunda
  verdad frente al generador.

## Impact

- Backend: parser de Quadlets, foto de limpieza y plan con
  avisos. Frontend: motivo de bloqueo y aviso traducidos
  por código con el argumento como dato.
- Puerta de release abierta, sin excepción: este arreglo
  no la cierra sin repetir la pasada en la máquina de
  Lorenzo, medir la ligereza allí, rellenar la tabla y
  obtener su aprobación expresa antes de `main` o release.

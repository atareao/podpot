# Design

## Contexto

La pasada del 2027-01-02 en la máquina de Lorenzo: raíz con
unas cuarenta entradas, generador real 6.2.1 montado y
alcanzable, despliegue en loopback con `Network=host`. Mover
un servicio falló dos veces con el plan bien: el panel enseñó
la salida del generador recortada, con el archivo
`podpot.container` entero y su unidad generada, sin el bloque
`---<unidad>---` del candidato.

## Causas raíz, con evidencia del código

### 1. Captura del generador cortada a 64 KiB

`juzgar` copiaba la raíz entera al contexto y capturaba cada
flujo con `take(64 * 1024)`. El `--dryrun` imprime la unidad
generada de cada archivo de la raíz, con los comentarios del
Quadlet dentro de `[X-Container]`: en una raíz real eso pasa
de 64 KiB antes de llegar al candidato, cuyo bloque queda
fuera de la captura y se juzga no generado. Además, al dejar
de leer, el generador puede morir por tubo roto al seguir
escribiendo. En CI el generador era de mentira y su salida
cabía; la raíz de mentira nunca tuvo cuarenta vecinos.

Arreglo: drenar ambos flujos enteros en flujo. De stdout se
busca línea a línea el bloque de cada unidad esperada y se
conserva solo la cola acotada para enseñar; de stderr se
conserva la cola y se drena el resto. La memoria no crece con
la raíz y el generador nunca se bloquea ni muere por tubo.

### 2. `%t` sin expandir

`expandir_ruta` solo conocía `%h`, `~` y `%%`; cualquier otro
especificador nacía no accesible. El ejemplo canónico monta
`Volume=%h:%h` y `Volume=%t:%t`, así que la ficha propia
acusaba el despliegue recomendado. El directorio de ejecución
ya viaja en la configuración (`runtime_dir`, de
`XDG_RUNTIME_DIR` o derivado del socket) y solo faltaba
llevarlo al modelo.

Arreglo: `%t` se expande con ese directorio; sin directorio
conocido, no accesible con el motivo, sin inventar
`/run/user/<uid>`.

La limpieza bloqueada de la pasada no cuelga de esto: el
bloqueo por referencia exige resolución `broken`,
`ambiguous` o `unsupported` en claves que nombran objeto, y
`%t` daba `inaccessible`, que no bloquea. Queda pendiente
del motivo literal que Lorenzo pegue.

### 3. Plazo del journal propio

La cola pedía 2.000 entradas en JSON completo de los dos
directorios montados, leía hasta 16 MiB con `take` y después
esperaba al proceso sin seguir drenando: si la salida pasa
del tope, `journalctl` se bloquea en el tubo y el plazo de
5 segundos vence aunque el journal responda. El JSON completo
de cada entrada —todos los campos de journald— infla la
salida muy por encima de lo que últimas acciones usa.

Arreglo: `--output-fields` con solo los campos que el
análisis lee, drenaje completo descartando más allá del tope
y plazo de 10 segundos, que es una lectura puntual del panel
y no un lector en vivo. El degradado ya se enseñaba en la
vista —fuente memoria con motivo y montaje—; no se tragaba
en silencio, solo se perdía la historia anterior al arranque
en esa carga.

## Huecos y confirmación en su máquina

- El formato `---<unidad>---` se asume el de siempre; la
  salida pegada no lo contradice, solo no llegaba a él. Si
  tras el arreglo un guardado sigue rechazando, el comando
  que lo confirma es correr el generador a mano en contexto:
  `QUADLET_UNIT_DIRS=<temporal con la raíz> /usr/lib/systemd/user-generators/podman-user-generator --user --dryrun | grep '^---'`
  y pegar las cabeceras.
- El plazo nuevo del journal es criterio, no medición: si el
  aviso reaparece, toca medir cuánto tarda su `journalctl`
  con los dos directorios y decidir con la cifra.
- La identidad automática sin confirmar y el despliegue por
  dominio quedan como estaban: declarada cubre y la casilla
  de dominio espera a que haya Traefik en esa máquina.

# Ligereza de podpot: método y línea base

Podpot no promete una cifra de consumo: la mide y la publica. No hay
presupuesto de memoria ni de CPU fijado de antemano; hay método, medición
con condiciones y una tabla que se rellena con datos reales. Sin medición
no se inventa cifra, y la primera release posterior a la fase 0 espera a
la línea base.

## Método

La medición se hace sobre el despliegue real, con el ejemplo Quadlet de
`examples/podpot.container`, no sobre un contenedor de laboratorio:

1. Despliega podpot con la imagen que se va a publicar y déjalo asentarse
   unos minutos tras el arranque.
2. Anota las condiciones completas de la tabla: commit, digest y tamaño
   de imagen, versión de Podman, máquina, número de unidades Quadlet
   listadas en el panel, navegador conectado o no, logs abiertos o no y
   acciones en curso o no.
3. Mide en reposo: panel cerrado, sin navegador conectado, sin logs
   abiertos y sin acciones en curso.
4. Mide mirando: panel abierto en el navegador con el listado en vivo,
   sin logs abiertos y sin acciones en curso. Si además se mide con logs
   abiertos, es una tercera fila con sus condiciones, no una mezcla.
5. Cada estado se mide con muestras repetidas, no con una foto: el script
   toma una muestra por segundo durante el tiempo pedido y deja la serie
   lista para resumir en mediana y máximo.

El script es `scripts/measure-lightness.sh`. Mide un contenedor ya
desplegado por nombre con las estadísticas de Podman y el tamaño de su
imagen. No imprime variables de entorno ni secretos:

```sh
bash scripts/measure-lightness.sh podpot 60
```

El primer argumento es el nombre del contenedor y el segundo, los
segundos de muestreo por estado. La salida trae cabecera con fecha,
versión de Podman, imagen, digest y tamaño, y una línea por muestra con
memoria residente y CPU. Con eso se rellena la tabla; la serie cruda se
guarda junto a la medición si se quiere auditar.

Qué significa cada cifra:

- **Memoria residente:** la que Podman atribuye al contenedor en cada
  muestra. Se publica la mediana del estado y el máximo observado.
- **CPU:** porcentaje que Podman atribuye al contenedor en cada muestra,
  con el mismo resumen. Un panel cerrado que duerme debería rondar cero;
  si no, eso también se publica.
- **Tamaño de imagen:** el que Podman guarda en disco para la imagen
  desplegada, con su digest para saber exactamente qué se midió.

## Línea base

Pendiente de medir en la máquina de Lorenzo con el despliegue real,
antes de la primera release posterior a la fase 0. Hasta entonces esta
tabla no lleva cifras: llevarlas sin medir sería exactamente el humo que
este documento existe para evitar.

| Estado | Commit | Digest de imagen | Tamaño de imagen | Podman | Máquina | Unidades listadas | Navegador | Logs | Memoria mediana | Memoria máxima | CPU mediana | CPU máxima |
|---|---|---|---|---|---|---:|---|---|---:|---:|---:|---:|
| Reposo | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | cerrado | cerrados | pendiente | pendiente | pendiente | pendiente |
| Mirando | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | abierto | cerrados | pendiente | pendiente | pendiente | pendiente |

## Cómo se actualiza

Cada release que cambie el consumo de forma visible vuelve a medir con el
mismo método y añade su fila con fecha y condiciones, sin borrar las
anteriores. Si una cifra empeora, se publica igual y se explica; la
ligereza es un dato del proyecto, no un eslogan.

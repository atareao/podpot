# Ligereza de podpot: método y línea base

[English](ligereza.en.md)

Podpot no promete una cifra de consumo: la mide y la publica. No hay
presupuesto de memoria ni de CPU fijado de antemano; hay método, medición
con condiciones y una tabla que se rellena con datos reales. Sin medición
no se inventa cifra, y la primera release espera a la línea base
tras la puerta de release.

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
5. Mide las condiciones que las fases añadieron, cada una en su fila:
   con la comprobación periódica armada, durante una comprobación sin
   descargar, con vigilancia de vuelta atrás en ventana y con el
   despliegue completo montado —HOME entero, journal y generador— y,
   con los diccionarios del bilingüismo cargados. Una
   condición que no se midió se dice no medida, no se hereda de otra.
6. Cada estado se mide con muestras repetidas, no con una foto: el script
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
antes de la primera release tras la puerta. Hasta entonces esta
tabla no lleva cifras: llevarlas sin medir sería exactamente el humo que
este documento existe para evitar.

| Estado | Commit | Digest de imagen | Tamaño de imagen | Podman | Máquina | Unidades listadas | Navegador | Logs | Memoria mediana | Memoria máxima | CPU mediana | CPU máxima |
|---|---|---|---|---|---|---:|---|---|---:|---:|---:|---:|
| Reposo | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | cerrado | cerrados | pendiente | pendiente | pendiente | pendiente |
| Mirando | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | abierto | cerrados | pendiente | pendiente | pendiente | pendiente |
| Periódica armada | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | cerrado | cerrados | pendiente | pendiente | pendiente | pendiente |
| Durante una comprobación | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | abierto | cerrados | pendiente | pendiente | pendiente | pendiente |
| Vigilancia en ventana | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | cerrado | cerrados | pendiente | pendiente | pendiente | pendiente |
| Despliegue completo | pendiente | pendiente | pendiente | pendiente | pendiente | pendiente | abierto | abiertos | pendiente | pendiente | pendiente | pendiente |

## Cómo se actualiza

Cada release publica su ligereza con el mismo método: versión y digest
de la imagen, tamaño de imagen, commit, máquina, versión de Podman,
unidades listadas y las filas de condiciones de arriba —reposo,
mirando, periódica armada, durante una comprobación, vigilancia en
ventana y despliegue completo— con mediana y máximo de memoria y CPU
por fila, o no medida dicha donde no se midió. Se añade con fecha y
condiciones, sin borrar las anteriores. Si una cifra empeora, se
publica igual y se explica; la ligereza es un dato del proyecto, no
un eslogan.

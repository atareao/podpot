# Proposal

## Why

Parar una tarjeta deja viva su red: la unidad del contenedor
borra el contenedor al parar, pero la red sobrevive salvo
`NetworkDeleteOnStop=true`. Down es la acción que falta para
bajar una tarjeta entera como en dockrs —contenedores parados y
red propia retirada— sin tocar volúmenes, imágenes ni archivos.
Es el PR 3 de la fase 3, sobre los trabajos de acción del PR 2
y en el molde de plan exacto del borrado por capas.

## What Changes

- Plan de Down resuelto contra el modelo reconstruido, en dos
  llamadas: servicios que se paran, redes que se retiran, redes
  que se respetan con su motivo y con quién se comparten, y lo
  conservado —volúmenes, imágenes y archivos— listado como
  conservado. Ejecutar devuelve las listas confirmadas y el
  servidor vuelve a resolver: si la membresía cambió desde el
  plan, bloquea sin ejecutar y dice qué cambió.
- Ejecución como trabajo de acción en orden fijo: parar los
  contenedores con resultado por servicio y, solo con todos
  parados, retirar por el puerto de borrado existente las redes
  que ninguna otra tarjeta usa, sin forzado. El parcial se dice
  por capas: qué se paró, qué se retiró y qué quedó vivo.
- Reautenticación reciente siempre, también en el plan, porque
  Down retira una red. La tarjeta propia protegida no ofrece
  Down ejecutable y el motivo se lee en el botón.
- Botón Down en tarjeta y ficha con confirmación de lista
  exacta antes de actuar; la confirmación dice que la red
  retirada vuelve sola al arrancar la tarjeta, porque su
  archivo no se tocó.
- Registro por capa en el journal y salida mezclada en el flujo
  de la tarjeta, como el resto de acciones.

## Capabilities

### New Capabilities

- Ninguna: Down nace dentro del modelo, la interfaz y la
  superficie API que ya existen.

### Modified Capabilities

- `modelo`: Down resuelto contra el grafo, con plan exacto,
  orden fijo y parcial por capas.
- `ui`: botón Down con confirmación de lista exacta y motivo
  en la tarjeta propia.
- `api-shell`: rutas de plan y ejecución de Down con
  reautenticación siempre y trabajo `202` al ejecutar.

## Impact

- Backend: módulo de Down sobre el modelo, los trabajos y el
  puerto de borrado de Podman ya existentes; sin dependencias
  nuevas y sin tocar el inventario.
- Frontend: diálogo de confirmación en el molde del borrado,
  botón en tarjeta y ficha, y etiqueta de acción en curso para
  el tipo `down`.
- Fuera, con su PR: Build, Update, últimas acciones y webhook.
  Down no borra archivos, volúmenes ni imágenes, y no retira
  redes externas, de sistema ni compartidas con otra tarjeta.

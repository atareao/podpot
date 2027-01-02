# Proposal

## Why

La primera pasada en el servidor de Lorenzo, el 2027-01-02 con
Arch, Podman 6.2.1 y systemd 263, arrancó limpia y leyó logs,
consumo y últimas acciones de verdad, pero destapó tres
hallazgos: guardar cualquier Quadlet se rechaza con la salida
del generador real volcada sin el bloque de la unidad esperada,
la ficha propia marca `Volume=%t:%t` como referencia no
accesible porque `%t` no se expande, y la lectura del journal
propio venció su plazo una vez. La puerta de release sigue
abierta: estos arreglos no la cierran sin repetir la pasada en
su máquina.

## What Changes

- La validación con el generador drena su salida entera en
  flujo buscando el bloque de cada unidad esperada, sin
  quedarse con los primeros 64 KiB: con la raíz entera en
  contexto, el `--dryrun` imprime todas las unidades y el
  bloque buscado puede caer mucho más allá. Lo que se enseña
  sigue acotado a la cola.
- Las referencias expanden `%t` con el directorio de ejecución
  del despliegue, como ya expandían `%h` con el HOME; sin
  directorio conocido no se inventa y el motivo lo dice.
- La lectura de la cola del journal propio pide solo los
  campos que usa, drena más allá del tope sin bloquear al
  proceso y su plazo se ajusta al coste real de escanear un
  journal de verdad; el degradado se sigue enseñando.
- Sin subida de versión y sin workflows. La limpieza
  bloqueada de la pasada queda pendiente del motivo literal:
  el código no la cuelga del `%t` sin expandir.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `editor`: la salida del generador se juzga entera en flujo;
  acotar la captura no puede rechazar un candidato válido.
- `modelo`: `%t` se expande con el directorio de ejecución
  del despliegue al juzgar referencias.
- `registros`: la cola del journal propio se lee con campos
  acotados, drenaje completo y plazo acorde.

## Impact

- Backend: generador del editor, resolución de referencias
  del modelo y lector de journal. Sin API nueva y sin textos
  nuevos del panel.
- Puerta de release abierta, sin excepción: repetir la
  pasada en la máquina de Lorenzo, ligereza medida allí,
  tabla rellenada y aprobación expresa antes de `main` o
  release.

# Proposal

## Why

Una tarjeta cuya imagen se construye en casa no tiene hoy una
acción de construir: la ficha del `.build` solo ofrece el
Start, Stop y Restart genéricos, sin aviso de compartido ni
salida en el flujo de la tarjeta, y la tarjeta no ofrece
Build como dockrs. Es el PR 4 de la fase 3, sobre los trabajos
de acción del PR 2 y en el molde de plan ligero del Down del
PR 3. Update —PR 5— reutilizará esta vía para construir lo
referenciado antes de comparar digest.

## What Changes

- Plan ligero de Build resuelto contra el modelo, en dos
  llamadas como Down: `.build` referenciados por la tarjeta
  deduplicados, compartidos con las tarjetas afectadas
  listadas y servicios que usarán la imagen nueva en su
  próximo reinicio. Ejecutar devuelve la lista confirmada y
  el servidor vuelve a resolver: si la membresía cambió desde
  el plan, bloquea sin ejecutar y dice qué cambió.
- Ejecución como trabajo de acción: cada `.build` reinicia su
  unidad por D-Bus en secuencia —reiniciar cubre también la
  unidad parada o terminada, y arrancar una ya activa no
  reconstruiría—, con plazo de espera largo propio, su salida
  del journal en el flujo de cada tarjeta afectada y
  resultado por elemento. Un build fallido se dice con su
  unidad y no detiene los demás; ningún contenedor se
  reinicia por construir.
- Acción de construir en la ficha del `.build` con la misma
  confirmación: plan de un solo `.build`, aviso de compartido
  con las tarjetas afectadas y salida en sus flujos.
- Botón Build en tarjeta y ficha, desactivado con el motivo
  escrito si la tarjeta no referencia ningún `.build`. La
  tarjeta propia protegida sí puede construir: no es Stop,
  Down ni borrar, y el plan avisa de que la imagen nueva
  afectará a podpot en su próximo reinicio sin aplicarla.
- Registro por elemento en el journal y salida mezclada en el
  flujo, como el resto de acciones. Sin reautenticación: el
  plan de fase la reserva a Down y al Update propio.

## Capabilities

### New Capabilities

- Ninguna: Build nace dentro del modelo, la interfaz, la
  superficie API y los registros que ya existen.

### Modified Capabilities

- `modelo`: Build resuelto contra el grafo, deduplicado, con
  compartidos y afectadas listadas y sin reiniciar nada.
- `ui`: botón Build con motivo de desactivado, diálogo de
  confirmación con aviso de compartido y acción de construir
  en la ficha del `.build`.
- `api-shell`: rutas de plan y ejecución de Build de tarjeta
  y de entidad, con trabajo `202` al ejecutar.
- `registros`: la unidad del `.build` referenciado entra en
  el lector del hub de la tarjeta, para que su salida del
  journal se lea en el flujo.

## Impact

- Backend: módulo de Build sobre el modelo y los trabajos ya
  existentes, plazo de espera propio en el puerto de systemd
  y membresía del hub ampliada a los `.build` referenciados;
  sin dependencias nuevas y sin tocar el inventario.
- Frontend: diálogo de confirmación en el molde del Down,
  botón en tarjeta y ficha, acción en la ficha del `.build`
  y etiqueta de acción en curso para el tipo `build`.
- Fuera, con su PR: Update con pull y digest, últimas
  acciones y webhook. Build no descarga imágenes de registro
  ni de `.image`, no reinicia contenedores y no aplica la
  imagen nueva a lo que corre.

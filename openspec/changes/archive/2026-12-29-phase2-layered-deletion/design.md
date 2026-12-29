# Design

## Contexto

El plan de fase 2 fija el contrato en sus decisiones 16 y 17 y
en la sección del PR 5: borrado por capas con preflight
entero, el borrado normal conserva los datos, el objeto real
exige casilla aparte sin marcar y el volumen real su nombre
escrito, puerto de borrado de Podman separado del inventario
y nada de borrado forzado. Down queda fuera, fase 3: el
borrado usa el Stop existente como paso interno y no retira
redes. La limpieza de huérfanos sigue siendo fase 4 y los
externos siguen sin acciones.

## Decisiones

- **Plan y ejecución en dos llamadas.** Como mover y
  renombrar: primero se pide el plan —el servidor resuelve
  tarjeta, servicio o recurso contra el modelo reconstruido,
  lee cada archivo y devuelve la lista exacta de archivos
  con su huella, unidades que se paran, recursos que se
  conservan con quién los comparte, objeto real si lo hay y
  bloqueos si los hay— y la confirmación enseña ese plan.
  Ejecutar repite el objetivo, las huellas enseñadas y, en
  recurso, la casilla y el nombre escrito; el servidor vuelve
  a resolver contra el modelo y exige la misma membresía y
  las mismas huellas. Si algo cambió desde el plan, no se
  ejecuta nada y se dice qué. Así la lista confirmada es la
  lista ejecutada.
- **Rutas.** `POST /api/v1/editor/cards/{id}/delete/plan` y
  `.../delete`, `POST /api/v1/editor/entities/{file}/delete/plan`
  y `.../delete` para servicio y recurso, resueltas contra el
  modelo y nacidas en el router de mutaciones, con CSRF,
  Origin y reautenticación delicada también en el plan: el
  plan enseña archivos, unidades y objetos reales, y es la
  antesala de una acción delicada.
- **Preflight entero.** Antes de tocar nada se comprueba
  todo: objetivo existente y gobernado, protección propia,
  referencias que bloquean, membresía y huellas del plan,
  nombre de volumen escrito si se pide el objeto real, copia
  previa posible y capa systemd disponible si hay algo que
  parar. Si algo bloquea, no se ejecuta nada y el error dice
  qué y por qué, con detalle estructurado. Un archivo
  inválido puede borrarse —a veces es la salida— pero su
  unidad solo se para si systemd la tiene cargada y es de
  procedencia Quadlet; si corre algo que no se puede parar
  por la unidad, el preflight bloquea y lo dice.
- **Parada.** Solo se paran los servicios cuya unidad está
  activa, con el Stop existente y resultado por servicio. Un
  servicio parado, fallido o sin contenedor no exige Stop.
  Si un Stop falla, no se borra ningún archivo y el
  resultado dice parcial: qué quedó parado y qué sigue en
  marcha. Nunca se sigue borrando con un contenedor vivo que
  debía pararse.
- **Copias de todos antes de borrar ninguno.** La copia
  previa de cada archivo sale del pipeline existente, fuera
  de la raíz, con su manifiesto y retención. Sin directorio
  de copias utilizable no se borra, como no se guarda. La
  copia se hace de los bytes tal cual: un archivo mayor de
  1 MiB o no UTF-8 también se puede borrar con su copia,
  porque el límite de edición no debe convertir un archivo
  raro en imposible de retirar; la huella del plan se
  calcula igual sobre los bytes.
- **Orden de capas.** Parar, copiar, borrar archivos en
  orden fijo, una sola recarga y, solo si la casilla lo
  pidió, borrar el objeto real por la API de Podman. Si
  borrar un archivo falla a mitad, se intenta la recarga
  igualmente para que systemd olvide lo ya borrado y el
  resultado lista borrados, no borrados y copias. Si la
  recarga falla con archivos ya fuera, parcial dicho con las
  copias listadas. Si Podman se niega a borrar el objeto
  real —imagen en uso, red con contenedores, volumen en
  uso— el resultado dice archivo fuera y objeto todavía
  presente, sin forzar y sin fingir éxito entero. Si el
  objeto real ya no existe, la capa se dice ya ausente y no
  es parcial: el estado pedido ya era ese.
- **Recurso referenciado bloqueado.** Quién lo usa sale del
  grafo del modelo, incluidas las referencias por nombre
  crudo y las de la tarjeta propia. El plan lo enseña como
  bloqueo con la lista de servicios y tarjetas, y ejecutar
  lo rechaza igual aunque el panel se salte el plan. Sin
  casilla que lo desbloquee.
- **Objeto real resuelto contra el modelo.** Volumen, red e
  imagen se borran por el nombre o id real que el modelo
  resolvió, nunca por un nombre libre del cliente. En
  `.build` y `.image` la casilla borra la imagen resultante
  o declarada. La unidad del recurso no se para antes: el
  archivo se va, la recarga olvida la unidad y Podman juzga
  el objeto; si algo lo usa todavía, se niega y se dice. No
  se inventa un Down de recurso.
- **Conservados exactos.** El plan de servicio y tarjeta
  lista los recursos referenciados que se conservan, con los
  compartidos y con quién. El de recurso sin casilla dice
  que el objeto real se conserva; con casilla, qué objeto se
  va y que los datos del volumen no tienen vuelta atrás.
- **Registro por capa.** Cada capa —parar, copiar, borrar
  archivo, recargar, borrar objeto real— se registra en el
  journal con actor, objetivo y resultado, nunca con
  contenido ni secretos.
- **El genérico muere.** `DELETE /api/v1/quadlets/{name}`, su
  servicio, su cliente y su confirmación genérica se retiran
  en este PR. `GET /api/v1/quadlets/{name}` se queda para la
  ficha de inspección.

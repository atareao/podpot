# Proposal

## Why

El PR 4 de la fase 2 dejó mover y renombrar por etiqueta, pero
borrar todavía es el `DELETE` genérico heredado: un solo clic
con confirmación genérica que se lleva el archivo sin parar la
unidad, sin copia previa, sin mirar referencias y sin
distinguir archivo, unidad y objeto real. Es el PR 5 del plan
`plans/PLAN-034.md`: borrado por capas con preflight entero,
para que el borrado normal conserve los datos y el objeto real
solo se vaya cuando se pide expresamente.

## What Changes

- Borrar un servicio o una tarjeta entera: confirmación con la
  lista exacta de archivos, unidades y recursos que se
  conservan; para sus contenedores en marcha con el Stop
  existente, copia previa de cada archivo, borra los
  `.container`, una sola recarga de systemd y conserva
  volúmenes, redes e imágenes. Down queda fuera: es fase 3.
- Borrar un recurso referenciado queda bloqueado diciendo qué
  servicios y tarjetas lo usan, incluidas las referencias por
  nombre crudo. Sin casilla que lo desbloquee: primero se
  quita la referencia editando, luego se borra.
- Borrar un recurso no referenciado borra por defecto solo el
  archivo Quadlet, con copia previa y recarga. Una casilla
  aparte sin marcar pide borrar también el objeto real
  —volumen con sus datos, red o imagen— por la API de Podman,
  sin borrado forzado. Para el volumen real hay que escribir
  su nombre exacto, comprobado también en el servidor.
- Preflight entero antes de tocar nada y resultado por capas
  dicho parcial: si un Stop falla no se borra ningún archivo;
  si el objeto real se niega, el archivo ya fuera y el objeto
  todavía presente se dicen como tales, sin fingir éxito.
- Puerto de borrado de Podman separado del inventario de solo
  lectura, con su doble para tests.
- La tarjeta propia de podpot y su servicio siguen con borrar
  bloqueado y su motivo; un recurso que ella usa se trata
  como referenciado por ella.
- Reautenticación delicada para todo borrado, también en el
  plan, y registro en el journal por capa sin contenido.
- El `DELETE /api/v1/quadlets/{name}` genérico y su
  confirmación de un clic mueren en este PR; la consulta
  `GET` de la definición se queda.

## Capabilities

### Modified Capabilities

- `editor`: borrado por capas sobre el pipeline de copias,
  con plan exacto por huellas, preflight entero y parcial
  dicho por capas.
- `modelo`: el borrado se resuelve contra el grafo —tarjeta,
  servicio o recurso, quién usa qué— y la instantánea
  siguiente refleja lo borrado y lo conservado.
- `ui`: confirmaciones exactas de borrado de servicio,
  tarjeta y recurso, con casilla de objeto real sin marcar y
  nombre de volumen escrito; fuera la confirmación genérica.
- `api-shell`: rutas de plan y ejecución del borrado tras el
  gate, con CSRF y reautenticación reciente, y retirada del
  `DELETE` genérico de quadlets.

## Impact

- Backend: puerto de borrado de Podman con cliente y doble,
  orquestación por capas con preflight, rutas de API y
  errores con detalle por capas.
- Frontend: tipos y cliente del borrado, diálogo de
  confirmación exacta en el panel, avisos por la página de
  unidades.
- Sin dependencia nueva y sin tocar workflows ni despliegue.

# Proposal

## Why

La fase 1 dejó el panel enseñando la casa: tarjetas por etiqueta,
recursos sin dueña y tres verdades con discrepancias. Escribir sigue
siendo el formulario tipado con su guarda canónica, que bloquea
editar cualquier archivo con comentarios o claves no modeladas. Este
es el PR 1 de la fase 2 del plan `plans/PLAN-034.md`: los cimientos
del guardado seguro en backend, antes de que el panel tenga editor.

## What Changes

- Puerto de validación con el generador Quadlet en `--dryrun`, con
  implementación real por CLI sin shell, plazo y salida acotada, y
  doble solo en tests. Sin generador alcanzable no se guarda ningún
  Quadlet: abrir sí, guardar, crear por el pipeline y restaurar no,
  con el motivo y la ruta o el montaje que falta.
- Validación en contexto: temporal con los archivos Quadlet de la
  raíz y el candidato sustituido o añadido, generador apuntado a ese
  directorio con `QUADLET_UNIT_DIRS` y limpieza siempre.
- Pipeline de guardado seguro: huella de contenido contra disco,
  validación previa, copia previa restaurable fuera de la raíz,
  guardado atómico con permisos conservados, `daemon-reload` sin
  reiniciar y resultado que distingue guardado, sin cambios,
  conflicto, no valida, sin generador, sin copia posible y recarga
  fallida con la copia listada para restaurar.
- Copias previas con manifiesto, permisos cerrados y retención de
  20 por archivo y 90 días. Sin directorio de copias escribible no
  hay guardado.
- API de contenido crudo de Quadlets descubiertos: abrir con texto,
  huella, copias y estado del generador; guardar con huella base;
  listar copias; restaurar por el mismo pipeline. Tras el gate, con
  CSRF en mutaciones y reautenticación delicada para guardar y
  restaurar. La API tipada actual convive intacta en este PR y el
  panel no cambia.
- Marca de cambio pendiente de aplicar en el modelo, derivada de la
  fecha del archivo frente al arranque de la unidad, con tarjetas
  afectadas en recurso compartido y estado desconocido si la fecha
  de arranque no se conoce.
- Configuración nueva: `PODPOT_QUADLET_GENERATOR` y
  `PODPOT_BACKUP_DIR`, y ejemplo de despliegue con los montajes
  mínimos comentados del generador y del directorio de copias, sin
  adelantar el HOME completo de la fase 6.

## Capabilities

### New Capabilities

- `editor`: validación con el generador, pipeline de guardado
  seguro, copias previas, conflicto por huella y restauración.

### Modified Capabilities

- `config`: variables del generador y de copias previas, con sus
  defectos y su estado no alcanzable o sin resolver.
- `modelo`: marca de cambio pendiente de aplicar en servicio,
  recurso y tarjeta, con afectadas y desconocido honesto.
- `api-shell`: rutas de contenido del editor, límite de cuerpo
  propio y detalle estructurado en el error cuando el desenlace lo
  necesita.

## Impact

- Backend: módulo `editor` nuevo, rutas de contenido, variables de
  configuración, fecha de arranque de la unidad en la lectura del
  modelo y marca pendiente en la instantánea.
- Ejemplo de despliegue y guía de qué pasa sin generador
  alcanzable: el editor de Quadlets queda en solo lectura hasta
  montar el generador.
- Frontend intacto: sigue editando por formulario tipado con su
  guarda hasta el PR 2, que pone el editor en el panel y retira la
  vía tipada.

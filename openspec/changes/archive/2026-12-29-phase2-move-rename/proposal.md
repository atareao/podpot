# Proposal

## Why

El PR 3 de la fase 2 dejó editables los archivos referenciados,
pero agrupar un servicio en otra tarjeta o renombrar una tarjeta
todavía obliga a abrir cada `.container` y tocar a mano su
etiqueta. Es el PR 4 del plan `plans/PLAN-034.md`: mover y
renombrar reescribiendo solo `Label=podpot.stack=...`, con la
lista exacta antes de tocar nada y validación de todos los
candidatos antes de escribir ninguno.

## What Changes

- Mover un servicio a una tarjeta existente, a una tarjeta nueva
  por nombre o sacarlo a tarjeta propia quitando la etiqueta,
  reescribiendo solo la línea de etiqueta dentro de `[Container]`
  y conservando el resto del archivo byte a byte.
- Renombrar una tarjeta entera aplicando la misma reescritura a
  todos sus servicios de una vez. Renombrar archivos y unidades
  queda fuera.
- Antes de confirmar se enseña el plan exacto: archivos que se
  tocan, tarjeta origen, tarjeta destino y si el destino ya
  existe y los servicios se unen a él. Nunca se unen en silencio.
- Ejecutar exige las huellas enseñadas en el plan. Si un
  candidato entra en conflicto, no valida con el generador o no
  se puede reescribir sin ambigüedad, no se escribe ninguno y se
  dice cuál y por qué.
- Validación del conjunto en un mismo contexto temporal con
  todos los candidatos sustituidos, copias previas de todos,
  escritura atómica de todos y una sola recarga de systemd, sin
  reiniciar contenedores. Sin generador alcanzable, mover y
  renombrar se bloquean como todo guardado de Quadlet.
- Si la escritura falla a mitad, los ya escritos se restauran
  desde su contenido anterior y el resultado dice parcial con la
  lista exacta de lo restaurado y lo que no se pudo restaurar.
- Reautenticación delicada como cualquier edición, registro en
  el journal con origen, destino y resultado, sin contenido.
- La tarjeta propia de podpot no se mueve ni se renombra por
  esta vía, y tampoco se une otro servicio a su tarjeta: el
  plan no lo permite expresamente y queda protegida. Editar su
  Quadlet validado sigue permitido como hasta ahora.
- La agrupación nueva se ve en el panel en cuanto se reconstruye
  el modelo, porque sale del archivo; lo que corre sigue con la
  etiqueta anterior hasta su próximo reinicio y la marca de
  cambio pendiente lo dice.

## Capabilities

### Modified Capabilities

- `editor`: reescritura de la etiqueta de tarjeta por el
  pipeline seguro, de uno en uno y en conjunto, con plan previo
  por huellas y parcial dicho parcial.
- `modelo`: la agrupación sigue saliendo solo de la etiqueta;
  mover o renombrar cambia la tarjeta en la siguiente
  instantánea y marca pendiente lo que corre con la anterior.
- `ui`: mover servicio y renombrar tarjeta desde el panel con
  destino existente, nuevo o tarjeta propia, confirmación con
  la lista exacta y avisos de unión, bloqueo y parcial.
- `api-shell`: rutas de plan y ejecución de mover y renombrar
  tras el gate, con CSRF y reautenticación reciente, y detalle
  estructurado del bloqueo o del parcial.

## Impact

- Backend: reescritor de etiqueta conservador, validación de
  conjunto en el puerto del generador, pipeline múltiple sobre
  el de copias y conflicto, rutas de API y errores con detalle.
- Frontend: tipos y cliente de mover y renombrar, diálogos en
  el panel con plan exacto y confirmación, avisos por la
  página de unidades.
- Sin dependencia nueva y sin tocar workflows ni despliegue.

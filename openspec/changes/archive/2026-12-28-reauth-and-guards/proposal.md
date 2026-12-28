# Proposal

## Why

La sesión dura 7 días desde el PR 4, pero ninguna acción delicada mira
cuándo se autenticó de verdad el operador: una cookie robada o una pestaña
olvidada puede borrar y editar Quadlets durante una semana. Además quedan
dos peligros actuales: la edición tipada reescribe el fichero desde los
campos modelados y pierde en silencio comentarios, claves desconocidas y
secciones ajenas, y podpot puede pararse o borrarse a sí mismo desde el
panel. Las acciones y los logs tampoco comprueban que la unidad sea una
Quadlet reconocida, y el doble fake de systemd puede pedirse en un binario
de release. Este es el PR 6 de la fase 0 del plan `plans/PLAN-032.md`.

## What Changes

- Acciones delicadas en fase 0: borrar una Quadlet, editar una Quadlet y
  reiniciar la unidad propia declarada. Exigen `auth_time` de hace 15
  minutos o menos; si falta o es más viejo, `403` con código
  `reauth_required` y no se ejecuta nada. Crear, arrancar, parar y
  reiniciar unidades ordinarias no piden reautenticación.
- Step-up OIDC: el login de reautenticación lleva `prompt=login` y
  `max_age=0` (el normal, ninguno de los dos) y un retorno local validado
  —una sola barra inicial, sin barra invertida ni controles, longitud
  acotada; externo o inválido cae a la raíz—. El callback de step-up exige
  ID token válido, lista permitida, el mismo `sub` que la sesión existente
  si la había y `auth_time` presente y fresco; si el proveedor no devuelve
  `auth_time` fresco, falla cerrado. Tras el step-up se emite cookie nueva
  con `auth_time` actualizado conservando el `jti` de la misma sesión y se
  vuelve a la ruta local; la acción delicada no se reejecuta sola.
- El panel detecta `reauth_required`, guía a reautenticarse con retorno
  local y, si se estaba editando, guarda el borrador del formulario en
  `sessionStorage` solo al saltar a reautenticar, lo restaura al volver a
  la misma Quadlet y lo borra al guardar o cancelar. El borrado no se
  reejecuta solo tras reautenticar.
- Edición bloqueada si el fichero actual difiere del render canónico de
  sus campos modelados: `409` con código `unmodelled_content`, incluidos
  comentarios, claves desconocidas, secciones ajenas y formato no
  canónico, con el fichero intacto. La edición canónica sigue funcionando
  tras la reautenticación reciente.
- Identidad propia declarada con `PODPOT_SELF_UNIT` y
  `PODPOT_SELF_QUADLET`: si se declara una deben declararse las dos,
  validadas. Parar la unidad propia da `403` con código `protected_unit`;
  borrar o editar su Quadlet, también; reiniciarla exige step-up y una
  confirmación en el panel que avisa del corte. Sin declaración, podpot no
  adivina por nombre. El listado publica qué unidad es la propia para que
  el panel avise y deshabilite lo protegido.
- Acciones y logs solo sobre Quadlets reconocidas: accionar o pedir logs
  de una unidad que no sea Quadlet da `404` con código `unit_not_found`
  aunque systemd la conozca, sin llamar a `StartUnit`, `StopUnit` ni
  `RestartUnit`. La comprobación vive también en la capa systemd.
- En binario de release, `PODPOT_SYSTEMD=fake` no arranca: es un error de
  configuración. El fake sigue disponible en tests y desarrollo debug.
- Sin Quadlet de ejemplo ni guía de migración: eso es el PR 7.

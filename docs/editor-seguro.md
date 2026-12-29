# Editor seguro: generador y copias previas

Estado: editor en el panel (fase 2, PR 2). La ruta diferida del
editor edita el texto entero, la creación por los tres caminos termina
en él con plantilla y el formulario tipado con su guarda canónica
murió. Los archivos referenciados llegan en el PR 3.

## Qué hace guardar

- Valida el candidato con el generador Quadlet en `--dryrun`, en
  contexto: los Quadlets de la raíz y el candidato sustituido o
  añadido, apuntando el generador a ese temporal con
  `QUADLET_UNIT_DIRS`. Si el generador lo rechaza, el archivo queda
  intacto y su salida se enseña recortada a quien guarda.
- Compara la huella del contenido contra el disco justo antes de
  escribir. Si el archivo cambió desde que se abrió, guardar se
  bloquea enseñando el contenido actual: el cambio ajeno no se pisa
  en silencio.
- Copia la versión anterior fuera de la raíz descubierta, con
  manifiesto —ruta original, fecha, huella y quién guardó—,
  permisos cerrados y retención de 20 copias por archivo y 90 días.
- Escribe atómicamente conservando los permisos, pide
  `daemon-reload` y no reinicia nada. El modelo marca el cambio
  pendiente de aplicar hasta que lo que corre arranque después del
  guardado, con las tarjetas afectadas si el archivo es un recurso
  compartido.
- Restaurar una copia pasa por el mismo camino: conflicto,
  validación, copia de lo sustituido, atómico y recarga.
- El contenido editable se acota a 1 MiB.

## Qué montar

El ejemplo `examples/podpot.container` trae los montajes mínimos
comentados:

- El generador del anfitrión en solo lectura y en la misma ruta,
  con `PODPOT_QUADLET_GENERATOR` declarando esa ruta. La ruta
  depende de la distribución: el generador de usuario
  (`podman-user-generator`), el de sistema con `--user`, o el
  binario `quadlet` de Podman. Sin variable, podpot busca esas
  rutas conocidas en el sistema de archivos visible.
- El directorio de copias previas en la misma ruta dentro y fuera,
  con `PODPOT_BACKUP_DIR`. Sin variable cuelga del estado del
  usuario: `$XDG_STATE_HOME/podpot/backups` o
  `~/.local/state/podpot/backups`. Siempre fuera de la raíz
  descubierta.

Esto no es el despliegue especificado completo: el HOME entero, el
journal y la identidad automática llegan en la fase 6.

## Sin generador alcanzable

Sin generador no se guarda ningún Quadlet. Abrir el contenido,
listar copias y el resto del panel funcionan igual; guardar, crear
por el pipeline y restaurar se bloquean con el motivo y la ruta
declarada o las rutas buscadas, sin tocar el disco. No hay vía
degradada de guardar sin validar: el generador es el único juez de
si un candidato es un Quadlet válido, y una segunda verdad propia se
desincronizaría cuando Podman evolucione.

Sin directorio de copias resoluble o escribible pasa lo mismo: sin
copia previa no hay guardado.

## La API de contenido

- `GET /api/v1/editor/quadlets/{file}/content`: texto, huella,
  copias y estado del generador.
- `PUT /api/v1/editor/quadlets/{file}/content`: contenido y huella
  base. Guardar es delicado: reautenticación si la última fue hace
  más de 15 minutos, y la Quadlet propia sigue bloqueada hasta que
  el editor llegue al panel.
- `GET /api/v1/editor/quadlets/{file}/backups`: las copias previas.
- `POST /api/v1/editor/quadlets/{file}/restore`: copia por
  identificador opaco y huella base, también delicado.

Los desenlaces que necesitan detalle lo llevan en `details` dentro
de la envoltura de error: contenido y huella actuales en conflicto
(`content_conflict`), salida del generador cuando no valida
(`generator_rejected`), rutas buscadas sin generador
(`generator_unavailable`), copia y huella cuando la recarga falla
con el archivo ya guardado (`reload_failed_after_save`) y tamaño y
límite cuando el contenido no cabe (`content_too_large`). El
contenido editado y la salida del generador nunca van al journal.

# PLAN-034 — Fase 2: editor seguro y ciclo de vida por capas

> **Archivado al cerrar la fase 2** con el PR 6 de cierre: los seis
> PR entraron en `development` (#91 a #95 y el cierre), los
> criterios de salida de abajo están comprobados contra el código
> y la puerta de release sigue abierta —ejemplo probado en la
> máquina de Lorenzo con el generador montado validando contra su
> Podman real, ligereza medida allí y aprobación expresa antes de
> `main` o release—. Documento de cierre:
> `docs/FEATURE-005-phase2-editor.md`.

Plan de la fase 2 de podpot: convertir el panel que ya enseña la
casa en el panel que puede tocarla sin romperla. Editor de texto de
Quadlets y de cualquier ruta referenciada accesible, guardado que
valida con el generador antes de tocar el archivo, copia previa
restaurable, conflicto bloqueante con diferencia, creación que
termina en editor, mover y renombrar por etiqueta y borrado por
capas. Se ejecuta en PR secuenciales a `development`, cada uno con
su change de OpenSpec aprobado antes que el código y el panel
habitable tras cada fusión. No se fusiona nada a `main` ni se
publica release durante la fase: la puerta sigue abierta (ejemplo
probado en el entorno de Lorenzo, ligereza medida allí y aprobación
expresa).

## PR de la fase

| Orden | PR | Rama | Estado |
|---:|---|---|---|
| 1 | Cimientos del guardado seguro en backend | `feature/safe-save-foundations` | hecho en este PR: generador por puerto, validación en contexto, copias previas, conflicto por huella, API de contenido y marca de cambio pendiente, sin tocar el panel |
| 2 | Editor en el panel y creación que termina en editor | `feature/editor-panel` | hecho en este PR: editor diferido con resaltado propio, creación que termina en editor, copias en la ficha, marca pendiente con botón; fuera formulario tipado, aviso provisional y guarda canónica; tarjeta propia editable |
| 3 | Archivos referenciados editables | `feature/referenced-files-editor` | hecho en este PR: cualquier ruta referenciada accesible editable resuelta contra el modelo, secretos incluidos, con reauth al abrir, copia/conflicto/atómico sin generador ni recarga, enlace al destino y montaje que falta enseñado |
| 4 | Mover servicio y renombrar tarjeta | `feature/move-and-rename-card` | hecho en este PR: plan exacto por huellas con unión sabida, reescritura solo de la etiqueta byte a byte en el resto, validación del conjunto en un contexto, copias de todos, una recarga sin reiniciar y parcial restaurado y dicho; tarjeta propia de podpot protegida también aquí |
| 5 | Borrado por capas | `feature/layered-deletion` | hecho en este PR: plan exacto y preflight entero, servicio y tarjeta paran y borran solo sus `.container` conservando recursos, recurso referenciado bloqueado diciendo quién lo usa, casilla de objeto real sin marcar con nombre de volumen escrito, copias previas de bytes, puerto de borrado de Podman separado sin forzado y parcial por capas dicho parcial; fuera el `DELETE` genérico |
| 6 | Cierre de la fase 2 | `chore/phase2-closeout` | hecho en este PR: la definición leída pierde la cara de escritura tipada, documentación en estado hecho con trampas nuevas en `AGENTS.md`, guardas de publicación de la fase, documento de cierre y este plan archivado |

## Decisiones que aplica la fase

- Cualquier ruta referenciada accesible es editable, incluidos
  secretos y credenciales, sin valla de HOME ni exclusión de
  secretos. Decisión cerrada de Lorenzo contra el voto de Bautista.
- Guardar valida con el generador en `--dryrun` en contexto, copia
  antes fuera de la raíz, guarda atómicamente, recarga y no
  reinicia. Sin generador alcanzable no se guarda ningún Quadlet.
- Límite de edición de 1 MiB, conflicto en disco bloqueante con
  diferencia enseñada y copia previa restaurable con retención de
  20 por archivo y 90 días.
- Crear por los tres caminos termina en el editor con plantilla
  mínima válida y no arranca nada. No se crea `.pod`, `.kube` ni
  `.artifact`.
- Mover y renombrar tarjeta es reescribir solo la etiqueta;
  renombrar archivos y unidades queda fuera.
- Borrado por capas: el borrado normal conserva los datos aunque el
  archivo se vaya; el recurso real exige casilla aparte y el volumen
  real su nombre escrito.
- Reautenticación delicada tras 15 minutos para editar, restaurar,
  mover, renombrar y borrar. Todos los permitidos pueden todo.
- Tarjeta propia protegida: Stop, Down y borrar bloqueados; editar
  su Quadlet se permite validado sin aplicar hasta el reinicio.
- Sin base de datos nueva: copias en disco y registro en el journal,
  nunca con contenido editado ni secretos.
- Fuera de la fase, con su fase nombrada: acciones completas y logs
  de journald (fase 3), consumo, terminal y limpieza (fase 4),
  actualizaciones y ajustes (fase 5), despliegue especificado
  completo y bilingüismo (fase 6).

## Criterios de salida — comprobados al cerrar

- Todo Quadlet descubierto se edita como texto entero validando con
  el generador antes de tocar el archivo; sin validación o sin
  generador no se guarda.
- Guardar copia antes, guarda atómicamente, recarga sin reiniciar y
  marca cambio pendiente de aplicar con las tarjetas afectadas; la
  copia se restaura por el mismo pipeline.
- El conflicto bloquea y enseña la diferencia; ninguna salida pisa
  el cambio ajeno sin decisión explícita.
- Crear termina en editor con plantilla y no arranca nada; sin aviso
  provisional, sin formulario tipado y sin guarda canónica.
- Cualquier ruta referenciada accesible se edita con la misma red;
  lo no accesible dice el montaje que falta y lo no referenciado no
  se abre.
- Mover y renombrar reescriben solo la etiqueta con lista exacta y
  validación previa de todos los candidatos.
- Borrar separa archivo, unidad y recurso real conservando datos
  por defecto.
- CI en verde en cada PR: backend, frontend, publicación e imagen
  sin push.
- Cerrar la fase no autoriza release: la puerta sigue pendiente, con
  la prueba del generador montado en la máquina de Lorenzo añadida.

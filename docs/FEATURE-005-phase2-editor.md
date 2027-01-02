# FEATURE-005 — phase2-editor

*Nota de archivo: documento histórico o interno conservado solo en español. Las guías vivas están en español e inglés; esta no se finge bilingüe.*

> Implementación de la fase 2 del plan `plans/PLAN-034-ARCHIVED.md`,
> en seis PR secuenciales a `development` (#91 a #95 y el PR 6 de
> cierre). Estado: **entregada en `development`** al fusionar el
> PR 6; la release posterior espera a la puerta de release, que
> sigue abierta.

## Qué entrega

- **Cimientos del guardado seguro** (PR 1): generador Quadlet por
  puerto con validación en contexto en `--dryrun` exigiendo el
  bloque de la unidad esperada, falla cerrado sin generador
  alcanzable, conflicto por huella de contenido, copias previas
  fuera de la raíz con retención de 20 por archivo y 90 días, API
  de contenido con reautenticación delicada y marca de cambio
  pendiente de aplicar en el modelo.
- **Editor en el panel** (PR 2): texto entero en ruta diferida con
  resaltado propio, creación por los tres caminos terminando en
  editor con plantilla, conflicto con diferencia y tres salidas,
  copias restaurables desde la ficha, marca pendiente con botón
  que reinicia solo lo afectado que ya corría y Quadlet propia
  editable validada sin aplicar hasta el reinicio. Fuera el
  formulario tipado, el aviso provisional y la guarda canónica.
- **Archivos referenciados editables** (PR 3): cualquier ruta
  referenciada accesible resuelta contra el modelo, secretos
  incluidos y sin valla de HOME, nunca ruta libre del cliente;
  reautenticación también al abrir, copia, conflicto y atómico
  sin generador ni recarga, enlace editado en su destino y
  montaje exacto enseñado cuando la ruta no se alcanza.
- **Mover y renombrar por etiqueta** (PR 4): solo la línea
  `Label=podpot.stack=...` reescrita y el resto byte a byte, plan
  exacto por huellas con la unión enseñada, validación del
  conjunto en un contexto, copias de todos antes de escribir
  ninguno, una recarga sin reiniciar y parcial restaurado y
  dicho. La tarjeta propia no se mueve ni se renombra.
- **Borrado por capas** (PR 5): plan exacto y preflight entero;
  servicio y tarjeta paran y borran solo sus `.container`
  conservando recursos y datos, el recurso referenciado bloquea
  diciendo quién lo usa, el objeto real exige casilla aparte sin
  marcar y el volumen real su nombre escrito, con puerto de
  borrado de Podman separado y sin forzado. Fuera el `DELETE`
  genérico.
- **Cierre** (PR 6): la lectura de la definición pierde la cara
  de escritura tipada, documentación en estado hecho, guardas de
  publicación de la fase y plan archivado. Guía del editor en
  `docs/editor-seguro.md`.

## Qué no entrega

Acciones completas —Down, Build, Update— y logs de journald
(fase 3), consumo, terminal y limpieza protegida por referencias
—los externos siguen sin salida hasta entonces— (fase 4),
actualizaciones gobernadas y ajustes (fase 5), despliegue
especificado completo con HOME entero e interfaz bilingüe
(fase 6). La política `AutoUpdate=` se enseña, no se gobierna
todavía. Sin generador alcanzable el editor de Quadlets es de
solo lectura: no hay guardado degradado aceptable.

## Puerta de release

Cerrar la fase 2 no la cierra. Sigue haciendo falta, antes de
`main` o release: aprobación expresa, ejemplo Quadlet probado en
la máquina de Lorenzo —incluido que `%h` y `%t` expanden y que el
generador montado valida de verdad contra su Podman—, línea base
de ligereza medida allí con el método de `docs/ligereza.md`,
notas con la ruptura de la API tipada y el borrado genérico, y
versión destino sin tag ni imagen previos.

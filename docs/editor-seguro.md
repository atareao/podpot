# Editor seguro: generador y copias previas

[English](editor-seguro.en.md)

Estado: editor seguro completo y ciclo de vida por capas, con la
fase 2 cerrada en `development`. La ruta diferida del editor edita
el texto entero, la creación por los tres caminos termina en él
con plantilla, y no queda vía de escritura por campos modelados:
crear, editar, mover, renombrar y borrar pasan por el pipeline
seguro y sus planes exactos.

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

## Archivos referenciados

Cualquier ruta referenciada a la que el proceso tenga acceso es
editable, secretos y credenciales incluidos, sin valla de HOME. La
identidad no es una ruta libre del cliente: es la entidad que lo
declara más la clave y el valor declarados, y el servidor lo resuelve
contra las referencias del modelo. Lo no declarado no se abre aunque
exista: el editor no es un lector de archivos arbitrarios.

- Abrir también pide reautenticación reciente, porque enseña el
  contenido. Listar copias, guardar y restaurar, igual.
- Guardar lleva copia previa, huella, conflicto bloqueante y
  escritura atómica, pero no valida con el generador ni recarga
  systemd: sin generador alcanzable los referenciados se siguen
  guardando. Queda pendiente de aplicar en las tarjetas afectadas.
- Un enlace simbólico se edita en su destino y se dice: se enseña la
  ruta real, se guarda sobre el destino con sus permisos y el enlace
  sigue siendo enlace.
- La resolución expande `%h`, `%%`, `~` y relativos contra la raíz.
  Un especificador que no se sabe expandir se enseña no accesible con
  su motivo, sin inventar montaje.
- Si el archivo no existe pero su directorio padre sí, es una
  referencia rota y no se crea en silencio. Si ni el padre existe,
  desde dentro no se distingue montaje ausente de árbol ausente: se
  enseña no accesible con el montaje exacto que lo resuelve, en forma
  `Volume=<padre>:<padre>:rw`. Un directorio referenciado es un
  montaje válido, no una referencia rota, y no se edita como texto.
- Si la ruta real es un Quadlet descubierto, no se edita por la vía
  referenciada: se enlaza a su editor de Quadlet, con validación y
  recarga.
- El contenido nunca va al journal ni a la URL. El registro dice qué
  archivo y qué tarjetas, nunca qué llevaba dentro.

## Mover y renombrar por etiqueta

Mover un servicio a otra tarjeta, a una nueva por nombre o a
tarjeta propia quitando la etiqueta, y renombrar una tarjeta
entera, reescribe solo la línea `Label=podpot.stack=...` dentro de
`[Container]` de cada archivo afectado. El resto queda byte a
byte: comentarios, orden, claves desconocidas y fines de línea.
Renombrar archivos y unidades no se hace por esta vía.

- Antes de confirmar se enseña el plan exacto: archivos que se
  tocan con su huella, origen, destino y si el destino ya existe
  y los servicios se unen a él. Nunca se unen en silencio.
  Ejecutar exige esa membresía y esas huellas; si un archivo
  cambió, no se escribe ninguno y se nombra el que entró en
  conflicto.
- La validación es del conjunto en un mismo contexto con todos
  los candidatos sustituidos. Sin generador alcanzable, ejecutar
  se bloquea como todo guardado de Quadlet.
- Se copia antes cada archivo, se escriben todos atómicamente y
  se pide una sola recarga, sin reiniciar ningún contenedor. Lo
  que corre queda pendiente de aplicar. Si la escritura falla a
  mitad, lo escrito se restaura y el parcial se dice con su
  lista.
- Lo ambiguo se bloquea con motivo y se arregla en el editor:
  etiqueta repetida con valores distintos o sin valor, línea
  continuada o compartida con otras claves, o nombre destino
  inválido. La tarjeta propia de podpot no se mueve ni se
  renombra ni recibe uniones.

## Qué montar

El ejemplo `examples/podpot.container` es el despliegue
completo —HOME entero en la misma ruta, ver
[`docs/despliegue.md`](despliegue.md)— y trae comentado:

- El generador del anfitrión en solo lectura y en la misma ruta,
  con `PODPOT_QUADLET_GENERATOR` declarando esa ruta. La ruta
  depende de la distribución: el generador de usuario
  (`podman-user-generator`), el de sistema con `--user`, o el
  binario `quadlet` de Podman. Sin variable, podpot busca esas
  rutas conocidas en el sistema de archivos visible.
- El directorio de copias previas dentro de HOME, con
  `PODPOT_BACKUP_DIR` declarando su ruta; con HOME completo no
  necesita montaje propio. Sin variable cuelga del estado del
  usuario: `$XDG_STATE_HOME/podpot/backups` o
  `~/.local/state/podpot/backups`. Siempre fuera de la raíz
  descubierta.

La identidad propia también se reconoce sin declararla:
el contenedor propio cruzado con el inventario de Podman
da la unidad y el Quadlet, lo declarado manda si está y
en contradicción o ambigüedad se protege la unión con el
conflicto enseñado en la zona de despliegue. Ver
[`docs/despliegue.md`](despliegue.md).

## Sin generador alcanzable

Sin generador no se guarda ningún Quadlet; los referenciados sí,
porque su red es copia, conflicto y atomicidad. Abrir el contenido,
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
  más de 15 minutos. La Quadlet propia se edita validada sin aplicar
  hasta el reinicio.
- `GET /api/v1/editor/quadlets/{file}/backups`: las copias previas.
- `POST /api/v1/editor/quadlets/{file}/restore`: copia por
  identificador opaco y huella base, también delicado.
- `GET /api/v1/editor/references/{entity}/content?key=…&value=…`:
  abre el referenciado declarado por esa entidad con esa clave y ese
  valor. Delicado también al abrir.
- `PUT /api/v1/editor/references/{entity}/content`: clave, valor,
  contenido y huella base. Sin generador ni recarga.
- `GET /api/v1/editor/references/{entity}/backups?key=…&value=…` y
  `POST /api/v1/editor/references/{entity}/restore`: copias y
  restauración del referenciado, delicados igual.
- `POST /api/v1/editor/services/{file}/move/plan` y
  `POST /api/v1/editor/services/{file}/move`: plan exacto y
  ejecución de mover un servicio de tarjeta por etiqueta.
- `POST /api/v1/editor/cards/{id}/rename/plan` y
  `POST /api/v1/editor/cards/{id}/rename`: plan exacto y ejecución
  de renombrar la tarjeta entera por etiqueta. Plan y ejecución
  son delicados igual que guardar.

Los desenlaces que necesitan detalle lo llevan en `details` dentro
de la envoltura de error: contenido y huella actuales en conflicto
(`content_conflict`), salida del generador cuando no valida
(`generator_rejected`), rutas buscadas sin generador
(`generator_unavailable`), copia y huella cuando la recarga falla
con el archivo ya guardado (`reload_failed_after_save`) y tamaño y
límite cuando el contenido no cabe (`content_too_large`). El
contenido editado y la salida del generador nunca van al journal.
Un referenciado no declarado contesta `reference_not_found` sin leer
nada; uno declarado pero no editable, `reference_not_editable` con
motivo, ruta resuelta y montaje que falta si procede.

## Borrado por capas

Borrar distingue archivo, unidad y recurso real, con plan exacto
antes de confirmar y preflight entero: si algo bloquea —recurso
referenciado, tarjeta propia protegida, huella cambiada desde el
plan, copia previa imposible o capa systemd caída con algo que
parar— no se ejecuta nada y se dice qué y por qué.

- Servicio y tarjeta: paran sus contenedores en marcha con el
  Stop existente, borran solo sus `.container`, hacen una sola
  recarga y conservan volúmenes, redes e imágenes, listados como
  conservados con sus compartidos. Si un Stop falla no se borra
  ningún archivo y el parcial se dice parcial.
- Recurso referenciado: bloqueado, diciendo qué servicios y
  tarjetas lo usan, incluidas las referencias por nombre crudo.
  Primero se quita la referencia editando; luego se borra.
- Recurso libre: por defecto solo se borra el archivo. Borrar
  también el objeto real exige una casilla aparte que nace sin
  marcar; el volumen real exige además escribir su nombre
  exacto, comprobado también en el servidor. Sin borrado
  forzado: si Podman se niega, el resultado lo dice por capas
  —archivo fuera, objeto todavía presente— sin fingir éxito.
- Todo archivo borrado deja copia previa de bytes tal cual en el
  directorio de copias, con manifiesto y la misma retención;
  también si no es UTF-8 o pasa de 1 MiB, hasta una valla de
  64 MiB por encima de la cual el borrado se bloquea y el archivo
  se retira a mano. Sin directorio de copias utilizable no se
  borra.
- Down no es esto: el borrado usa el Stop como paso interno y no
  retira redes. La limpieza de huérfanos vive en su página
  protegida por referencias, ver
  [`limpieza-protegida.md`](limpieza-protegida.md).
- Rutas: `POST /api/v1/editor/cards/{id}/delete/plan` y
  `POST /api/v1/editor/cards/{id}/delete` para la tarjeta;
  `POST /api/v1/editor/entities/{file}/delete/plan` y
  `POST /api/v1/editor/entities/{file}/delete` para servicio y
  recurso. Plan y ejecución son delicados: reautenticación si la
  última fue hace más de 15 minutos. El antiguo
  `DELETE /api/v1/quadlets/{name}` ya no existe.

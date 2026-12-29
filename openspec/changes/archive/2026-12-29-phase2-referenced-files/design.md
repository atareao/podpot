# Design

## Contexto

El plan de fase 2 fija el contrato en sus decisiones 9 a 12: marca
pendiente derivada también de referenciados, resolución contra el
modelo nunca por ruta libre, enlace simbólico editado en su destino
y apertura delicada. La decisión cerrada de Lorenzo manda sobre el
alcance: cualquier ruta referenciada accesible es editable, secretos
incluidos, sin valla de HOME.

## Decisiones

- **Identidad sin ruta libre.** Un referenciado se nombra por la
  entidad que lo declara, la clave y el valor exactos escritos en su
  archivo. Abrir y listar copias llevan clave y valor en la consulta;
  guardar y restaurar los llevan en el cuerpo junto al contenido o la
  copia. El servidor reconstruye el modelo, busca esa tripleta entre
  las referencias de sistema de archivos y solo entonces toca el
  disco. Una tripleta repetida declara el mismo archivo y comparte
  identidad. Lo no declarado contesta `reference_not_found` sin leer
  nada, aunque la ruta exista; lo declarado pero no editable
  contesta `reference_not_editable` con motivo, ruta resuelta y
  montaje que falta si procede. El valor declarado puede viajar en la
  consulta porque ya lo publica el modelo autenticado; el contenido
  nunca viaja en URL.
- **Expansión.** `%h` se expande con el HOME de la configuración y
  `%%` es un porcentaje literal. `~` y `~/…` también se expanden con
  ese HOME, porque es como el usuario escribe la misma ruta; `~otro`
  no se adivina. Cualquier otro especificador `%x` se enseña no
  accesible con su motivo, sin montaje inventado. Sin HOME conocido,
  `%h` y `~` se enseñan no accesibles diciendo que falta declarar el
  HOME del despliegue. Una ruta relativa se resuelve contra la raíz
  de Quadlets y se normaliza léxicamente —`.` y `..`— sin seguir
  enlaces para componerla; si al salir de la raíz el archivo existe y
  es regular, es accesible como cualquier otra ruta.
- **Accesible, roto, no accesible y no regular.** El juicio sale del
  disco visible, no de una lista de montajes supuesta. Si la ruta
  existe y su destino real es un archivo regular, es accesible y
  editable esté donde esté. Si existe y no es regular —directorio,
  FIFO, dispositivo o socket— se enseña no regular con su clase y no
  se abre: un `Volume=` a un directorio es un montaje válido, no una
  referencia rota. Si no existe pero su directorio padre sí, es
  referencia rota: el archivo falta y no se crea en silencio. Si ni
  el padre existe, se enseña no accesible y el montaje exacto que
  falta es el directorio padre en la misma ruta dentro y fuera, en
  forma `Volume=<padre>:<padre>:rw`, porque desde dentro no se puede
  distinguir un montaje ausente de un árbol ausente y montar el padre
  es la acción que lo resuelve. Un enlace roto es referencia rota. Un
  fallo de permisos es no accesible con motivo de permisos y sin
  montaje, porque el montaje ya está y lo que falta es permiso. El
  `EnvironmentFile=` opcional ausente se enseña roto sin discrepancia
  bloqueante, como hoy no bloquea.
- **Quadlet referenciado.** Si la ruta real es un Quadlet descubierto
  en la raíz, la referencia se enseña accesible pero no editable por
  la vía referenciada, con enlace a su editor: editarlo por la puerta
  de atrás saltaría la validación con el generador y la recarga. La
  API de referenciado lo rechaza igual si se le pide directamente.
- **Pipeline sin generador ni recarga.** Abrir devuelve texto,
  huella, copias, ruta resuelta, ruta real, si hay enlace y tarjetas
  y servicios que lo usan. Guardar compara la huella contra el
  destino real, bloquea el conflicto devolviendo lo que hay en disco,
  copia la versión anterior asociada a la ruta real, escribe
  atómicamente sobre el destino conservando sus permisos y poda la
  retención. Sin cambios se dice sin-cambios, sin copia. No valida
  con el generador ni pide `daemon-reload`: `reloaded` viaja en
  falso y la marca pendiente sale de la fecha nueva. Restaurar pasa
  por el mismo camino y la copia de lo sustituido queda a su vez.
  Sin directorio de copias escribible no hay guardado, como en
  Quadlets. La escritura atómica por ruta completa se extrae de la
  de Quadlets y la comparte, manteniendo en la raíz la regla de no
  seguir enlaces.
- **Reautenticación y registro.** Abrir, listar copias, guardar y
  restaurar un referenciado piden autenticación reciente antes de
  resolver o leer: la lista de copias enseña metadatos de un secreto
  y restaurar lo sustituye. El registro dice actor, acción, entidad,
  clave, ruta real y tarjetas afectadas, nunca contenido ni huella
  del secreto. El manifiesto de copia guarda ruta real, fecha, huella
  y actor, como el de Quadlets; la copia misma va `0600` en
  directorio `0700`.
- **Marca pendiente.** La fecha de modificación del destino real
  entra en la derivación: un servicio en marcha con un referenciado
  editable más nuevo que su arranque queda pendiente con su tarjeta;
  un recurso cuyo referenciado es más nuevo que el arranque de los
  servicios que lo usan queda pendiente listando tarjetas y
  servicios, y la tarjeta lo agrega como ya agrega el recurso. Sin
  fecha de arranque, desconocido honesto. Solo cuentan referenciados
  editables: un directorio montado que cambia por dentro no marca,
  porque su fecha no dice qué archivo cambió.
- **Panel.** La ficha enseña cada referencia de archivo con su ruta
  resuelta y, según el caso, botón de abrir en el editor, enlace al
  editor del Quadlet destino, o motivo con el montaje exacto que
  falta. El editor de referenciado vive en la ruta diferida actual
  con modo propio, enseña ruta y ruta real si hay enlace, avisa de
  que guardar no recarga systemd ni reinicia nada y que quedará
  pendiente de aplicar, y no nace en solo lectura por falta de
  generador. Copias y restaurar viven en el propio editor del
  referenciado, con la misma confirmación por instancia de `App`. El
  borrador de reautenticación guarda la tripleta, el texto y la
  huella solo al saltar, como el de Quadlet.

## Riesgos

- Distinguir montaje ausente de archivo ausente desde dentro del
  contenedor es imposible cuando ni el padre existe: la regla del
  padre se dice tal cual en la interfaz y en la guía.
- El frontend no se ejecuta en esta máquina: tipos e imports
  revisados a mano y CI como primera prueba real, con consultas de
  test por texto exacto y acotadas.
- Una ruta referenciada puede apuntar a un archivo enorme o no
  UTF-8: el límite de 1 MiB y el rechazo no UTF-8 se aplican igual
  que en Quadlets, sin entregar contenido parcial.

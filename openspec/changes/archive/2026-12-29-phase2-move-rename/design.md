# Design

## Contexto

El plan de fase 2 fija el contrato en su decisión 18 y en la
sección del PR 4: mover y renombrar reescriben solo la línea
`Label=podpot.stack=...` dentro de `[Container]`, la lista de
archivos es exacta antes de tocar nada, se valida todo antes de
escribir nada, una sola recarga y ningún reinicio. La clave es
fija y no configurable. Renombrar archivos y unidades queda
fuera de la primera versión.

## Decisiones

- **Plan y ejecución en dos llamadas.** Mover y renombrar se
  piden primero como plan: el servidor resuelve el servicio o la
  tarjeta contra el modelo reconstruido, lee cada archivo, juzga
  si su etiqueta se puede reescribir sin ambigüedad y devuelve
  origen, destino, si el destino ya existe, la lista exacta de
  archivos con su huella y si ya está en el destino. La
  confirmación enseña ese plan. Ejecutar repite servicio o
  tarjeta, destino y las huellas enseñadas; el servidor vuelve a
  resolver contra el modelo y exige que la membresía y cada
  huella sigan siendo las del plan. Si un archivo cambió, entró
  o salió de la tarjeta, o su etiqueta ya no es la de origen, no
  se escribe ninguno y el error nombra el archivo y el motivo.
  Así la lista confirmada es la lista ejecutada, no una foto
  vieja que se aplica a ciegas.
- **Destino que ya existe se une sabiéndolo.** El plan dice si
  el nombre destino ya es una tarjeta etiquetada y qué servicios
  tiene; la confirmación lo dice tal cual y solo entonces los
  servicios se unen a ella. Renombrar hacia un nombre existente
  es por tanto fusionar tarjetas, dicho antes de confirmar.
  Nunca se unen en silencio. Mover al destino en el que el
  servicio ya está, o renombrar al mismo nombre, es sin-cambios
  dicho como tal: ni copia, ni escritura, ni recarga.
- **Nombre de tarjeta.** El mismo criterio que la creación:
  empieza por alfanumérico ASCII y sigue con alfanuméricos,
  guión, guión bajo o punto, hasta 200 caracteres. Se valida en
  el plan y otra vez al ejecutar, antes de tocar disco, y el
  panel lo espeja para avisar sin viaje al servidor. Un nombre
  inválido bloquea con motivo y no toca ningún archivo.
- **Reescritura conservadora de la etiqueta.** Solo cuentan las
  líneas `Label=` de `[Container]`, con la clave exacta
  `podpot.stack`. Si la etiqueta efectiva existe se sustituye su
  línea conservando sangría y fin de línea; si se repite con el
  mismo valor se sustituye la primera y se retiran las demás,
  porque dejar una con el valor viejo crearía la repetida
  distinta que el modelo declara inválida; si no existe se añade
  al final de la última sección `[Container]`; al sacar a
  tarjeta propia se retira la línea. El resto del archivo queda
  byte a byte: comentarios, orden, claves desconocidas y fines
  de línea incluidos. Un `Label=` vacío reinicia las etiquetas
  acumuladas como en systemd: lo anterior a ese reinicio no es
  etiqueta efectiva y la nueva se añade después. Lo que no se
  puede reescribir sin ambigüedad se bloquea con motivo y se
  arregla en el editor: etiqueta repetida con valores distintos
  o sin valor, cualquier error de parseo del archivo, etiqueta
  en línea continuada, línea de etiqueta con más claves además
  de `podpot.stack`, o falta de sección `[Container]`.
- **Validación del conjunto.** El puerto del generador gana una
  validación de conjunto: un mismo contexto temporal con la raíz
  entera y todos los candidatos sustituidos, una sola invocación
  `--dryrun` y exigencia del bloque de unidad esperada de cada
  candidato. Si falta el bloque de uno, el rechazo lo nombra.
  Validar de uno en uno contra el disco viejo juzgaría un estado
  que nunca va a existir. Sin generador alcanzable, plan se
  puede enseñar pero ejecutar se bloquea como todo guardado de
  Quadlet: falla cerrado.
- **Escritura múltiple.** Orden del contrato: resolver y leer
  todos, comprobar huellas y etiquetas de origen, componer
  candidatos, validar el conjunto, copiar todos, re-comprobar
  huellas, escribir todos atómicamente conservando permisos,
  podar copias y una sola recarga. Si la copia de uno falla, no
  se escribe ninguno. Si una escritura falla a mitad, los ya
  escritos se restauran desde su contenido anterior por la
  misma escritura atómica y el resultado es parcial dicho
  parcial: lista de restaurados, lista de no restaurados si la
  restauración también falla y el archivo que falló, con código
  propio y detalle estructurado. Si la recarga falla con los
  archivos ya escritos, quedan escritos como en el guardado
  simple: error dicho, copias listadas y modelo avisado.
- **Tarjeta propia de podpot protegida también aquí.** El plan
  no permite expresamente moverla ni renombrarla, así que se
  trata como protegida: mover su servicio, renombrar su tarjeta
  y unir otro servicio a su tarjeta se bloquean con
  `protected_unit`. Editar su Quadlet validado sigue permitido
  sin aplicar hasta el reinicio, y parar y borrar siguen
  bloqueados. Una tarjeta propia sin etiqueta que no es la de
  podpot no se renombra como tarjeta: su servicio se mueve
  poniéndole etiqueta, que es el camino que el panel ofrece.
- **Reautenticación y registro.** Plan y ejecución piden
  autenticación reciente antes de resolver o tocar disco, como
  cualquier edición delicada; sin ella, `reauth_required` y
  nada se ejecuta. El registro dice actor, acción, tarjeta
  origen, tarjeta destino, archivos y resultado, nunca
  contenido ni salida del generador.
- **Marca pendiente.** Mover o renombrar no reinicia nada: la
  agrupación nueva sale del archivo en la siguiente instantánea
  y lo que corre nació con la etiqueta anterior, así que la
  fecha nueva del archivo marca pendiente el servicio y su
  tarjeta destino como cualquier guardado. Aplicar sigue siendo
  reiniciar lo afectado que ya corría, con su confirmación.
- **Panel.** Cada servicio no protegido ofrece mover de tarjeta
  y cada tarjeta etiquetada no protegida ofrece renombrarla.
  El diálogo de mover deja elegir tarjeta existente, tarjeta
  nueva por nombre o tarjeta propia quitando la etiqueta,
  dicho como tal; el de renombrar pide el nombre nuevo. Al
  pedir el plan se enseña la lista exacta, la unión si el
  destino existe y el aviso de que no se reinicia nada y
  quedará pendiente de aplicar lo que corre; solo entonces se
  confirma. Los bloqueos se enseñan en el propio diálogo con su
  motivo y el parcial se avisa sin resumirlo como éxito. La
  confirmación vive en el diálogo, sin confirmación estática.

## Riesgos

- Una escritura múltiple no es atómica entre archivos: la red
  es validar y copiar todo antes, y restaurar lo escrito si
  algo falla a mitad, diciendo el parcial con su lista. Un
  corte del proceso entre escritura y restauración dejaría la
  tarjeta partida con las copias previas como vuelta atrás.
- El frontend no se ejecuta en esta máquina: tipos e imports
  revisados a mano y CI como primera prueba real, con consultas
  de test por texto exacto y acotadas.
- Un archivo con la etiqueta escrita de forma exótica se
  bloquea en vez de reescribirse a ciegas: el editor sigue
  siendo la vía para esos casos.

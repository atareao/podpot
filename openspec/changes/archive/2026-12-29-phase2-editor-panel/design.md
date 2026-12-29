# Design

## Contexto

El plan de fase 2 fija el contrato del editor en sus decisiones 5,
6, 8, 9, 13 y 15. El PR 1 construyó el pipeline y la API de
contenido; este PR pone la superficie y retira la vía tipada. Los
archivos referenciados se siguen enseñando sin abrir hasta el PR 3.

## Decisiones

- **Ruta diferida propia.** Editar vive en `/editar/<archivo>` y
  crear en `/crear/editor` con el camino, el nombre y la tarjeta o
  el tipo en la consulta; ambas cargan la misma página de editor
  con `React.lazy`, fuera del chunk inicial. La página de creación
  recoge camino, nombre y tarjeta o tipo, y termina en el editor
  con la plantilla precargada: el archivo no existe hasta guardar,
  abandonar no deja nada escrito y guardar crea sin pisar.
- **Resaltado propio, sin dependencia nueva.** La decisión 13 del
  plan manda decidir la librería midiendo el bundle y bajar a área
  de texto con resaltado propio mínimo antes de subir presupuesto.
  En esta máquina no hay pnpm ni `node_modules`: no se puede medir
  el bundle ni regenerar el lock de una dependencia nueva, así que
  se aplica directamente la salida que el plan prevé. Área de
  texto con capa de resaltado INI propia —secciones, claves,
  comentarios— y números de línea sincronizados al desplazar, sin
  red, sin telemetría y sin fuentes externas. Si una librería
  merece la pena, se mide en CI o en la máquina de Lorenzo y entra
  en otro PR con su lock.
- **Diferencia en el panel.** Diferenciador por líneas propio con
  LCS acotado: si el producto de líneas supera el tope, se enseña
  el recorte por prefijo y sufijo comunes y se dice que la
  diferencia va acotada. Tres salidas en conflicto: recargar desde
  disco descartando lo editado, seguir editando sobre la huella
  nueva asumiendo que el siguiente guardado pisa el cambio ajeno
  —decisión explícita con confirmación— y copiar el texto propio.
  Ninguna pisa en silencio.
- **Detalle del error en el cliente.** La envoltura ya trae
  `details` cuando el desenlace lo necesita; el cliente lo conserva
  en `ErrorDeApi` para enseñar la salida del generador, el
  contenido en conflicto con su huella, las rutas buscadas sin
  generador y la copia de la recarga fallida.
- **Crear por la API de contenido.** `POST
  /api/v1/editor/quadlets/{file}/content` crea por el pipeline que
  ya existía sin ruta: valida en contexto con el candidato añadido,
  no pisa nombre existente, recarga sin arrancar y no exige
  directorio de copias porque no hay versión anterior. Es acción
  delicada como guardar: reautenticación reciente. `GET
  /api/v1/editor/generator` publica el estado del generador para
  que crear también nazca en solo lectura con motivo cuando no hay
  generador alcanzable, en vez de descubrirlo al guardar.
- **Propia editable.** La guarda de la Quadlet propia sale de
  guardar, crear y restaurar en la API de contenido y se queda en
  borrar y en parar. Abrir publica si el archivo es el propio para
  que el editor avise de que no se aplica hasta el siguiente
  reinicio y no ofrezca botón de aplicar. La marca pendiente de la
  tarjeta protegida se enseña sin botón.
- **Marca pendiente y botón de aplicar.** El modelo ya publica
  `pending_change` en tarjeta, servicio y recurso; el frontend lo
  espeja en sus tipos y en las fixtures. El botón reinicia solo
  los servicios afectados que ya corrían, uno a uno por la acción
  de entidad existente, con resultado por servicio dicho sin
  resumir de más y confirmación que lista servicios y tarjetas
  afectadas en recurso compartido. Un servicio parado no se levanta
  por aplicar. Estado `unknown` se enseña sin botón.
- **Copias en la ficha.** La ficha lista las copias del archivo con
  fecha y quién guardó, pedidas a la API de contenido al abrirla, y
  restaurar confirma qué se sustituye y que lo sustituido también
  se copia. Restaurar abre primero para la huella base vigente; un
  conflicto o una reautenticación se dicen sin fingir éxito. La
  ficha sigue presentacional en lo demás: las copias viven en un
  componente propio que habla con la API del editor.
- **Borrador de reautenticación.** El borrador guarda archivo, modo
  —editar o crear—, texto y huella base si la hay, solo en el
  momento de saltar y solo en `sessionStorage`. Si no cabe, se
  avisa antes de saltar y no se salta hasta que quien edita lo
  confirme sabiendo que perderá el texto. Al volver se restaura en
  la misma ruta y guardar no se reejecuta solo.
- **Retirada tipada.** Mueren `POST` y `PATCH /api/v1/quadlets`, el
  formulario y sus tests, el render desde campos modelados, la
  validación y sanitización de campos como vía de escritura y la
  guarda `unmodelled_content` con su código y su variante de error.
  `QuadletDraft` se queda solo como lectura de la definición para
  la ficha de inspección —`GET /api/v1/quadlets/{name}`— y su
  retirada entera, si procede, es del cierre de la fase. El
  borrado de archivo sigue como está hasta el PR 5.
- **Plantillas como texto.** La plantilla mínima de cada tipo vive
  en el frontend como texto: contenedor con imagen de ejemplo y
  etiqueta puesta donde toca, volumen y red con su sección, imagen
  con la de ejemplo y build con archivo y etiqueta resultante
  derivada del nombre. Sin `AutoUpdate=` hasta la fase 5, dicho en
  la página. El nombre se valida en el panel con el mismo charset
  que el stem y el servidor vuelve a juzgar identidad, unicidad y
  contenido con el generador.

## Riesgos

- El frontend no se ejecuta en esta máquina: tipos revisados a
  mano y CI como primera prueba real, con el patrón conocido de
  consultas de test por regex suelta evitado usando texto exacto y
  consultas acotadas.
- El resaltado propio es mínimo a propósito: si se queda corto
  frente a una librería, la medición del bundle decide en otro PR,
  no una dependencia metida sin lock regenerado.
- La diferencia acotada puede enseñar menos de lo que cambió en
  archivos grandes dentro del límite; se dice cuando va acotada y
  las tres salidas siguen sin pisar en silencio.

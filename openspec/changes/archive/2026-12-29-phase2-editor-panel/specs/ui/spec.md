## ADDED Requirements

### Requirement: Editor de texto en el panel

El panel SHALL ofrecer una ruta de editor cargada de forma
diferida, fuera del chunk inicial, con el texto entero del archivo,
resaltado, números de línea, guardar y cancelar con aviso si hay
cambios sin guardar. Guardar SHALL mandar el texto con la huella
base con la que se abrió. Los desenlaces SHALL decirse sin fingir:
guardado con marca de cambio pendiente y sin reiniciar, candidato
rechazado con la salida del generador a la vista y el texto
intacto, conflicto con la diferencia entre lo que hay en disco y
lo que se intentaba guardar y tres salidas explícitas —recargar
desde disco, seguir sobre la huella nueva con confirmación y
copiar el texto propio—, sin generador alcanzable en solo lectura
con motivo y montaje que falta, recarga fallida con restauración a
un clic y archivo mayor de 1 MiB no editable con su tamaño.

#### Scenario: Guardar válido marca pendiente

- **WHEN** se guarda un cambio que el generador acepta
- **THEN** el editor SHALL decir que quedó guardado y pendiente de
  aplicar, sin reiniciar nada

#### Scenario: No valida conserva el texto

- **WHEN** el generador rechaza el candidato
- **THEN** el editor SHALL enseñar su salida y conservar el texto
  editado para corregirlo

#### Scenario: Conflicto con diferencia

- **WHEN** guardar contesta conflicto en disco
- **THEN** el editor SHALL enseñar la diferencia y ninguna salida
  SHALL pisar el cambio ajeno sin decisión explícita

#### Scenario: Sin generador, solo lectura

- **WHEN** el generador no está alcanzable
- **THEN** el editor SHALL abrir en solo lectura diciendo el motivo
  y el montaje que falta

### Requirement: Marca pendiente con botón de aplicar

La tarjeta, el servicio, el recurso y la ficha SHALL enseñar la
marca de cambio pendiente de aplicar que publica el modelo, con
las tarjetas afectadas en recurso compartido. El botón de aplicar
SHALL reiniciar solo los servicios afectados que ya corrían, con
confirmación que los lista y resultado por servicio; un servicio
parado NO SHALL levantarse por aplicar. El estado desconocido
SHALL enseñarse sin botón. La tarjeta propia protegida SHALL
enseñar la marca sin botón de aplicar, diciendo que no se aplica
hasta el siguiente reinicio.

#### Scenario: Aplicar reinicia lo que corría

- **WHEN** una tarjeta tiene cambio pendiente y se confirma aplicar
- **THEN** SHALL reiniciarse solo los servicios afectados que ya
  corrían, con resultado por servicio

#### Scenario: Pendiente desconocido

- **WHEN** la marca llega desconocida porque la fecha de arranque
  no se conoce
- **THEN** SHALL enseñarse como desconocida y sin botón de aplicar

## MODIFIED Requirements

### Requirement: Creación desde el panel

El panel SHALL ofrecer una página propia de creación con tres
caminos: tarjeta nueva pidiendo nombre de tarjeta y del primer
servicio, servicio en una tarjeta existente elegida de las
descubiertas, y recurso de tipo volume, network, image o build con
su nombre. Cada camino SHALL terminar en el editor con la
plantilla mínima válida precargada como texto, con la etiqueta ya
puesta cuando toca, sin aviso de formulario provisional. La
plantilla NO SHALL escribir `AutoUpdate=` hasta la fase 5 y SHALL
decirse. Nada SHALL arrancarse al crear y abandonar el editor sin
guardar NO SHALL dejar archivo escrito. Al guardar con éxito SHALL
volverse al panel enseñando lo creado desde el modelo refrescado,
sin inventar estado; al fallar SHALL mostrarse el error devuelto
por la API sin dar la creación por buena. La página principal NO
SHALL llevar formulario siempre visible, y SHALL ofrecer atajos
desde la tarjeta a crear servicio en ella y desde recursos a crear
recurso.

#### Scenario: Tarjeta nueva

- **WHEN** el usuario crea una tarjeta nueva con su primer servicio
- **THEN** el editor SHALL abrir con la etiqueta de la tarjeta ya
  puesta y, al guardar, el panel SHALL enseñar la tarjeta creada
  sin arrancarla

#### Scenario: Servicio en tarjeta existente

- **WHEN** el usuario elige una tarjeta descubierta y crea un
  servicio en ella
- **THEN** la plantilla SHALL llevar la etiqueta de esa tarjeta

#### Scenario: Recurso nuevo

- **WHEN** el usuario crea un recurso volume, network, image o build
- **THEN** la plantilla SHALL nacer sin etiqueta y, al guardar, el
  recurso SHALL verse en su zona

#### Scenario: Error de creación

- **WHEN** la API responde con error al guardar la creación
- **THEN** el editor SHALL mostrar el error recibido sin dar la
  creación por buena y conservando el texto

### Requirement: Consulta y precarga al editar una quadlet

El panel SHALL abrir el contenido de una quadlet existente antes
de editarla, con su texto y su huella, y SHALL precargar el editor
con ese texto entero. Un archivo inválido para el modelo también
SHALL poder abrirse para arreglarlo. Al fallar la apertura SHALL
mostrarse el error devuelto por la API y NO SHALL abrirse el
editor con texto inventado.

#### Scenario: Precarga del texto

- **WHEN** se abre la edición de una quadlet existente
- **THEN** el editor SHALL precargarse con el texto entero devuelto
  por la API

#### Scenario: Archivo inválido editable

- **WHEN** el archivo tiene errores para el modelo
- **THEN** el editor SHALL abrirlo igual para poder arreglarlo

#### Scenario: Error de apertura

- **WHEN** la apertura del contenido falla
- **THEN** el panel SHALL mostrar el error devuelto por la API

### Requirement: Edición de quadlets desde el panel

El panel SHALL ofrecer la acción de editar una quadlet existente
desde tarjeta, servicio, recurso y ficha, abriendo el editor de
texto identificado por su nombre de archivo. Al guardar con éxito
SHALL refrescarse el modelo y decirse la marca de cambio pendiente;
al fallar SHALL mostrarse el error devuelto por la API conservando
el texto.

#### Scenario: Edición correcta

- **WHEN** se guarda una edición válida desde el panel
- **THEN** la API SHALL responder con éxito y el modelo SHALL
  refrescarse con la marca pendiente

#### Scenario: Error de edición

- **WHEN** la API rechaza una edición
- **THEN** el panel SHALL mostrar el error devuelto sin perder el
  texto editado

### Requirement: Reautenticación y unidad protegida en el panel

El panel SHALL detectar el `403` con código `reauth_required` sin
tratarlo como pérdida de sesión ni como acceso denegado, y SHALL
guiar a reautenticarse con retorno local a la vista actual. Si la
acción era guardar en el editor, el panel SHALL guardar el
borrador —archivo, modo, texto y huella base— en `sessionStorage`
solo al saltar a reautenticar, SHALL restaurarlo al volver a la
misma ruta y SHALL borrarlo al guardar o cancelar; NO SHALL
guardarse borrador en el servidor. Si el borrador no cabe, SHALL
avisarse antes de saltar. Tras reautenticar, el panel NO SHALL
reejecutar solo el borrado, el guardado ni el reinicio: el usuario
confirma otra vez ya reautenticado.

La unidad propia declarada SHALL enseñarse como protegida en su
tarjeta: parar y borrar SHALL estar deshabilitados con su aviso,
editar SHALL permitirse validado sin aplicar hasta el siguiente
reinicio, la parada de la tarjeta SHALL excluirla o bloquearse con
el motivo, y reiniciarla SHALL pedir confirmación avisando de que
el panel se cortará mientras podpot reinicia.

#### Scenario: Borrador conservado al reautenticar

- **WHEN** guardar en el editor contesta `reauth_required` y el
  usuario vuelve de reautenticarse
- **THEN** el editor SHALL abrirse con el borrador restaurado, sin
  guardar nada solo

#### Scenario: Borrador que no cabe

- **WHEN** el borrador no cabe en `sessionStorage`
- **THEN** el panel SHALL avisar antes de saltar a reautenticarse

#### Scenario: Borrado no reejecutado

- **WHEN** borrar contesta `reauth_required` y el usuario vuelve de
  reautenticarse
- **THEN** la Quadlet NO SHALL borrarse sola: SHALL hacer falta
  confirmar el borrado otra vez

#### Scenario: Unidad protegida en la tarjeta

- **WHEN** el modelo trae la unidad propia con `protected: true`
- **THEN** el panel SHALL marcarla protegida, deshabilitar parar y
  borrar, permitir editarla y pedir confirmación con aviso de
  corte para reiniciarla

### Requirement: Ficha con tres verdades

La ficha de un servicio y la de un recurso SHALL enseñar las tres
verdades: archivo y ruta, unidad esperada con su estado de carga y
actividad, y objeto real con su nombre y estado, incluidos los
tres nombres cuando difieren. SHALL enseñar imagen declarada,
política `AutoUpdate=` declarada en el servicio, referencias
resueltas —por nombre marcada como tal—, marca de cambio
pendiente y discrepancias con su explicación y acción posible. La
ficha de un recurso SHALL listar quién lo usa, con enlaces a las
fichas de esos servicios, y la referencia desde una tarjeta SHALL
enlazar con la ficha del recurso. La ficha SHALL listar las copias
previas del archivo con fecha y quién guardó, y restaurar SHALL
pedir confirmación diciendo qué se sustituye y que lo sustituido
también se copia. Logs y edición SHALL abrirse desde la ficha, con
sus guardas.

#### Scenario: Tres nombres distintos

- **WHEN** un servicio declara `ContainerName=` distinto del nombre
  por defecto
- **THEN** su ficha SHALL enseñar archivo, unidad y contenedor real

#### Scenario: Quién usa un recurso

- **WHEN** el usuario abre la ficha de un recurso usado por dos
  tarjetas
- **THEN** SHALL ver ambos usos y la marca de compartido con quién

#### Scenario: Restaurar desde la ficha

- **WHEN** el usuario restaura una copia previa desde la ficha
- **THEN** SHALL pedirse confirmación y la versión sustituida SHALL
  quedar copiada a su vez

### Requirement: Bloqueos dichos sin fingir

Lo que el modelo aún no acciona SHALL desactivarse diciendo por
qué: actuar sobre una entidad bloqueada por discrepancia, con el
archivo con errores o con la unidad no cargada, editar un `.pod`
no soportado, y parar o borrar la unidad propia de podpot, cuyo
reinicio SHALL pedir confirmación avisando del corte del panel y
cuya edición SHALL permitirse sin aplicar hasta el reinicio.
Editar un archivo con errores SHALL permitirse para arreglarlo.
Accionar un recurso compartido desde su ficha SHALL pedir
confirmación listando las tarjetas y servicios afectados.

#### Scenario: Pod no editable

- **WHEN** el usuario ve un archivo `.pod` no soportado
- **THEN** editar SHALL estar desactivado o rechazado con el motivo
  visible

#### Scenario: Archivo con errores editable

- **WHEN** un servicio o recurso tiene el archivo con errores
- **THEN** editar SHALL estar disponible y las acciones de ciclo de
  vida SHALL seguir bloqueadas con su motivo

#### Scenario: Recurso compartido accionado desde su ficha

- **WHEN** el usuario acciona un recurso que usan varias tarjetas
- **THEN** la confirmación SHALL listar las tarjetas y servicios
  afectados antes de ejecutar

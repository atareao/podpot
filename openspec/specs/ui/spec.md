# ui Specification

## Purpose
El panel web (React + Ant Design) que muestra el estado de las quadlets y permite controlarlas.

## Requirements

### Requirement: Listado de quadlets

El panel SHALL mostrar la casa desde la instantánea del modelo
(`GET /api/v1/model`): tarjetas por `Label=podpot.stack`, tarjeta
propia sin etiqueta, recursos sin dueña, externos sin Quadlet y
archivos no soportados o excluidos. Cada servicio y recurso SHALL
llevar su identidad real —el nombre de archivo que publica el
modelo— como identidad primaria, con el nombre de unidad como dato
secundario visible, y SHALL usar esa identidad en los nombres
accesibles de las acciones y del progreso. Ninguna vista SHALL
agrupar por prefijo de nombre ni leer `groups.toml`. La comparación
interna del progreso y de la acción en curso SHALL seguir usando el
nombre de unidad, porque es el identificador que publica el canal de
trabajos.

#### Scenario: Vista de tarjetas

- **WHEN** el usuario abre el panel
- **THEN** SHALL ver cada tarjeta con su estado agregado, sus
  servicios con estado individual y sus referencias a recursos

#### Scenario: Tarjeta propia sin etiqueta

- **WHEN** un `.container` no lleva `Label=podpot.stack`
- **THEN** SHALL aparecer en su tarjeta propia, señalada como tal, sin
  tarjeta común de no agrupados

#### Scenario: Identidad publicada por el modelo

- **WHEN** el panel recibe la instantánea del modelo
- **THEN** SHALL tomar el nombre de archivo de cada servicio y
  recurso como su identidad, sin reconstruirlo desde el nombre de
  unidad

### Requirement: Control desde el panel

El panel SHALL permitir arrancar, parar y reiniciar una unidad y SHALL reflejar el resultado, refrescando el estado tras la acción. Mientras una acción está en curso SHALL mostrar su progreso por unidad, según el canal de trabajos (ver «Progreso de las acciones en el panel»).

#### Scenario: Arrancar desde el panel

- **WHEN** el usuario pulsa «arrancar» en una quadlet parada
- **THEN** el panel SHALL llamar a la API, mostrar el resultado y refrescar el estado de esa unidad

#### Scenario: Progreso mientras la acción está en curso

- **WHEN** una acción sobre una unidad tiene un job en curso
- **THEN** el panel SHALL mostrar en esa unidad un indicador de que la acción está en curso

#### Scenario: Error de acción

- **WHEN** la API responde con error a una acción
- **THEN** el panel SHALL mostrar un mensaje de error y mantener el estado real de la unidad

### Requirement: Creación desde el panel

El panel SHALL ofrecer una página propia de creación con tres
caminos: tarjeta nueva pidiendo nombre de tarjeta y del primer
servicio, servicio en una tarjeta existente elegida de las
descubiertas, y recurso de tipo volume, network, image o build con
su nombre. Cada camino SHALL terminar en el editor con la
plantilla mínima válida precargada como texto, con la etiqueta ya
puesta cuando toca y la política por defecto de Ajustes aplicada y
enseñada antes de guardar en las plantillas de servicio, sin aviso
de formulario provisional ni de que no se escribe `AutoUpdate=`.
Nada SHALL arrancarse al crear y abandonar el editor sin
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

### Requirement: Borrado de quadlets desde el panel

El panel SHALL ofrecer borrar servicio, tarjeta y recurso
con confirmación exacta por capas, nunca con un clic
distraído: antes de confirmar SHALL pedir el plan al
servidor y enseñar la lista exacta de archivos, unidades
que se paran, recursos y objetos que se conservan y, en
recurso, el objeto real con su casilla aparte sin marcar.
Borrar el volumen real SHALL exigir escribir su nombre
entero en la confirmación. Un recurso referenciado SHALL
enseñar el bloqueo diciendo qué servicios y tarjetas lo
usan, sin botón que lo desbloquee. La tarjeta propia y su
servicio SHALL enseñar borrar bloqueado con su motivo. Al
terminar SHALL refrescar el modelo y avisar del desenlace
por capas con la identidad publicada —nombre de archivo o de
tarjeta—; un parcial SHALL decirse parcial con lo hecho y
lo no hecho. Al fallar SHALL mostrar el `error.message`
devuelto por la API, y la reautenticación SHALL guiarse sin
reejecutar sola al volver.

#### Scenario: Confirmación con la lista exacta

- **WHEN** se pulsa borrar sobre una tarjeta
- **THEN** la confirmación SHALL listar los archivos exactos,
  las unidades que se paran y los recursos que se conservan
  antes de enviar la ejecución

#### Scenario: Casilla de objeto real nace sin marcar

- **WHEN** se abre la confirmación de borrar un recurso no
  referenciado
- **THEN** la casilla de borrar también el objeto real SHALL
  nacer sin marcar y confirmar sin tocarla SHALL borrar solo
  el archivo

#### Scenario: Nombre de volumen escrito entero

- **WHEN** se marca borrar el volumen real
- **THEN** confirmar SHALL quedar bloqueado hasta escribir el
  nombre exacto del volumen

#### Scenario: Recurso referenciado enseña quién lo usa

- **WHEN** se pulsa borrar sobre un recurso referenciado
- **THEN** la confirmación SHALL enseñar el bloqueo con los
  servicios y tarjetas que lo usan y NO SHALL ofrecer
  ejecutar

#### Scenario: Borrado cancelado

- **WHEN** el usuario cancela la confirmación
- **THEN** NO SHALL enviarse petición alguna de ejecución

### Requirement: Identidad de quadlet para las acciones

El panel SHALL usar el nombre de archivo que publica el modelo como identidad de la quadlet para las acciones de editar y borrar. El panel NO SHALL deducir el nombre de fichero invirtiendo el nombre de unidad, porque esa regla inversa no es inyectiva y puede apuntar al fichero equivocado. El modelo siempre publica ese nombre, así que NO SHALL existir *fallback* ante identidad vacía ni sustitución por el nombre de unidad.

#### Scenario: Editar y borrar usan la identidad publicada

- **WHEN** el usuario edita o borra una quadlet del listado
- **THEN** el panel SHALL operar sobre el nombre de archivo recibido del modelo para esa quadlet

#### Scenario: Dos quadlets con nombres de unidad colisionados

- **WHEN** el listado contiene dos quadlets cuyos nombres de unidad no permiten distinguirlas (p. ej. `web-volume.service`)
- **THEN** el panel SHALL operar sobre el nombre de archivo correcto de cada una, sin confundirlas

### Requirement: Panel en vivo

El panel SHALL mantenerse al día con el estado real de la casa suscribiéndose al canal SSE del modelo (`GET /api/v1/model/stream`). Al recibir un evento SHALL actualizar la vista con la instantánea recibida, sin esperar a una acción del usuario. La suscripción SHALL cerrarse al desmontar el panel y SHALL reconectar automáticamente si la conexión se corta. Si el canal no está disponible, el panel SHALL seguir funcionando con la carga inicial de `GET /api/v1/model`.

#### Scenario: Cambio reflejado sin acción del usuario

- **WHEN** cambia el estado de una quadlet fuera del panel (otro cliente, `systemctl --user`, un fallo)
- **THEN** el panel SHALL reflejar el nuevo estado al recibir el evento del canal

#### Scenario: Baja al desmontar

- **WHEN** el panel se desmonta
- **THEN** SHALL cerrar la suscripción al canal

#### Scenario: Canal no disponible

- **WHEN** el canal SSE no puede establecerse o se corta
- **THEN** el panel SHALL seguir mostrando la vista de la carga inicial y SHALL reintentar la suscripción

### Requirement: Inicio de sesión en el panel

El panel SHALL consultar el modo de autenticación anunciado por la salud. Cuando el modo sea `oidc`, SHALL exigir sesión para acceder a la vista de unidades: sin sesión, SHALL mostrar una portada pública con un botón que lleve al inicio de sesión del servidor. Cuando el modo sea `disabled`, SHALL permitir el acceso sin sesión (dev). Al perder la sesión (respuesta `401`), el panel SHALL volver a la portada pública. Cuando el proveedor autentique pero podpot deniegue por lista permitida (respuesta `403` con código `forbidden`, o vuelta del callback con acceso denegado), el panel SHALL mostrar un mensaje claro de acceso no permitido, sin enseñar la lista y sin bucle de reintentos: un `403` no se reintenta como un fallo pasajero.

#### Scenario: Modo deshabilitado no exige sesión

- **WHEN** la salud anuncia modo `disabled`
- **THEN** el panel SHALL mostrar la vista de unidades sin exigir sesión

#### Scenario: Modo OIDC sin sesión

- **WHEN** la salud anuncia modo `oidc` y no hay sesión
- **THEN** el panel SHALL mostrar la portada pública con el botón de inicio de sesión, no la vista de unidades

#### Scenario: Botón de inicio de sesión

- **WHEN** el usuario pulsa el botón de inicio de sesión
- **THEN** SHALL navegar al inicio de sesión del servidor

#### Scenario: Sesión perdida durante el uso

- **WHEN** una petición del panel recibe `401`
- **THEN** el panel SHALL considerarse sin sesión y volver a la portada pública

#### Scenario: Autenticado no permitido

- **WHEN** la consulta de sesión recibe `403` con código `forbidden` o el callback vuelve con acceso denegado
- **THEN** el panel SHALL mostrar que la identidad no tiene acceso a podpot, sin enseñar la lista permitida y sin reintentar en bucle

### Requirement: Visor de logs de una quadlet

El panel SHALL permitir abrir un único visor de logs por tarjeta, desde la tarjeta, su ficha o un servicio —filtrado a ese servicio al abrir—, en un modal. El visor SHALL ofrecer filtro por servicio con opción de todos, búsqueda sobre lo cargado, descarga de lo visible generada en el cliente y autodesplazamiento condicional. Al abrirlo SHALL suscribirse al canal SSE de logs de la tarjeta y mostrar las líneas con hora, servicio y origen. SHALL mantenerse al día con las líneas nuevas mientras esté abierto, sin duplicar al reconectar, y un evento de reinicio SHALL vaciar lo cargado antes de pintar la cola fresca. Al cerrarlo SHALL darse de baja del canal. El estado degradado del journal SHALL enseñarse con motivo y montaje exacto, y cada servicio con `LogDriver=` no journald SHALL enseñar su marca, sin romper el resto del panel.

#### Scenario: Abrir el visor de tarjeta

- **WHEN** el usuario abre los logs de una tarjeta
- **THEN** SHALL mostrarse en un modal las líneas de sus servicios recibidas por el canal de la tarjeta

#### Scenario: Abrir desde un servicio

- **WHEN** el usuario abre los logs de un servicio
- **THEN** SHALL abrirse el visor de su tarjeta filtrado a ese servicio

#### Scenario: Filtrar por servicio

- **WHEN** el usuario elige un servicio en el filtro del visor
- **THEN** SHALL mostrarse solo las líneas de ese servicio y las de acción de la tarjeta

#### Scenario: Líneas nuevas en vivo

- **WHEN** llega una línea nueva mientras el visor está abierto
- **THEN** SHALL añadirse a lo mostrado

#### Scenario: Cerrar el visor

- **WHEN** el usuario cierra el visor
- **THEN** SHALL darse de baja del canal

#### Scenario: Journal degradado

- **WHEN** el flujo anuncia el journal degradado
- **THEN** el visor SHALL mostrar el motivo y el montaje exacto sin afectar al resto del panel

#### Scenario: Búsqueda y descarga de lo visible

- **WHEN** el usuario escribe un término en el buscador y pulsa descargar
- **THEN** SHALL mostrarse solo las líneas que lo contienen y la descarga SHALL llevar lo visible

### Requirement: Progreso de las acciones en el panel

El panel SHALL suscribirse al canal SSE de trabajos (`GET
/api/v1/jobs/stream`), guardar la instantánea inicial y
reemplazar cada trabajo por su identificador en cada cambio.
SHALL mostrar por unidad el indicador «en curso» con el tipo
de acción mientras un elemento de un trabajo en curso la esté
accionando, mediante un `Spin` y deshabilitando los botones de
acción de esa unidad, y por tarjeta el trabajo en cola o en
curso dicho como tal. Un trabajo en cola SHALL ofrecer
cancelarlo; uno en curso NO SHALL ofrecer cancelación. El
aviso de desenlace de una acción lanzada desde la sesión SHALL
esperar a que su trabajo termine y SHALL enseñar el resultado
por elemento sin resumir parcial. Recargar con un trabajo a
medias SHALL reencontrarlo en la instantánea, sin avisar de
desenlaces que la sesión no lanzó. Tras un cambio de estado
informado por SSE, la unidad SHALL resaltarse durante 2 s. La
suscripción SHALL cerrarse al desmontar el panel y SHALL
reconectar automáticamente si la conexión se corta. Si el
canal no está disponible, el panel SHALL seguir funcionando
con su comportamiento actual, sin el indicador de progreso.

#### Scenario: Indicador al arrancar un trabajo

- **WHEN** un elemento de un trabajo pasa a en curso sobre una
  unidad
- **THEN** el panel SHALL mostrar esa unidad como «en curso»
  con el tipo de acción, con `Spin` y los botones
  deshabilitados

#### Scenario: Trabajo en cola dicho y cancelable

- **WHEN** una tarjeta tiene un trabajo esperando a otro de
  la misma tarjeta
- **THEN** el panel SHALL decirlo en cola y SHALL ofrecer
  cancelarlo

#### Scenario: Aviso al terminar el trabajo

- **WHEN** el trabajo lanzado desde la sesión termina con un
  fallo parcial
- **THEN** el aviso SHALL decir el desenlace de cada elemento
  sin resumirlo como éxito

#### Scenario: Recarga a mitad de trabajo

- **WHEN** la página se recarga con un trabajo en curso
- **THEN** la instantánea SHALL reencontrarlo y el progreso
  SHALL seguir viéndose

#### Scenario: Baja al desmontar

- **WHEN** el panel se desmonta
- **THEN** SHALL cerrar la suscripción al canal de trabajos

#### Scenario: Canal no disponible

- **WHEN** el canal de trabajos no puede establecerse o se
  corta
- **THEN** el panel SHALL seguir funcionando sin el indicador
  de progreso y SHALL reintentar la suscripción

#### Scenario: Resaltado por cambio SSE

- **WHEN** una unidad cambia por un evento SSE
- **THEN** su tarjeta SHALL resaltarse durante 2 s

### Requirement: Autodesplazamiento condicional del visor de registros

El visor de registros SHALL autodesplazarse al fondo al llegar líneas nuevas cuando el usuario esté **pegado al fondo** (a una distancia de 24 px o menos respecto del final del contenido). Si el usuario ha subido a leer (distancia mayor de 24 px), el visor NO SHALL desplazarle el scroll al llegar líneas nuevas. Al (re)abrir el visor SHALL partirse de la consideración de «pegado al fondo».

#### Scenario: Llegan líneas estando el usuario pegado al fondo

- **WHEN** llega una línea nueva y el usuario está a 24 px o menos del fondo
- **THEN** el visor SHALL desplazarse al fondo

#### Scenario: El usuario subió a leer

- **WHEN** llega una línea nueva y el usuario está a más de 24 px del fondo
- **THEN** el visor NO SHALL desplazarse

#### Scenario: Umbral delimitado por la distancia al fondo

- **WHEN** la distancia del usuario al fondo está en el límite de 24 px
- **THEN** el visor SHALL considerarse «pegado al fondo» y SHALL desplazarse

#### Scenario: Reapertura del visor

- **WHEN** se vuelve a abrir el visor de una unidad
- **THEN** volverá a considerarse «pegado al fondo» hasta que el usuario se desplace

### Requirement: Bundle del panel dividido en chunks por proveedor

El build de producción del panel SHALL dividir el bundle en varios chunks por dependencia/proveedor (al menos `antd`, `react`/`react-dom` y `react-query` separados del código de la aplicación), de manera que el chunk de entrada NO SHALL superar el umbral de aviso de 500 kB. Los chunks correspondientes a dependencias estables SHALL conservar su hash entre despliegues, de modo que un cambio en el código de la aplicación no SHALL invalidar la caché de las dependencias que no han cambiado. El comportamiento del panel NO SHALL cambiar: mismas rutas, mismas acciones y los mismos tests en verde.

#### Scenario: Build sin aviso de chunk grande

- **WHEN** se ejecuta el build de producción del panel
- **THEN** el chunk de entrada SHALL quedar por debajo de 500 kB
- **AND** NO SHALL emitirse el aviso de chunks mayores de 500 kB

#### Scenario: Dependencias cacheadas por separado

- **WHEN** cambia el código de la aplicación y se reconstruye el panel
- **THEN** los chunks de las dependencias que no han cambiado SHALL conservar su nombre (hash estable), de modo que la caché del navegador siga siendo válida para ellas

#### Scenario: Sin cambio de comportamiento

- **WHEN** se carga el panel tras el cambio
- **THEN** SHALL comportarse igual que antes (mismas rutas y acciones)
- **AND** los tests de frontend SHALL seguir en verde

### Requirement: Avisos con la identidad publicada

El panel SHALL identificar la quadlet en los avisos de creación, edición y acción con el `file_name` publicado por la API, no con el nombre de unidad. El aviso de acción SHALL usar el término «Quadlet» para ser coherente con la identidad mostrada.

#### Scenario: Aviso de creación con la identidad publicada

- **WHEN** una creación termina con éxito
- **THEN** el aviso SHALL identificar la quadlet por su `file_name`

#### Scenario: Aviso de edición con la identidad publicada

- **WHEN** una edición termina con éxito
- **THEN** el aviso SHALL identificar la quadlet por su `file_name`

#### Scenario: Aviso de acción con la identidad publicada

- **WHEN** una acción de control termina con éxito
- **THEN** el aviso SHALL identificar la quadlet por su `file_name`
- **AND** SHALL usar el término «Quadlet»

### Requirement: Filtros secundarios por tipo y estado

El panel SHALL ofrecer búsqueda, filtro por tipo y filtro por estado
en una línea, envolviendo en móvil sin esconder acciones: la mitad de
layout del issue #74. El tipo SHALL acotar servicios, recursos de ese
tipo, externos o no soportados; el estado SHALL casar con el agregado
de la tarjeta, el estado del servicio, el del recurso o el del
externo. Los tres criterios SHALL combinarse.

#### Scenario: Filtros en una línea

- **WHEN** el usuario abre el panel
- **THEN** búsqueda, tipo y estado SHALL compartir una línea de
  filtros

#### Scenario: Filtro por tipo de recurso

- **WHEN** el usuario selecciona el tipo `volume`
- **THEN** SHALL mostrarse solo los recursos de ese tipo

#### Scenario: Sin resultados

- **WHEN** ninguna tarjeta, recurso ni externo cumple los filtros
- **THEN** SHALL mostrarse un estado vacío explícito, sin errores

### Requirement: Controles de acción con iconos

El panel SHALL presentar las acciones disponibles sobre una unidad (arrancar, parar, reiniciar, editar, ver logs y borrar) como iconos en lugar de etiquetas textuales visibles. Cada control SHALL exponer el nombre de su acción como nombre accesible (por ejemplo mediante `aria-label` o tooltip) y SHALL conservar exactamente el comportamiento previo de la acción al ser activado. El panel NO SHALL mostrar la palabra de la acción como texto visible dentro del control.

#### Scenario: Presentación de las acciones

- **WHEN** el panel renderiza la columna de acciones de una unidad
- **THEN** cada acción SHALL aparecer como un icono sin texto visible de la acción y SHALL exponer su nombre accesible correspondiente

#### Scenario: Activación de un control iconográfico

- **WHEN** el usuario activa el icono de una acción
- **THEN** el panel SHALL ejecutar la misma llamada y mostrar el mismo resultado y progreso que con el control textual anterior

#### Scenario: Nombre accesible para tecnología de asistencia

- **WHEN** una tecnología de asistencia consulta el nombre de un control de acción
- **THEN** SHALL obtener el nombre de la acción («Arrancar», «Parar», «Reiniciar», «Editar», «Logs» o «Borrar»), no una descripción genérica del icono

### Requirement: Cabecera y tema del panel

El panel SHALL mostrar una cabecera fija con la marca «podpot», la identidad del usuario autenticado y un control de salida, sin barra lateral. SHALL ofrecer tema claro y oscuro mediante `ConfigProvider` de Ant Design, persistir la elección en `localStorage` y respetar `prefers-color-scheme` cuando no haya elección previa.

#### Scenario: Cabecera con identidad y salida

- **WHEN** una sesión autenticada abre el panel
- **THEN** SHALL mostrarse la marca, el nombre de usuario obtenido de la sesión y un control para cerrar sesión, sin sidebar

#### Scenario: Tema persistido

- **WHEN** el usuario cambia entre tema claro y oscuro y recarga la página
- **THEN** el panel SHALL conservar el tema elegido

#### Scenario: Preferencia del sistema

- **WHEN** no hay tema guardado y el sistema prefiere esquema oscuro
- **THEN** el panel SHALL usar el tema oscuro

### Requirement: Métricas resumidas del panel

El panel SHALL mostrar cuatro tarjetas de recuentos calculadas
desde los servicios del modelo: total, en ejecución, paradas y
fallidas, tituladas como recuentos de servicios para no
confundirlas con el consumo. Los recursos NO SHALL contar en esos
recuentos. El panel NO SHALL mostrar una métrica de
actualizaciones porque el backend no expone ese dato en esta fase.

#### Scenario: Conteo desde el modelo

- **WHEN** llega una instantánea con servicios en marcha, parados y
  fallidos
- **THEN** cada tarjeta de recuento SHALL reflejar el conteo
  correspondiente y actualizarse con el siguiente evento del canal

### Requirement: Modal de inspección de quadlet

El panel SHALL permitir abrir un modal de inspección con los campos devueltos por `GET /quadlets/{name}`: imagen, `container_name`, puertos publicados, volúmenes, entornos, red/subred y pod. El modal NO SHALL presentar campos no disponibles en la API.

#### Scenario: Inspección de una unidad

- **WHEN** el usuario activa la acción de inspección de una unidad
- **THEN** SHALL abrirse un modal con los campos reales de su quadlet

#### Scenario: Carga fallida

- **WHEN** la consulta de detalle falla
- **THEN** el modal SHALL mostrar el error y permitir cerrarse sin romper el panel

### Requirement: Diseño adaptable del panel

El panel SHALL adaptar su densidad por debajo de 768 px: las tarjetas reducen padding y etiquetas, y los controles conservan nombre accesible y navegación por teclado.

#### Scenario: Vista móvil

- **WHEN** el ancho del viewport es inferior a 768 px
- **THEN** las tarjetas SHALL mostrarse en una columna con padding reducido y sin perder acciones accesibles

#### Scenario: Vista de escritorio

- **WHEN** el ancho del viewport es igual o superior a 768 px
- **THEN** SHALL conservarse la agrupación en tarjetas con la densidad normal

### Requirement: Notificaciones y errores globales

El panel SHALL mostrar notificaciones temporales de aproximadamente 3 s de éxito, error o aviso tras cada acción, y SHALL envolver la aplicación en un `ErrorBoundary` que evite una pantalla en blanco ante errores de render.

#### Scenario: Notificación de éxito

- **WHEN** una acción sobre una unidad termina correctamente
- **THEN** SHALL mostrarse una notificación de éxito que desaparece sola

#### Scenario: Notificación de error

- **WHEN** una acción falla
- **THEN** SHALL mostrarse una notificación de error con el mensaje devuelto por la API

#### Scenario: Error de render

- **WHEN** un componente lanza un error durante el renderizado
- **THEN** el `ErrorBoundary` SHALL mostrar un mensaje de recuperación en lugar de una pantalla vacía

### Requirement: Jerarquía visual de fondos del panel

El panel SHALL exponer tres niveles de fondo mediante las variables CSS `--podpot-fondo-pagina`, `--podpot-fondo-tarjeta` y `--podpot-fondo-elemento`. En tema oscuro, la luminancia SHALL cumplir estrictamente `página < contenedor de tarjeta < elemento`, de modo que el fondo de la página sea notablemente más oscuro que el del contenedor de la tarjeta. En tema claro SHALL conservarse la apariencia actual sin regresiones.

#### Scenario: Tres niveles en tema oscuro

- **GIVEN** el panel con el tema oscuro activo
- **WHEN** se renderizan la página, el contenedor de una tarjeta y sus elementos
- **THEN** los fondos aplicados SHALL cumplir `página < tarjeta < elemento` en luminancia y SHALL derivarse de los tokens `colorBgLayout`, `colorBgContainer` y `colorBgElevated` de Ant Design

#### Scenario: Tema claro sin regresión

- **GIVEN** el panel con el tema claro activo
- **WHEN** se renderiza el panel
- **THEN** SHALL conservarse la apariencia previa y las tres variables CSS SHALL estar definidas

### Requirement: Cliente del panel con cabecera CSRF

El cliente HTTP del panel SHALL mandar `x-podpot-request: 1` en POST, PUT, PATCH y DELETE, y NO SHALL mandarla en GET. Un `403` con código `csrf_rejected`, `host_not_allowed` u `origin_not_allowed` NO SHALL tratarse como pérdida de sesión ni como acceso denegado por lista: solo el `401` es sin sesión y solo el `403` `forbidden` es sin acceso. El tipo de la salud SHALL llevar solo estado y modo de autenticación, sin versión. El `index.html` NO SHALL llevar script inline: el tema inicial SHALL fijarse desde un archivo propio para que la CSP pueda prohibir el script inline.

#### Scenario: Mutación del panel

- **WHEN** el panel crea, edita, borra, acciona o cierra sesión
- **THEN** la petición SHALL llevar `x-podpot-request: 1`; una lectura GET NO SHALL llevarla

#### Scenario: Rechazo CSRF en el panel

- **WHEN** la API contesta `403` con código `csrf_rejected`
- **THEN** el panel NO SHALL descartar la sesión ni volver a la portada como si hubiera caducado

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
resueltas —por nombre marcada como tal y de archivo accionables con
su ruta, motivo o montaje—, marca de cambio pendiente y
discrepancias con su explicación y acción posible. La ficha de un
recurso SHALL listar quién lo usa, con enlaces a las fichas de esos
servicios, y la referencia desde una tarjeta SHALL enlazar con la
ficha del recurso. La ficha SHALL listar las copias previas del
archivo con fecha y quién guardó, y restaurar SHALL pedir
confirmación diciendo qué se sustituye y que lo sustituido también
se copia. Logs y edición SHALL abrirse desde la ficha, con sus
guardas.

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

### Requirement: Externos y no soportados sin acciones

Los objetos de Podman sin archivo descubierto SHALL mostrarse en
su zona, marcados *sin Quadlet*, con tipo, nombre, estado, imagen
cuando aplique y consumo cuando es un contenedor, sin acciones de
ciclo de vida y con el aviso de que su única salida es la página
de limpieza protegida, enlazada desde la zona. Los archivos no
soportados o excluidos SHALL mostrarse con su motivo, sin
acciones.

#### Scenario: Externo visible sin acciones

- **WHEN** Podman tiene un contenedor que ningún archivo reclama
- **THEN** SHALL aparecer en externos marcado *sin Quadlet*, con su
  consumo si corre y sin botones de acción

#### Scenario: Salida de externos enlazada

- **WHEN** se mira la zona de externos
- **THEN** SHALL enlazarse la página de limpieza como su única
  salida, sin acciones sobre cada externo

## ADDED Requirements

### Requirement: Capas degradadas en el panel

Cuando una capa del modelo —archivos, systemd o Podman— llegue
degradada, el panel SHALL marcarla con su explicación y seguir
enseñando el resto de la instantánea, sin pantalla de error entera y
sin inventar estados de la capa caída.

#### Scenario: Sin socket de Podman

- **WHEN** la instantánea declara la capa Podman degradada
- **THEN** el panel SHALL avisar de esa capa y seguir enseñando
  tarjetas y servicios con lo que systemd y los archivos dicen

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

### Requirement: Listado en tarjetas

El panel SHALL mostrar tarjetas agrupadas por el valor de
`Label=podpot.stack` que publica el modelo, con cabecera que
identifique la tarjeta, su estado agregado honesto —nunca verde con
un servicio fallido dentro— y el contador de servicios en marcha.
Dentro, un servicio por `.container` con su estado, sus
discrepancias explicadas y sus acciones individuales. Las referencias
a recursos SHALL enlazar con la ficha del recurso, marcada compartida
cuando lo usan varias tarjetas. El orden SHALL ser el determinista
del modelo, de modo que un evento en vivo no reordene tarjetas bajo
el dedo del usuario.

#### Scenario: Servicios de la misma etiqueta juntos

- **GIVEN** dos servicios con la misma etiqueta y uno con otra
- **WHEN** se renderiza el listado
- **THEN** SHALL aparecer dos tarjetas, con los dos primeros servicios
  dentro de la suya

#### Scenario: Recurso compartido referenciado

- **WHEN** dos tarjetas usan el mismo recurso
- **THEN** cada una SHALL referenciarlo marcado compartido y la ficha
  del recurso SHALL decir quién lo usa

#### Scenario: Actualización en vivo sin reordenar

- **WHEN** llega una instantánea nueva por el canal del modelo
- **THEN** cada tarjeta y servicio SHALL permanecer en su posición,
  actualizándose solo su estado

### Requirement: Acciones de tarjeta

Arrancar, parar y reiniciar una tarjeta SHALL actuar solo
sobre sus servicios, nunca sobre los recursos referenciados,
y SHALL nacer como trabajo con progreso visible. Parar una
tarjeta SHALL pedir confirmación listando los servicios que
se paran y diciendo qué recursos compartidos se respetan. El
resultado SHALL enseñarse por servicio al terminar el trabajo:
un parcial NO SHALL resumirse como éxito. La tarjeta propia
protegida NO SHALL poder pararse en lote y su reinicio SHALL
avisar del corte del panel y pedir reautenticación como la
acción individual, juzgada antes de que el trabajo nazca. Lo
bloqueado SHALL desactivarse con su motivo visible.

#### Scenario: Parar tarjeta con compartido

- **WHEN** el usuario para una tarjeta que referencia una red
  compartida
- **THEN** la confirmación SHALL listar los servicios y decir
  que la red compartida se respeta

#### Scenario: Resultado parcial enseñado

- **WHEN** un servicio falla y otro no al accionar la tarjeta
- **THEN** el aviso SHALL decir el desenlace de cada servicio
  sin resumirlo como éxito

### Requirement: Indicador y contador de estado de la tarjeta

Cada tarjeta SHALL mostrar su estado agregado en lenguaje llano —
todo en marcha, todo parado, mezcla, algún fallido, bloqueada o
desconocido— y un contador `(en marcha/total)` de sus servicios. El
indicador SHALL acompañarse de texto o `aria-label` que exprese el
mismo significado que el color. Un agregado verde con un servicio
fallido dentro NO SHALL mostrarse.

#### Scenario: Tarjeta con un fallido

- **GIVEN** una tarjeta con un servicio en marcha y otro fallido
- **WHEN** se renderiza su cabecera
- **THEN** el estado agregado SHALL decir que hay un servicio fallido,
  no que todo está en marcha

### Requirement: Búsqueda inmediata

El panel SHALL ofrecer un campo de búsqueda que filtre de forma
inmediata por tarjeta, servicio, recurso, externo y nombre de
archivo, combinable con los filtros de tipo y estado.

#### Scenario: Búsqueda por tarjeta

- **WHEN** el usuario escribe el nombre de una tarjeta
- **THEN** SHALL mostrarse esa tarjeta con sus servicios y los
  recursos que referencia

#### Scenario: Combinación con filtros

- **WHEN** hay un filtro de estado activo y se escribe texto de
  búsqueda
- **THEN** SHALL aplicarse ambos criterios a la vez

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

### Requirement: Referencias de archivo accionables y editor de referenciado

La ficha de un servicio y la de un recurso SHALL enseñar sus
referencias de archivo con la ruta resuelta y su estado: si es
editable, acción de abrirla en el editor; si su destino es un
Quadlet descubierto, enlace a su editor de Quadlet; si no es
editable, el motivo y, cuando proceda, el montaje exacto que falta.
El editor de referenciado SHALL vivir en la ruta diferida del
editor, enseñar ruta y ruta real cuando hay enlace, avisar de que
guardar no valida con el generador ni recarga systemd ni reinicia
nada y de que quedará pendiente de aplicar, y NO SHALL nacer en solo
lectura por falta de generador. Conflicto con diferencia y tres
salidas, copias previas con restaurar confirmado y borrador de
reautenticación SHALL funcionar como en el editor de Quadlet. El
contenido NO SHALL viajar en la URL de la ruta del panel: la ruta
lleva entidad, clave y valor declarados.

#### Scenario: Abrir referenciado desde la ficha

- **WHEN** la ficha enseña un `EnvironmentFile=` accesible y se pulsa
  abrir
- **THEN** el editor SHALL precargarse con su texto y su huella tras
  la reautenticación que pida abrir

#### Scenario: No accesible con montaje

- **WHEN** la referencia queda fuera de los montajes visibles
- **THEN** la ficha SHALL enseñar el motivo y el montaje exacto que
  falta, sin acción de abrir

#### Scenario: Guardar referenciado marca pendiente

- **WHEN** se guarda un referenciado de un servicio en marcha
- **THEN** el editor SHALL decir que quedó guardado sin recarga y el
  modelo refrescado SHALL marcar pendiente la tarjeta afectada

### Requirement: Mover servicio y renombrar tarjeta desde el panel

Cada servicio no protegido SHALL ofrecer moverlo de tarjeta y
cada tarjeta etiquetada no protegida SHALL ofrecer renombrarla.
Mover SHALL dejar elegir una tarjeta existente, una tarjeta
nueva por nombre o la tarjeta propia quitando la etiqueta,
dicho como tal. Antes de confirmar SHALL enseñarse el plan
exacto devuelto por el servidor: archivos que se tocan,
tarjeta origen y destino, si el destino ya existe y los
servicios se unen a él, y el aviso de que no se reinicia nada
y lo que corre quedará pendiente de aplicar. Solo con ese plan
a la vista SHALL poder confirmarse la ejecución. Un nombre
inválido SHALL avisarse sin ejecutar. Los bloqueos —conflicto,
rechazo del generador, sin generador, etiqueta ambigua o
tarjeta propia protegida— SHALL enseñarse con su motivo sin
resumirlos como éxito, y un parcial SHALL avisar con su lista.
La tarjeta propia de podpot NO SHALL ofrecer mover ni
renombrar. Sin autenticación reciente, el panel SHALL guiar a
reautenticarse y al volver nada SHALL reejecutarse solo.

#### Scenario: Mover con plan exacto

- **WHEN** se elige destino para un servicio y se pide el plan
- **THEN** SHALL enseñarse el archivo que se toca, origen y
  destino, y solo entonces podrá confirmarse

#### Scenario: Sacar a tarjeta propia dicho como tal

- **WHEN** se mueve un servicio eligiendo tarjeta propia
- **THEN** SHALL decirse que se quita la etiqueta y quedará en
  tarjeta propia

#### Scenario: Renombrar lista todos los archivos

- **WHEN** se renombra una tarjeta con varios servicios
- **THEN** la confirmación SHALL listar cada archivo que se
  reescribe antes de ejecutar

#### Scenario: Unión a destino existente avisada

- **WHEN** el nombre destino ya es una tarjeta con servicios
- **THEN** SHALL decirse que los servicios se unen a ella antes
  de confirmar

### Requirement: Down desde el panel con lista exacta

El panel SHALL ofrecer Down en la tarjeta y en su ficha, con
confirmación previa de lista exacta: servicios que se paran y
ya parados, redes que se retiran, redes respetadas con su
motivo y con quién se comparten, y volúmenes, imágenes y
archivos conservados. La confirmación SHALL decir que la red
retirada vuelve sola al arrancar la tarjeta. Con bloqueos, el
diálogo SHALL enseñarlos sin ofrecer ejecutar. La tarjeta
propia protegida SHALL NOT ofrecer Down ejecutable y el motivo
SHALL leerse en el botón. Al ejecutar, el panel SHALL esperar
el trabajo lanzado en la sesión y enseñar el resultado por
elemento sin resumir el parcial.

#### Scenario: Confirmación con la lista exacta

- **WHEN** se abre Down en una tarjeta con red propia y otra
  compartida
- **THEN** el diálogo lista qué se para, qué red se retira,
  cuál se respeta y con quién, y lo conservado, antes de
  actuar

#### Scenario: Tarjeta propia sin Down ejecutable

- **WHEN** la tarjeta es la propia de podpot
- **THEN** el botón Down nace desactivado y su motivo se lee
  en el propio botón

#### Scenario: Down cancelado

- **WHEN** se cierra el diálogo sin confirmar
- **THEN** nada se para ni se retira

### Requirement: Build desde el panel

El panel SHALL ofrecer Build en la tarjeta y en su ficha, y
la acción de construir en la ficha del `.build`. Sin `.build`
referenciado, el botón de tarjeta SHALL aparecer desactivado
con el motivo escrito. Antes de construir SHALL enseñarse la
confirmación con el plan: builds a construir, compartidos con
las tarjetas afectadas y la nota de que ningún contenedor se
reinicia y aplicar la imagen nueva es Update o Restart. Los
bloqueos del plan SHALL enseñarse sin ofrecer ejecutar. La
tarjeta propia protegida SHALL poder construir, con el aviso
de que la imagen nueva afectará a podpot en su próximo
reinicio.

#### Scenario: Botón desactivado con motivo

- **WHEN** una tarjeta no referencia ningún `.build`
- **THEN** su botón Build aparece desactivado y el motivo se
  lee junto a él

#### Scenario: Confirmación con aviso de compartido

- **WHEN** se abre Build en una tarjeta cuyo `.build` comparte
  con otra
- **THEN** la confirmación lista las tarjetas afectadas antes
  de construir y dice que nada se reinicia

#### Scenario: Construir desde la ficha

- **WHEN** se construye desde la ficha de un `.build`
  compartido
- **THEN** la misma confirmación avisa de las tarjetas
  afectadas y el progreso se sigue como trabajo de acción

### Requirement: Update desde el panel

El panel SHALL ofrecer Update en la tarjeta y en su ficha,
y la acción de descargar en la ficha del `.image`. Antes de
actualizar SHALL enseñarse la confirmación con el plan:
servicios con su vía y si corren, fuentes deduplicadas con
compartidos y tarjetas afectadas, bloqueos por servicio con
su motivo y la nota de que solo se reinicia lo que corría y
cambió y de que una tarjeta parada se queda parada. Los
bloqueos del plan SHALL enseñarse sin ofrecer ejecutar. La
tarjeta propia protegida SHALL poder actualizarse con el
aviso expreso de corte, y si corre, la reautenticación
SHALL guiarse sin reejecutar solo al volver.

#### Scenario: Confirmación con lista exacta

- **WHEN** se abre Update en una tarjeta con un `.image`
  compartido y un servicio parado
- **THEN** la confirmación lista las tarjetas afectadas,
  dice que el parado no se levantará y que solo se reinicia
  lo que corría y cambió

#### Scenario: Descargar desde la ficha

- **WHEN** se descarga desde la ficha de un `.image`
  compartido
- **THEN** la misma confirmación avisa de las tarjetas
  afectadas y dice que ningún servicio se reinicia

#### Scenario: Propia con aviso de corte

- **WHEN** se abre Update en la tarjeta de podpot en marcha
- **THEN** la confirmación avisa de que el panel se cortará
  unos segundos si la imagen cambió

### Requirement: Últimas acciones en el panel

La pantalla principal SHALL enseñar una zona de últimas
acciones con hora, actor, acción y resultado en lenguaje
llano y el objetivo de cada entrada, con la fuente dicha.
Sin journal alcanzable SHALL decir que enseña solo desde
el arranque y enseñar el motivo y el montaje que falta.
La zona SHALL leerse entera en móvil, sin esconder
acciones críticas, y SHALL refrescarse al terminar
acciones de la sesión y a mano, sin sondeo.

#### Scenario: Lista de últimas acciones

- **WHEN** hay acciones registradas
- **THEN** la zona las enseña de más reciente a más
  antigua con hora, actor, acción, objetivo y resultado

#### Scenario: Degradado en memoria

- **WHEN** el journal no se alcanza
- **THEN** la zona dice que enseña solo desde el arranque
  y enseña el montaje que falta

#### Scenario: Sin acciones todavía

- **WHEN** no hay ninguna acción en la ventana
- **THEN** la zona lo dice sin fingir que nunca pasó nada
  antes del arranque

### Requirement: Consumo en tarjeta, servicio y externo

El panel SHALL enseñar las cifras de consumo donde se
mira cada pieza: agregado y gráfica de 2 minutos en la
tarjeta, cifras en la fila de cada servicio, cifras y
gráfica en la ficha de servicio y cifras en el externo
contenedor, sin acciones nuevas en externos y sin
consumo en recursos. El parcial de tarjeta SHALL
enseñarse con su conteo, la ausencia con guion y motivo
y la primera CPU como pendiente. La primera carga NO
SHALL ganar librería de gráficas.

#### Scenario: Cifras donde toca

- **WHEN** llega una instantánea de consumo con una
  tarjeta, sus servicios y un externo en marcha
- **THEN** la tarjeta SHALL enseñar su agregado y su
  gráfica, cada servicio sus cifras en su fila, su ficha
  cifras y gráfica, y el externo sus cifras sin botones
  de acción

#### Scenario: Hueco en la gráfica

- **WHEN** la ventana de una tarjeta tiene ciclos sin
  muestra entre ciclos con muestra
- **THEN** la gráfica SHALL cortar la línea en el hueco
  sin atravesarlo fingiendo continuidad

### Requirement: Terminal en el panel

El panel SHALL ofrecer un botón *Terminal* por
servicio en su tarjeta y en su ficha, desde el mismo
bloque de acciones, y NO SHALL ofrecerlo en recursos
ni en externos. El botón SHALL estar activo solo con
el servicio en marcha, el archivo válido, sin bloqueo
por discrepancia y no propio; desactivado SHALL llevar
el motivo escrito junto a él —la propia porque esa
shell correría junto al socket, el bus y los secretos;
el parado o fallido con su estado; el bloqueado y el
archivo inválido con su bloqueo—. Al abrir SHALL
enseñar un diálogo con la terminal cargada en diferido,
tamaño inicial declarado en la query, entrada y salida
binarias tal cual, redimensionado al cambiar el tamaño
y estados enseñados sin fingir: conectando hasta el
evento de apertura, abierta con su shell, cerrada con
el motivo del servidor y rechazada con el motivo
diagnosticado. Cerrar el diálogo SHALL cerrar el
WebSocket y matar la sesión; NO SHALL haber terminal
minimizada ni reconexión sola si el contenedor se para
a mitad. Si el rechazo es por falta de reautenticación
reciente, el panel SHALL guiar al step-up y al volver
NO SHALL abrir la terminal sola: se confirma pulsando
el botón otra vez. La terminal NO SHALL escribir en el
flujo de logs de la tarjeta ni mezclarse con él.

#### Scenario: Abrir en un servicio en marcha

- **WHEN** se pulsa *Terminal* en un servicio en marcha
- **THEN** el diálogo SHALL abrir la sesión con el
  tamaño inicial en la query y enseñar la shell elegida
  al llegar el evento de apertura

#### Scenario: Parado, fallido o propio con motivo

- **WHEN** el servicio está parado, fallido o es el de
  podpot
- **THEN** el botón SHALL estar desactivado con el
  motivo escrito junto a él, en la tarjeta y en la
  ficha

#### Scenario: Externo sin terminal

- **WHEN** se mira un externo en marcha
- **THEN** NO SHALL ofrecerse botón de terminal

#### Scenario: Sin shell dicho al abrir

- **WHEN** el contenedor no tiene shell y la apertura
  se rechaza antes del evento de apertura
- **THEN** el diálogo SHALL enseñar el motivo
  diagnosticado sin fingir sesión viva

#### Scenario: Reautenticación guiada sin abrir sola

- **WHEN** la apertura se rechaza por falta de
  reautenticación reciente
- **THEN** el panel SHALL guiar al step-up y al volver
  la terminal NO SHALL abrirse sola

#### Scenario: Cerrar el diálogo mata la sesión

- **WHEN** se cierra el diálogo con la sesión abierta
- **THEN** el WebSocket SHALL cerrarse y la sesión
  SHALL morir con él

#### Scenario: Contenedor parado a mitad

- **WHEN** el contenedor se para con la sesión abierta
- **THEN** el diálogo SHALL enseñar el cierre con su
  motivo y NO SHALL reconectar solo

### Requirement: Página de limpieza protegida

La página de limpieza SHALL vivir en ruta diferida y enlazarse
desde la pantalla principal y desde la zona de externos. SHALL
pedir el plan al abrir y al refrescar a mano, sin sondeo, y
enseñar por categoría la lista exacta de huérfanos con motivo y
espacio estimado, desconocido o no aplicable, selección por
elemento y ningún botón genérico de limpiar todo. Con bloqueos
SHALL enseñarlos y NO SHALL ofrecer selección ejecutable. La
confirmación SHALL listar lo seleccionado, el total estimado si
lo hay y lo que se respeta por conteo; cada volumen SHALL pedir
su nombre escrito con aviso de datos y confirmar SHALL activarse
solo con todos los nombres exactos. Si falta reautenticación
reciente SHALL guiarse al step-up y al volver NO SHALL ejecutarse
nada solo. El resultado SHALL esperarse por el canal de trabajos
y enseñarse por elemento, con el parcial dicho; al terminar, el
plan SHALL refrescarse sin dar por borrado lo no confirmado.

#### Scenario: Selección por elemento sin limpiar todo

- **WHEN** el plan trae huérfanos en varias categorías
- **THEN** cada elemento SHALL seleccionarse por su casilla y NO
  SHALL existir botón de limpiar todo

#### Scenario: Volumen con nombre escrito

- **WHEN** se selecciona un volumen y se abre la confirmación
- **THEN** SHALL pedirse su nombre exacto con aviso de datos y
  confirmar SHALL esperar a que case

#### Scenario: Parcial enseñado por elemento

- **WHEN** el trabajo de limpieza termina con un elemento
  borrado y otro retenido por Podman
- **THEN** la página SHALL enseñar ambos desenlaces sin resumir
  el parcial como éxito

### Requirement: Página de Ajustes diferida


El panel SHALL tener página de Ajustes en ruta diferida `/ajustes`, enlazada desde la pantalla principal, con origen de cada valor enseñado, cada preferencia diciendo cuándo empieza a mandar, degradado de solo lectura con el montaje que falta y reautenticación guiada sin guardar sola al volver. La política por defecto SHALL decir que se aplica a los servicios nuevos y ofrecer aplicarla a los existentes con lista exacta. SHALL llevar el campo de idioma sobre la misma preferencia que el selector de la cabecera, y NO SHALL llevar campos de arranque u OIDC.

#### Scenario: Política por defecto aplicada

- **WHEN** se abre Ajustes
- **THEN** la página SHALL decir que la política por defecto se aplica a los servicios nuevos y ofrecer aplicarla a los existentes
### Requirement: Política de autoactualización en el panel
La tarjeta y la ficha de servicio SHALL enseñar la política declarada y efectiva, la marca pendiente, la mezclada y el aviso real según el estado del temporizador, con botón de política que abre selector y plan exacto con bloqueos y avisos antes de confirmar. La propia SHALL enseñar aviso de corte si lleva política a mano y NO SHALL ofrecer activarla.

#### Scenario: Confirmar con lista exacta
- **WHEN** se elige una política nueva en una tarjeta
- **THEN** el diálogo SHALL listar los archivos exactos que se tocarían antes de confirmar

### Requirement: Defecto aplicado al crear y a existentes desde el panel
La creación SHALL aplicar el defecto de Ajustes a la plantilla de servicio y decirlo antes de guardar, sin el aviso de que no se escribe `AutoUpdate=`. Ajustes SHALL ofrecer aplicar el defecto a existentes con plan exacto, exclusiones dichas y reautenticación guiada sin ejecutar sola al volver, y su texto SHALL decir que la política por defecto ya manda al crear.

#### Scenario: Ajustes ya manda
- **WHEN** se abre Ajustes en este PR
- **THEN** la página SHALL decir que el defecto se aplica a los servicios nuevos y ofrecer aplicarlo a los existentes

### Requirement: Página de actualizaciones con temporizador
La página diferida de actualizaciones, enlazada desde la principal, SHALL enseñar estado y calendario del temporizador, próxima y último disparo, políticas activas sin temporizador avisadas, degradados con remedio, hora propia y confirmaciones que dicen qué se programa, qué se para y la poda leída o desconocida. La comprobación en seco SHALL ofrecerse sobre políticas efectivas y el resultado de la inmediata SHALL seguirse como trabajo.

#### Scenario: Políticas activas sin temporizador
- **WHEN** hay política activa y el temporizador está parado
- **THEN** la página SHALL listar los servicios afectados y ofrecer activarlo

### Requirement: Lista de comprobación con motivos
La página de actualizaciones SHALL ofrecer comprobar y en seco, enseñar la última comprobación con resumen y listar disponible, al día y no comprobable con motivo y salida por servicio. Desde la lista SHALL poderse seleccionar y actualizar con plan exacto, sin botón de vuelta atrás en este paso. La marca de disponible SHALL verse en tarjeta y servicio.

#### Scenario: No comprobable con salida
- **WHEN** un servicio no se puede comprobar por credencial no alcanzable
- **THEN** la lista SHALL decir el motivo y la salida junto a su nombre

### Requirement: Selección, todo lo disponible y estado de la periódica
La página de actualizaciones SHALL ofrecer seleccionar servicios de la lista, actualizar seleccionados y actualizar todo lo disponible, con confirmación que enseña la lista exacta, fuentes compartidas, excluidos con motivo y aviso de corte si la propia entra expresa. SHALL enseñar el resumen final por servicio y el estado de la periódica: frecuencia y hora de Ajustes, última comprobación con origen, próxima calculada y omitidas por temporizador. NO SHALL ofrecer botón de vuelta atrás en este paso.

#### Scenario: Confirmar todo lo disponible
- **WHEN** se pide actualizar todo lo disponible
- **THEN** la confirmación SHALL listar los servicios y excluidos exactos antes de ejecutar

### Requirement: Vuelta atrás en la ficha
La tarjeta, la fila del servicio y la ficha SHALL enseñar la marca de actualización revertida. La ficha SHALL ofrecer volver atrás solo con anterior en disco y plazo vigente, desactivado con el motivo en caso contrario, y descartar mientras la anotación viga, con el aviso del temporizador nativo cuando la política efectiva siga activa. El diálogo SHALL enseñar el plan exacto —compartidos, avisos y bloqueos— y ejecutar solo la lista confirmada por el cliente de la casa.

#### Scenario: Botón desactivado con motivo
- **WHEN** la anterior ya no está en disco
- **THEN** el botón de volver atrás SHALL estar desactivado y el motivo SHALL leerse en la ficha

### Requirement: Observación en tarjeta y ficha
La tarjeta, la fila y la ficha SHALL enseñar la observación vigente con su fin, la cancelada a mano y la revertida automática con su señal. Ajustes SHALL decir que su ventana manda al armar cada observación. Las etiquetas de últimas acciones SHALL nombrar la vuelta automática y la cancelación en llano.

#### Scenario: Cancelada dicha en la ficha
- **WHEN** una parada manual cancela la observación
- **THEN** la ficha SHALL decir observación cancelada a mano

### Requirement: Zona de despliegue en la principal

La pantalla principal SHALL enseñar una zona de despliegue
sin página nueva: generador y ruta con su versión, versión
de Podman y aviso si difieren, identidad propia declarada
o detectada con su conflicto si lo hay, y SELinux con su
modo y diagnóstico. Lo degradado SHALL decirse con su
remedio y nada SHALL venderse como probado en máquina real.

#### Scenario: Zona con conflicto de identidad

- **WHEN** la identidad declarada y la detectada se
  contradicen
- **THEN** la zona SHALL enseñar el conflicto y que se
  protege la unión

### Requirement: Sección de versión de podpot distinguida

La página de actualizaciones SHALL enseñar una sección
de versión de podpot distinguida de la comprobación de
servicios, diciendo que no se pregunta nada hasta
pulsar. Al pulsar SHALL enseñar versión actual, digest
que corre, digest disponible y veredicto en llano, con
enlace al procedimiento manual de actualización y
vuelta atrás en la guía de publicación del idioma del
panel. NO SHALL ofrecer actualizar podpot desde esa
sección.

#### Scenario: Resultado tras pulsar

- **WHEN** la comprobación contesta disponible, al día
  o no comprobable
- **THEN** la sección SHALL enseñarlo con su motivo y
  salida si los hay, sin botón de actualizar podpot

### Requirement: Panel entero bilingüe

El panel entero SHALL enseñarse en español e inglés
según la preferencia guardada, con selector en la
cabecera: shell, principal con tarjetas y ficha,
editor, crear, limpieza, actualizaciones, ajustes,
terminal y diálogos. Ningún texto del escaparate SHALL
vender el panel entero bilingüe, la documentación
bilingüe o el cierre de la fase 6 como pendientes, ni
la release como hecha o autorizada.

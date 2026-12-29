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
agrupar por prefijo de nombre ni leer `groups.toml`, y el panel NO
SHALL consumir el campo `stack` de la API vieja. La comparación
interna del progreso y de la acción en curso SHALL seguir usando el
nombre de unidad, porque es el identificador que publican el canal de
trabajos y la API de acciones.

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

El panel SHALL ofrecer una página propia de creación con tres caminos: tarjeta nueva pidiendo nombre de tarjeta y del primer servicio, servicio en una tarjeta existente elegida de las descubiertas, y recurso de tipo volume, network, image o build. Cada camino SHALL precargar la plantilla mínima válida en el formulario tipado, con la etiqueta ya puesta cuando toca, y SHALL decir que el editor llega en la fase 2 sin vender el formulario como editor. Nada SHALL arrancarse al crear. Al crear con éxito SHALL volverse al panel enseñando lo creado desde el modelo refrescado, sin inventar estado; al fallar SHALL mostrarse el `error.message` devuelto por la API. La página principal NO SHALL llevar el formulario siempre visible, y SHALL ofrecer atajos desde la tarjeta a crear servicio en ella y desde recursos a crear recurso.

#### Scenario: Tarjeta nueva

- **WHEN** el usuario crea una tarjeta nueva con su primer servicio
- **THEN** el servicio SHALL nacer con la etiqueta de la tarjeta y el panel SHALL enseñar la tarjeta creada sin arrancarla

#### Scenario: Servicio en tarjeta existente

- **WHEN** el usuario elige una tarjeta descubierta y crea un servicio en ella
- **THEN** el servicio SHALL nacer con la etiqueta de esa tarjeta

#### Scenario: Recurso nuevo

- **WHEN** el usuario crea un recurso volume, network, image o build
- **THEN** el recurso SHALL nacer sin etiqueta y visible en su zona

#### Scenario: Error de creación

- **WHEN** la API responde con error a la creación
- **THEN** la página SHALL mostrar el `error.message` recibido sin dar la creación por buena

### Requirement: Consulta y precarga al editar una quadlet

El panel SHALL leer la definición de una quadlet existente antes de editarla (vía `GET /api/v1/quadlets/{name}`) y SHALL precargar el formulario con su tipo y sus campos reales. Al fallar la lectura SHALL mostrar el `error.message` devuelto por la API y NO SHALL abrir el formulario con valores inventados.

#### Scenario: Precarga de campos

- **WHEN** se abre la edición de una quadlet existente
- **THEN** el formulario SHALL precargarse con el tipo y los campos devueltos por la API

#### Scenario: Error de consulta

- **WHEN** la lectura de la quadlet falla
- **THEN** el panel SHALL mostrar el `error.message` devuelto por la API

### Requirement: Edición de quadlets desde el panel

El panel SHALL ofrecer la acción de editar una quadlet existente, reutilizando el formulario de creación precargado con el tipo y los campos de la quadlet seleccionada. El título de la tarjeta de edición SHALL identificar la quadlet por su `file_name` publicado por la API. Al guardar con éxito SHALL refrescar el listado; al fallar SHALL mostrar el `error.message` devuelto por la API.

#### Scenario: Edición correcta

- **WHEN** se guarda una edición válida desde el panel
- **THEN** la API SHALL responder con éxito y el listado SHALL refrescarse

#### Scenario: Título de edición con la identidad publicada

- **WHEN** el panel abre la edición de una quadlet
- **THEN** el título de la tarjeta SHALL identificar la quadlet por su `file_name`
- **AND** NO SHALL usar el nombre de unidad como identidad principal cuando el `file_name` esté disponible

#### Scenario: Error de edición

- **WHEN** la API rechaza una edición
- **THEN** el panel SHALL mostrar el `error.message` devuelto

### Requirement: Borrado de quadlets desde el panel

El panel SHALL ofrecer la acción de borrar una quadlet existente, solicitando confirmación antes de ejecutarla (acción destructiva). La confirmación y el aviso de éxito SHALL identificar la quadlet con la misma identidad que la fila y los nombres accesibles, es decir, el `file_name` publicado por la API. Al confirmar con éxito SHALL refrescar el listado; al fallar SHALL mostrar el `error.message` devuelto por la API.

#### Scenario: Confirmación antes de borrar

- **WHEN** se pulsa borrar sobre una quadlet
- **THEN** el panel SHALL pedir confirmación antes de enviar la petición

#### Scenario: Confirmación con la identidad publicada

- **WHEN** el panel muestra la confirmación de borrado de una quadlet
- **THEN** el título y la descripción SHALL identificar la quadlet por su `file_name`
- **AND** NO SHALL usar el nombre de unidad como identidad principal cuando el `file_name` esté disponible

#### Scenario: Aviso de borrado con la identidad publicada

- **WHEN** el borrado se completa con éxito
- **THEN** el aviso SHALL identificar la quadlet por su `file_name`
- **AND** NO SHALL usar el nombre de unidad como identidad principal cuando el `file_name` esté disponible

#### Scenario: Borrado confirmado

- **WHEN** el usuario confirma el borrado y la API responde con éxito
- **THEN** el listado SHALL refrescarse sin la quadlet borrada

#### Scenario: Borrado cancelado

- **WHEN** el usuario cancela la confirmación
- **THEN** NO SHALL enviarse petición alguna de borrado

#### Scenario: Fallback defensivo ante identidad vacía

- **WHEN** una quadlet llega con `file_name` vacío
- **THEN** la confirmación y el aviso SHALL usar el nombre de unidad como identidad
- **AND** NO SHALL renderizar el literal `null`

### Requirement: Identidad de quadlet para las acciones

El panel SHALL usar el `file_name` que publica la API como identidad de la quadlet para las acciones de editar y borrar. El panel NO SHALL deducir el nombre de fichero invirtiendo el nombre de unidad, porque esa regla inversa no es inyectiva y puede apuntar al fichero equivocado. El contrato de la API SHALL tratar `file_name` como cadena no nula; la UI SHALL limitarse a un fallback defensivo ante cadena vacía.

#### Scenario: Editar y borrar usan la identidad publicada

- **WHEN** el usuario edita o borra una quadlet del listado
- **THEN** el panel SHALL operar sobre el `file_name` recibido de la API para esa quadlet

#### Scenario: Dos quadlets con nombres de unidad colisionados

- **WHEN** el listado contiene dos quadlets cuyos nombres de unidad no permiten distinguirlas (p. ej. `web-volume.service`)
- **THEN** el panel SHALL operar sobre el `file_name` correcto de cada una, sin confundirlas

#### Scenario: Fallback defensivo ante identidad vacía

- **WHEN** una quadlet llega con `file_name` vacío
- **THEN** la UI SHALL usar el nombre de unidad como identidad mostrada y accesible
- **AND** NO SHALL renderizar el literal `null`

### Requirement: Panel en vivo

El panel SHALL mantenerse al día con el estado real de las quadlets suscribiéndose al canal SSE (`GET /api/v1/units/stream`). Al recibir un evento SHALL actualizar el listado con la instantánea recibida, sin esperar a una acción del usuario. La suscripción SHALL cerrarse al desmontar el panel y SHALL reconectar automáticamente si la conexión se corta. Si el canal no está disponible, el panel SHALL seguir funcionando con la carga inicial de `GET /api/v1/units`.

#### Scenario: Cambio reflejado sin acción del usuario

- **WHEN** cambia el estado de una quadlet fuera del panel (otro cliente, `systemctl --user`, un fallo)
- **THEN** el panel SHALL reflejar el nuevo estado al recibir el evento del canal

#### Scenario: Baja al desmontar

- **WHEN** el panel se desmonta
- **THEN** SHALL cerrar la suscripción al canal

#### Scenario: Canal no disponible

- **WHEN** el canal SSE no puede establecerse o se corta
- **THEN** el panel SHALL seguir mostrando el listado de la carga inicial y SHALL reintentar la suscripción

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

El panel SHALL permitir abrir un visor de logs para una unidad desde el listado en un modal; el visor SHALL ofrecer búsqueda de líneas y autodesplazamiento condicional. Al abrirlo SHALL suscribirse al canal SSE de logs de esa unidad y mostrar las líneas recibidas, distinguiendo su origen cuando proceda. El visor SHALL mantenerse al día con las líneas nuevas mientras esté abierto. Al cerrarlo SHALL darse de baja del canal. Si el canal no está disponible, el visor SHALL comunicar el error sin romper el resto del panel.

#### Scenario: Abrir el visor

- **WHEN** el usuario abre los logs de una unidad
- **THEN** SHALL mostrarse en un modal las líneas recibidas por el canal de esa unidad

#### Scenario: Líneas nuevas en vivo

- **WHEN** llega una línea nueva mientras el visor está abierto
- **THEN** SHALL añadirse a lo mostrado

#### Scenario: Cerrar el visor

- **WHEN** el usuario cierra el visor
- **THEN** SHALL darse de baja del canal

#### Scenario: Canal no disponible

- **WHEN** el canal de logs no puede establecerse o falla
- **THEN** el visor SHALL mostrar el error sin afectar al resto del panel

#### Scenario: Búsqueda de líneas

- **WHEN** el usuario escribe un término en el buscador del visor
- **THEN** SHALL mostrarse solo las líneas que lo contienen

### Requirement: Progreso de las acciones en el panel

El panel SHALL suscribirse al canal SSE de trabajos (`GET /api/v1/jobs/stream`) y mantener, por unidad, el conjunto de jobs en curso (alta al recibir la fase `new`, baja al recibir la fase `done`). SHALL mostrar por unidad el indicador «en curso» con el tipo de acción mientras haya un job para esa unidad, mediante un `Spin` y deshabilitando los botones de acción de esa unidad. Tras un cambio de estado informado por SSE, la unidad SHALL resaltarse durante 2 s. La suscripción SHALL cerrarse al desmontar el panel y SHALL reconectar automáticamente si la conexión se corta. Si el canal no está disponible, el panel SHALL seguir funcionando con su comportamiento actual, sin el indicador de progreso.

#### Scenario: Indicador al crearse un job

- **WHEN** llega un evento de fase `new` para una unidad
- **THEN** el panel SHALL mostrar esa unidad como «en curso» con el tipo de acción, con `Spin` y los botones deshabilitados

#### Scenario: Indicador al terminar el job

- **WHEN** llega un evento de fase `done` para una unidad
- **THEN** el panel SHALL dejar de mostrar el indicador de progreso y SHALL volver a habilitar los botones de esa unidad

#### Scenario: Baja al desmontar

- **WHEN** el panel se desmonta
- **THEN** SHALL cerrar la suscripción al canal de trabajos

#### Scenario: Canal no disponible

- **WHEN** el canal de trabajos no puede establecerse o se corta
- **THEN** el panel SHALL seguir funcionando sin el indicador de progreso y SHALL reintentar la suscripción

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

### Requirement: Listado agrupado por stack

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

El panel SHALL mostrar cuatro tarjetas de métricas calculadas desde
los servicios del modelo: total, en ejecución, parados y fallidos.
Los recursos NO SHALL contar en esos recuentos. El panel NO SHALL
mostrar una métrica de actualizaciones porque el backend no expone
ese dato en esta fase.

#### Scenario: Conteo desde el modelo

- **WHEN** llega una instantánea con servicios en marcha, parados y
  fallidos
- **THEN** cada tarjeta de métrica SHALL reflejar el recuento
  correspondiente y actualizarse con el siguiente evento del canal

### Requirement: Búsqueda con debounce

El panel SHALL ofrecer un campo de búsqueda que filtre por tarjeta,
servicio, recurso, externo y nombre de archivo, combinable con los
filtros de tipo y estado.

#### Scenario: Búsqueda por tarjeta

- **WHEN** el usuario escribe el nombre de una tarjeta
- **THEN** SHALL mostrarse esa tarjeta con sus servicios y los
  recursos que referencia

#### Scenario: Combinación con filtros

- **WHEN** hay un filtro de estado activo y se escribe texto de
  búsqueda
- **THEN** SHALL aplicarse ambos criterios a la vez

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

El panel SHALL exponer tres niveles de fondo mediante las variables CSS `--podpot-fondo-pagina`, `--podpot-fondo-stack` y `--podpot-fondo-elemento`. En tema oscuro, la luminancia SHALL cumplir estrictamente `página < contenedor de stack < tarjeta de elemento`, de modo que el fondo de la página sea notablemente más oscuro que el del contenedor del stack. En tema claro SHALL conservarse la apariencia actual sin regresiones.

#### Scenario: Tres niveles en tema oscuro

- **GIVEN** el panel con el tema oscuro activo
- **WHEN** se renderizan la página, el contenedor de un stack y las tarjetas de sus elementos
- **THEN** los fondos aplicados SHALL cumplir `página < stack < elemento` en luminancia y SHALL derivarse de los tokens `colorBgLayout`, `colorBgContainer` y `colorBgElevated` de Ant Design

#### Scenario: Tema claro sin regresión

- **GIVEN** el panel con el tema claro activo
- **WHEN** se renderiza el panel
- **THEN** SHALL conservarse la apariencia previa y las tres variables CSS SHALL estar definidas

### Requirement: Acciones masivas por stack


Arrancar, parar y reiniciar una tarjeta SHALL actuar solo sobre sus
servicios, nunca sobre los recursos referenciados. Parar una tarjeta
SHALL pedir confirmación listando los servicios que se paran y
diciendo qué recursos compartidos se respetan. El resultado SHALL
enseñarse por servicio: un parcial NO SHALL resumirse como éxito.
La tarjeta propia protegida NO SHALL poder pararse en lote y su
reinicio SHALL avisar del corte del panel y pedir reautenticación
como la acción individual. Lo bloqueado SHALL desactivarse con su
motivo visible.

#### Scenario: Parar tarjeta con compartido

- **WHEN** el usuario para una tarjeta que referencia una red
  compartida
- **THEN** la confirmación SHALL listar los servicios y decir que la
  red compartida se respeta

#### Scenario: Resultado parcial enseñado

- **WHEN** un servicio falla y otro no al accionar la tarjeta
- **THEN** el aviso SHALL decir el desenlace de cada servicio sin
  resumirlo como éxito

### Requirement: Indicador y contador de estado del stack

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

### Requirement: Cliente del panel con cabecera CSRF

El cliente HTTP del panel SHALL mandar `x-podpot-request: 1` en POST, PUT, PATCH y DELETE, y NO SHALL mandarla en GET. Un `403` con código `csrf_rejected`, `host_not_allowed` u `origin_not_allowed` NO SHALL tratarse como pérdida de sesión ni como acceso denegado por lista: solo el `401` es sin sesión y solo el `403` `forbidden` es sin acceso. El tipo de la salud SHALL llevar solo estado y modo de autenticación, sin versión. El `index.html` NO SHALL llevar script inline: el tema inicial SHALL fijarse desde un archivo propio para que la CSP pueda prohibir el script inline.

#### Scenario: Mutación del panel

- **WHEN** el panel crea, edita, borra, acciona o cierra sesión
- **THEN** la petición SHALL llevar `x-podpot-request: 1`; una lectura GET NO SHALL llevarla

#### Scenario: Rechazo CSRF en el panel

- **WHEN** la API contesta `403` con código `csrf_rejected`
- **THEN** el panel NO SHALL descartar la sesión ni volver a la portada como si hubiera caducado

### Requirement: Reautenticación y unidad protegida en el panel

El panel SHALL detectar el `403` con código `reauth_required` sin tratarlo como pérdida de sesión ni como acceso denegado, y SHALL guiar a reautenticarse con retorno local a la vista actual. Si la acción era guardar una edición, el panel SHALL guardar el borrador del formulario en `sessionStorage` solo al saltar a reautenticar, SHALL restaurarlo al volver a la misma Quadlet y SHALL borrarlo al guardar o cancelar; NO SHALL guardarse borrador en el servidor. Tras reautenticar, el panel NO SHALL reejecutar solo el borrado, la edición ni el reinicio: el usuario confirma otra vez ya reautenticado.

La unidad propia declarada SHALL enseñarse como protegida: parar, editar y borrar SHALL estar deshabilitados con su aviso, la parada masiva del stack SHALL excluirla y reiniciarla SHALL pedir confirmación avisando de que el panel se cortará mientras podpot reinicia.

#### Scenario: Borrador conservado al reautenticar

- **WHEN** guardar una edición contesta `reauth_required` y el usuario vuelve de reautenticarse
- **THEN** la edición de la misma Quadlet SHALL abrirse con el borrador restaurado, sin guardar nada sola

#### Scenario: Borrado no reejecutado

- **WHEN** borrar contesta `reauth_required` y el usuario vuelve de reautenticarse
- **THEN** la Quadlet NO SHALL borrarse sola: SHALL hacer falta confirmar el borrado otra vez

#### Scenario: Unidad protegida en el listado

- **WHEN** el listado trae la unidad propia con `protected: true`
- **THEN** el panel SHALL marcarla protegida, deshabilitar parar, editar y borrar, y pedir confirmación con aviso de corte para reiniciarla

### Requirement: Ficha con tres verdades

La ficha de un servicio y la de un recurso SHALL enseñar las tres
verdades: archivo y ruta, unidad esperada con su estado de carga y
actividad, y objeto real con su nombre y estado, incluidos los tres
nombres cuando difieren. SHALL enseñar imagen declarada, política
`AutoUpdate=` declarada en el servicio, referencias resueltas —por
nombre marcada como tal— y discrepancias con su explicación y acción
posible. La ficha de un recurso SHALL listar quién lo usa, con
enlaces a las fichas de esos servicios, y la referencia desde una
tarjeta SHALL enlazar con la ficha del recurso. Logs y edición SHALL
abrirse desde la ficha reutilizando el visor y el formulario
actuales, con sus guardas.

#### Scenario: Tres nombres distintos

- **WHEN** un servicio declara `ContainerName=` distinto del nombre
  por defecto
- **THEN** su ficha SHALL enseñar archivo, unidad y contenedor real

#### Scenario: Quién usa un recurso

- **WHEN** el usuario abre la ficha de un recurso usado por dos
  tarjetas
- **THEN** SHALL ver ambos usos y la marca de compartido con quién

### Requirement: Externos y no soportados sin acciones

Los objetos de Podman sin archivo descubierto SHALL mostrarse en su
zona, marcados *sin Quadlet*, con tipo, nombre, estado e imagen
cuando aplique, sin acciones de ciclo de vida y con el aviso de que
su salida llega con la limpieza de la fase 4. Los archivos no
soportados o excluidos SHALL mostrarse con su motivo, sin acciones.

#### Scenario: Externo visible sin acciones

- **WHEN** Podman tiene un contenedor que ningún archivo reclama
- **THEN** SHALL aparecer en externos marcado *sin Quadlet* y sin
  botones de acción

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

Lo que el modelo aún no acciona SHALL desactivarse diciendo por qué: actuar sobre una entidad bloqueada por discrepancia, con el archivo con errores o con la unidad no cargada, editar un `.pod` no soportado, y parar, editar o borrar la unidad propia de podpot, cuyo reinicio SHALL pedir confirmación avisando del corte del panel. Accionar un recurso compartido desde su ficha SHALL pedir confirmación listando las tarjetas y servicios afectados.

#### Scenario: Pod no editable

- **WHEN** el usuario ve un archivo `.pod` no soportado
- **THEN** editar SHALL estar desactivado o rechazado con el motivo visible

#### Scenario: Recurso compartido accionado desde su ficha

- **WHEN** el usuario acciona un recurso que usan varias tarjetas
- **THEN** la confirmación SHALL listar las tarjetas y servicios afectados antes de ejecutar

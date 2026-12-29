# ui Specification

## MODIFIED Requirements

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

### Requirement: Bloqueos dichos sin fingir

Lo que el modelo aún no acciona SHALL desactivarse diciendo por qué: actuar sobre una entidad bloqueada por discrepancia, con el archivo con errores o con la unidad no cargada, editar un `.pod` no soportado, y parar, editar o borrar la unidad propia de podpot, cuyo reinicio SHALL pedir confirmación avisando del corte del panel. Accionar un recurso compartido desde su ficha SHALL pedir confirmación listando las tarjetas y servicios afectados.

#### Scenario: Pod no editable

- **WHEN** el usuario ve un archivo `.pod` no soportado
- **THEN** editar SHALL estar desactivado o rechazado con el motivo visible

#### Scenario: Recurso compartido accionado desde su ficha

- **WHEN** el usuario acciona un recurso que usan varias tarjetas
- **THEN** la confirmación SHALL listar las tarjetas y servicios afectados antes de ejecutar

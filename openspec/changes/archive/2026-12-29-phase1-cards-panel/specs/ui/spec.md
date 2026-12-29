# ui Specification

## MODIFIED Requirements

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

### Requirement: Acciones masivas por stack

Hasta el PR 4 de la fase 1, las acciones de tarjeta en lote SHALL
estar desactivadas con el motivo visible en la tarjeta: accionar en
lote sobre el modelo nuevo llega en ese PR y, mientras tanto, el
panel NO SHALL parar ni arrancar recursos compartidos por la puerta
de atrás reutilizando el lote del modelo anterior. Las acciones
individuales de servicio y recurso SHALL seguir disponibles.

#### Scenario: Lote desactivado con motivo

- **WHEN** el usuario ve una tarjeta
- **THEN** arrancar, parar y reiniciar en lote SHALL estar
  desactivados y el motivo SHALL leerse en la tarjeta

#### Scenario: Individual sigue disponible

- **WHEN** el usuario acciona un servicio concreto de la tarjeta
- **THEN** la acción individual SHALL ejecutarse como antes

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

## ADDED Requirements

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

Lo que el modelo aún no acciona SHALL desactivarse diciendo por qué:
editar y borrar `.image` y `.build` hasta el PR 5, actuar sobre una
entidad bloqueada por discrepancia o con la unidad no cargada, y
parar, editar o borrar la unidad propia de podpot, cuyo reinicio
SHALL pedir confirmación avisando del corte del panel.

#### Scenario: Recurso image sin edición todavía

- **WHEN** el usuario ve un recurso `.image`
- **THEN** editar y borrar SHALL estar desactivados con el motivo
  visible o en el aviso del control

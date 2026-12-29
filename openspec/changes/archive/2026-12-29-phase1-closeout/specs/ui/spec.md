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

### Requirement: Borrado de quadlets desde el panel

El panel SHALL ofrecer la acción de borrar una quadlet existente, solicitando confirmación antes de ejecutarla (acción destructiva). La confirmación y el aviso de éxito SHALL identificar la quadlet con la misma identidad que la fila y los nombres accesibles, es decir, el nombre de archivo que publica el modelo. Al confirmar con éxito SHALL refrescar el listado; al fallar SHALL mostrar el `error.message` devuelto por la API.

#### Scenario: Confirmación antes de borrar

- **WHEN** se pulsa borrar sobre una quadlet
- **THEN** el panel SHALL pedir confirmación antes de enviar la petición

#### Scenario: Confirmación con la identidad publicada

- **WHEN** el panel muestra la confirmación de borrado de una quadlet
- **THEN** el título y la descripción SHALL identificar la quadlet por su nombre de archivo
- **AND** NO SHALL usar el nombre de unidad como identidad principal

#### Scenario: Aviso de borrado con la identidad publicada

- **WHEN** el borrado se completa con éxito
- **THEN** el aviso SHALL identificar la quadlet por su nombre de archivo
- **AND** NO SHALL usar el nombre de unidad como identidad principal

#### Scenario: Borrado confirmado

- **WHEN** el usuario confirma el borrado y la API responde con éxito
- **THEN** el listado SHALL refrescarse sin la quadlet borrada

#### Scenario: Borrado cancelado

- **WHEN** el usuario cancela la confirmación
- **THEN** NO SHALL enviarse petición alguna de borrado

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

### Requirement: Reautenticación y unidad protegida en el panel

El panel SHALL detectar el `403` con código `reauth_required` sin tratarlo como pérdida de sesión ni como acceso denegado, y SHALL guiar a reautenticarse con retorno local a la vista actual. Si la acción era guardar una edición, el panel SHALL guardar el borrador del formulario en `sessionStorage` solo al saltar a reautenticar, SHALL restaurarlo al volver a la misma Quadlet y SHALL borrarlo al guardar o cancelar; NO SHALL guardarse borrador en el servidor. Tras reautenticar, el panel NO SHALL reejecutar solo el borrado, la edición ni el reinicio: el usuario confirma otra vez ya reautenticado.

La unidad propia declarada SHALL enseñarse como protegida en su tarjeta: parar, editar y borrar SHALL estar deshabilitados con su aviso, la parada de la tarjeta SHALL excluirla o bloquearse con el motivo, y reiniciarla SHALL pedir confirmación avisando de que el panel se cortará mientras podpot reinicia.

#### Scenario: Borrador conservado al reautenticar

- **WHEN** guardar una edición contesta `reauth_required` y el usuario vuelve de reautenticarse
- **THEN** la edición de la misma Quadlet SHALL abrirse con el borrador restaurado, sin guardar nada sola

#### Scenario: Borrado no reejecutado

- **WHEN** borrar contesta `reauth_required` y el usuario vuelve de reautenticarse
- **THEN** la Quadlet NO SHALL borrarse sola: SHALL hacer falta confirmar el borrado otra vez

#### Scenario: Unidad protegida en la tarjeta

- **WHEN** el modelo trae la unidad propia con `protected: true`
- **THEN** el panel SHALL marcarla protegida, deshabilitar parar, editar y borrar, y pedir confirmación con aviso de corte para reiniciarla

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: Listado agrupado por stack

**Reason**: El nombre venía de la agrupación anterior; el contenido ya describe tarjetas por etiqueta y se conserva como *Listado en tarjetas*.
**Migration**: Ninguna para el usuario; el requisito renombrado manda.

### Requirement: Acciones masivas por stack

**Reason**: El nombre venía de la agrupación anterior; se conserva como *Acciones de tarjeta*.
**Migration**: Ninguna para el usuario; el requisito renombrado manda.

### Requirement: Indicador y contador de estado del stack

**Reason**: El nombre venía de la agrupación anterior; se conserva como *Indicador y contador de estado de la tarjeta*.
**Migration**: Ninguna para el usuario; el requisito renombrado manda.

### Requirement: Búsqueda con debounce

**Reason**: El panel del modelo busca de forma inmediata desde el PR 3 de la fase 1; el nombre prometía un debounce que ya no existe.
**Migration**: Ninguna para el usuario; manda *Búsqueda inmediata*.

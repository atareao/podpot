## MODIFIED Requirements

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

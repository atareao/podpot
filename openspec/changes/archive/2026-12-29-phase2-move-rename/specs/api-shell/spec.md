## MODIFIED Requirements

### Requirement: Rutas de contenido del editor

El servidor SHALL exponer el contenido crudo de un Quadlet
descubierto como `GET /api/v1/editor/quadlets/{file}/content`,
`PUT` sobre la misma ruta para guardar y `POST` sobre la misma
ruta para crear sin pisar, sus copias como `GET
/api/v1/editor/quadlets/{file}/backups`, su restauración como
`POST /api/v1/editor/quadlets/{file}/restore` y el estado del
generador como `GET /api/v1/editor/generator`, tras el gate de
sesión de la superficie de negocio. Abrir SHALL devolver texto,
huella, copias, estado del generador y si el archivo es la Quadlet
propia dentro de la envoltura `{data}` sin pedir reautenticación
reciente. Guardar, crear y restaurar SHALL exigir la guarda CSRF
de mutaciones y autenticación reciente, con `403` y código
`reauth_required` si no la hay, sin tocar el disco. La Quadlet
propia declarada SHALL poder guardarse, crearse y restaurarse por
esta vía; parar y borrar siguen bloqueados.

El contenido de un archivo referenciado SHALL exponerse como `GET
/api/v1/editor/references/{entity}/content` y sus copias como `GET
/api/v1/editor/references/{entity}/backups`, con la clave y el
valor declarados en la consulta, guardar como `PUT` sobre la ruta
de contenido y restaurar como `POST
/api/v1/editor/references/{entity}/restore`, con clave y valor
declarados en el cuerpo. El servidor SHALL resolver la tripleta
contra el modelo reconstruido y NO SHALL aceptar una ruta libre:
lo no declarado SHALL contestar `404` con código
`reference_not_found` sin leerlo y lo declarado no editable SHALL
contestar `409` con código `reference_not_editable` y detalle con
motivo, ruta resuelta y montaje que falta si procede. Abrir, listar
copias, guardar y restaurar un referenciado SHALL exigir
autenticación reciente antes de resolver o leer, y guardar y
restaurar además la guarda CSRF de mutaciones. Cada guardado,
creación y restauración SHALL registrarse en el journal con actor,
archivo, acción y resultado, nunca con contenido ni con la salida
del generador.

Mover un servicio y renombrar una tarjeta SHALL exponerse como
plan y ejecución: `POST /api/v1/editor/services/{file}/move/plan`
y `POST /api/v1/editor/services/{file}/move`, y
`POST /api/v1/editor/cards/{id}/rename/plan` y
`POST /api/v1/editor/cards/{id}/rename`, con el destino en el
cuerpo —nombre de tarjeta o nulo para tarjeta propia al mover—.
El servidor SHALL resolver servicio y tarjeta contra el modelo
reconstruido: lo no descubierto SHALL contestar `404` sin tocar
disco y la tarjeta propia de podpot SHALL contestar `403` con
código `protected_unit`. El plan SHALL devolver origen, destino,
si el destino ya existe, la lista exacta de archivos con su
huella y si ya está en el destino, sin escribir nada. Ejecutar
SHALL llevar además las huellas del plan y SHALL exigir que la
membresía y cada huella sigan siendo las enseñadas: si no, no
SHALL escribirse ninguno. Plan y ejecución SHALL exigir la
guarda CSRF de mutaciones y autenticación reciente antes de
resolver o tocar el disco. Cada ejecución SHALL registrarse en
el journal con actor, acción, origen, destino, archivos y
resultado, nunca con contenido.

#### Scenario: Abrir contenido con sesión

- **WHEN** una sesión permitida abre un Quadlet descubierto
- **THEN** SHALL responder `200` con texto, huella, copias, estado
  del generador y marca de propia dentro de `data`

#### Scenario: Guardar sin autenticación reciente

- **WHEN** se guarda con autenticación de más de 15 minutos
- **THEN** SHALL responder `403` con código `reauth_required` y el
  archivo SHALL quedar intacto

#### Scenario: Guardar la Quadlet propia

- **WHEN** se guarda la Quadlet propia declarada con autenticación
  reciente y el generador acepta el candidato
- **THEN** SHALL guardarse con copia y recarga, sin reiniciar

#### Scenario: Crear por la ruta de contenido

- **WHEN** se crea un archivo nuevo por la ruta de contenido
- **THEN** SHALL validarse en contexto, escribirse sin pisar y
  recargarse sin arrancar nada

#### Scenario: Referenciado no declarado

- **WHEN** se pide un referenciado cuya entidad, clave y valor no
  declara ningún archivo descubierto
- **THEN** SHALL responder `404` con `reference_not_found` sin leer
  ningún archivo

#### Scenario: Abrir referenciado sin autenticación reciente

- **WHEN** se abre un referenciado con autenticación de más de 15
  minutos
- **THEN** SHALL responder `403` con `reauth_required` sin enseñar
  contenido

#### Scenario: Plan de mover sin escribir

- **WHEN** se pide el plan de mover un servicio a una tarjeta
  que ya existe
- **THEN** SHALL responder con origen, destino, unión a la
  tarjeta existente y la lista de archivos con su huella, sin
  cambiar ningún archivo

#### Scenario: Ejecutar con huella vieja no escribe ninguno

- **WHEN** se ejecuta un renombrado y un archivo cambió desde
  el plan
- **THEN** SHALL responder conflicto nombrando el archivo y
  ningún archivo SHALL quedar escrito

#### Scenario: Mover la tarjeta propia de podpot

- **WHEN** se pide mover o renombrar la tarjeta propia de
  podpot, o unir un servicio a ella
- **THEN** SHALL responder `403` con código `protected_unit`
  sin tocar el disco

### Requirement: Detalle estructurado en el error

La envoltura de error SHALL llevar un campo `details` solo cuando
el desenlace lo necesita: contenido y huella actuales en conflicto,
salida del generador cuando el candidato no valida, ruta buscada
cuando el generador no está alcanzable, copia y huella nueva cuando
la recarga falla tras guardar, tamaño y límite cuando el contenido
no cabe, y motivo, ruta resuelta y montaje que falta cuando un
referenciado declarado no es editable. Sin detalle, la envoltura
SHALL ser exactamente código y mensaje como hasta ahora.

El detalle SHALL llevar además el archivo y el motivo cuando un
candidato de mover o renombrar bloquea el conjunto, y las listas
de restaurados y no restaurados y el archivo que falló cuando la
escritura múltiple queda parcial.

#### Scenario: Conflicto con detalle

- **WHEN** guardar contesta conflicto
- **THEN** el error SHALL llevar el contenido actual y su huella en
  `details`

#### Scenario: Error sin detalle

- **WHEN** un error no necesita detalle
- **THEN** la envoltura SHALL llevar solo código y mensaje

#### Scenario: Parcial con detalle

- **WHEN** la escritura de un renombrado falla a mitad y lo
  escrito se restaura
- **THEN** el error SHALL llevar código de parcial y el detalle
  con restaurados, no restaurados y el archivo que falló

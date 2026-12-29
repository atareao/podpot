## REMOVED Requirements

### Requirement: Ruta de creación de quadlets

**Reason**: Crear pasa a la API de contenido del editor; la ruta
tipada de escritura muere con el formulario.
**Migration**: `POST /api/v1/editor/quadlets/{file}/content` con
el texto de la plantilla editada.

### Requirement: Ruta de edición de quadlets

**Reason**: Editar pasa a la API de contenido del editor; la ruta
tipada reescribía desde campos modelados y perdía contenido.
**Migration**: `PUT /api/v1/editor/quadlets/{file}/content` con
texto entero y huella base.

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
esta vía; parar y borrar siguen bloqueados. Cada guardado,
creación y restauración SHALL registrarse en el journal con actor,
archivo, acción y resultado, nunca con contenido ni con la salida
del generador.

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

### Requirement: Guardas de acciones delicadas y unidad propia

La API SHALL proteger la unidad propia declarada con
`PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`: si se declara una de
las dos variables SHALL declararse también la otra, y ambas SHALL
validarse al arrancar. Parar la unidad propia SHALL responder
`403` con código `protected_unit`; borrar su Quadlet SHALL
responder también `403` con código `protected_unit`; editarla por
el pipeline seguro SHALL permitirse validada sin aplicar hasta el
siguiente reinicio; reiniciarla SHALL exigir autenticación
reciente como acción delicada. Sin declaración, podpot NO SHALL
adivinar la unidad propia por nombre. La instantánea del modelo
SHALL marcar `protected: true` en la tarjeta y el servicio propios
declarados, para que el panel avise sin reconstruir la identidad.

Accionar lo que no sea lo descubierto en la raíz —un archivo que
el modelo no conoce o una unidad con procedencia de otra ruta—
SHALL responder `404` con código `unit_not_found` aunque systemd
la conozca, sin llamar a `StartUnit`, `StopUnit` ni
`RestartUnit`. Pedir los logs de un archivo así SHALL responder
también `404` con código `unit_not_found` sin abrir el flujo. En
binario de release, `PODPOT_SYSTEMD=fake` SHALL ser un error de
configuración y el proceso NO SHALL arrancar; el fake SHALL seguir
disponible en tests y desarrollo debug.

#### Scenario: Parar la unidad propia

- **WHEN** se para la unidad declarada en `PODPOT_SELF_UNIT`
- **THEN** SHALL responder `403` con código `protected_unit` y la
  unidad NO SHALL pararse

#### Scenario: Borrar la Quadlet propia

- **WHEN** se borra el fichero declarado en `PODPOT_SELF_QUADLET`
- **THEN** SHALL responder `403` con código `protected_unit` y el
  fichero SHALL quedar intacto

#### Scenario: Editar la Quadlet propia

- **WHEN** se edita el fichero declarado en `PODPOT_SELF_QUADLET`
  por la API de contenido
- **THEN** SHALL guardarse validado sin aplicar hasta el siguiente
  reinicio

#### Scenario: Identidad propia a medias

- **WHEN** se declara solo una de `PODPOT_SELF_UNIT` y
  `PODPOT_SELF_QUADLET`
- **THEN** el arranque SHALL fallar nombrando la variable que falta

#### Scenario: Accionar fuera de la raíz

- **WHEN** se acciona una entidad que el modelo no descubre en la
  raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin
  llamar a `StartUnit`, `StopUnit` ni `RestartUnit`

#### Scenario: Logs fuera de la raíz

- **WHEN** se piden los logs de un archivo que no es un servicio
  descubierto en la raíz
- **THEN** SHALL responder `404` con código `unit_not_found` sin
  abrir el flujo

#### Scenario: Fake en release

- **WHEN** un binario de release arranca con `PODPOT_SYSTEMD=fake`
- **THEN** SHALL fallar como error de configuración; en tests y
  debug el fake SHALL seguir disponible

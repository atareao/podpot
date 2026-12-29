# api-shell Specification

## ADDED Requirements

### Requirement: Rutas de contenido del editor

El servidor SHALL exponer el contenido crudo de un Quadlet
descubierto como `GET /api/v1/editor/quadlets/{file}/content` y
`PUT` sobre la misma ruta, sus copias como `GET
/api/v1/editor/quadlets/{file}/backups` y su restauración como
`POST /api/v1/editor/quadlets/{file}/restore`, tras el gate de
sesión de la superficie de negocio. Abrir SHALL devolver texto,
huella, copias y estado del generador dentro de la envoltura
`{data}` sin pedir reautenticación reciente. Guardar y restaurar
SHALL exigir la guarda CSRF de mutaciones y autenticación reciente,
con `403` y código `reauth_required` si no la hay, sin tocar el
disco. La Quadlet propia declarada SHALL seguir bloqueada para
guardar y restaurar con `403` y código `protected_unit` hasta que
el editor llegue al panel. Cada guardado y restauración SHALL
registrarse en el journal con actor, archivo, acción y resultado,
nunca con contenido ni con la salida del generador.

#### Scenario: Abrir contenido con sesión

- **WHEN** una sesión permitida abre un Quadlet descubierto
- **THEN** SHALL responder `200` con texto, huella, copias y estado
  del generador dentro de `data`

#### Scenario: Guardar sin autenticación reciente

- **WHEN** se guarda con autenticación de más de 15 minutos
- **THEN** SHALL responder `403` con código `reauth_required` y el
  archivo SHALL quedar intacto

#### Scenario: Guardar la Quadlet propia

- **WHEN** se guarda la Quadlet propia declarada
- **THEN** SHALL responder `403` con código `protected_unit` y el
  archivo SHALL quedar intacto

### Requirement: Detalle estructurado en el error

La envoltura de error SHALL llevar un campo `details` solo cuando
el desenlace lo necesita: contenido y huella actuales en conflicto,
salida del generador cuando el candidato no valida, ruta buscada
cuando el generador no está alcanzable, copia y huella nueva cuando
la recarga falla tras guardar, y tamaño y límite cuando el
contenido no cabe. Sin detalle, la envoltura SHALL ser exactamente
código y mensaje como hasta ahora.

#### Scenario: Conflicto con detalle

- **WHEN** guardar contesta conflicto
- **THEN** el error SHALL llevar el contenido actual y su huella en
  `details`

#### Scenario: Error sin detalle

- **WHEN** un error no necesita detalle
- **THEN** la envoltura SHALL llevar solo código y mensaje

### Requirement: Límite de cuerpo del editor

Las rutas del editor SHALL llevar límite de cuerpo propio de 6 MiB
más 64 KiB, el sobre exacto de un contenido de 1 MiB en JSON en el
peor caso de escape. El resto de la API SHALL seguir acotado a
1 MiB. Un cuerpo por encima del límite que le toca SHALL contestar
`413` con código `payload_too_large` y la envoltura de la casa.

#### Scenario: Contenido dentro del límite con escapes

- **WHEN** se guarda un contenido de 1 MiB cuyo JSON ocupa más de
  1 MiB por los escapes
- **THEN** la petición SHALL atenderse y juzgarse por el límite de
  contenido

#### Scenario: Cuerpo por encima del límite del editor

- **WHEN** una ruta del editor recibe más de su límite
- **THEN** SHALL responder `413` con la envoltura de error

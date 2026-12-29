# quadlet-creation Specification

## MODIFIED Requirements

### Requirement: Validación de nombre y tipo

La aplicación SHALL validar el charset del stem y SHALL exigir que la extensión esté entre los cinco tipos gobernados (`container`, `volume`, `network`, `image`, `build`). `.pod`, `.kube`, `.artifact` y `.desktop` SHALL quedar excluidas de la creación. Un nombre inválido SHALL producir `InvalidName` y un tipo no permitido SHALL producir `InvalidKind`. El nombre de tarjeta de la etiqueta `podpot.stack` SHALL validarse con el mismo charset antes de tocar disco.

#### Scenario: Caracteres no válidos en el stem

- **WHEN** el stem contiene caracteres fuera del charset permitido
- **THEN** SHALL devolver un error tipado `InvalidName` y NUNCA escribir en disco

#### Scenario: Extensión no permitida

- **WHEN** la extensión no está entre los cinco tipos gobernados
- **THEN** SHALL devolver un error tipado `InvalidKind`

#### Scenario: `.pod` no creable

- **WHEN** se intenta crear una quadlet con extensión `.pod`
- **THEN** SHALL devolver un error tipado `InvalidKind`, sin escribir en disco

#### Scenario: Nombre de tarjeta inválido

- **WHEN** la etiqueta de tarjeta trae caracteres fuera del charset permitido
- **THEN** SHALL rechazarse antes de tocar disco

### Requirement: Recarga de systemd y nombre de unidad generado

Tras escribir el fichero, la aplicación SHALL pedir a systemd una recarga (`daemon-reload`) por D-Bus y SHALL devolver el nombre de unidad generado. Para `.container` el nombre de unidad SHALL ser `<stem>.service`; para `volume`, `network`, `image` y `build` SHALL ser `<stem>-<ext>.service`. Crear NUNCA SHALL arrancar la unidad.

#### Scenario: Recarga tras crear

- **WHEN** el fichero se ha escrito correctamente
- **THEN** SHALL invocar `daemon-reload` por D-Bus antes de dar la creación por concluida

#### Scenario: Nombre de unidad de contenedor

- **WHEN** se crea una quadlet `<stem>.container`
- **THEN** el nombre de unidad devuelto SHALL ser `<stem>.service`

#### Scenario: Nombre de unidad de recurso

- **WHEN** se crea una quadlet `<stem>.volume`, `<stem>.network`, `<stem>.image` o `<stem>.build`
- **THEN** el nombre de unidad devuelto SHALL ser `<stem>-<ext>.service`

#### Scenario: Crear no arranca

- **WHEN** se crea una quadlet por cualquier camino
- **THEN** ninguna unidad SHALL arrancarse

## ADDED Requirements

### Requirement: Etiqueta de tarjeta y referencias por archivo en el borrador

El borrador tipado de un `.container` SHALL admitir la etiqueta de tarjeta y las referencias a recursos por archivo (`Network=<archivo>.network`, `Volume=<archivo>.volume:<ruta>`, `Image=<archivo>.image` o `.build`), y el render SHALL escribirlas como `Label=podpot.stack=<nombre>` y las claves de referencia correspondientes. Un recurso SHALL nacer sin etiqueta. La plantilla NO SHALL escribir `AutoUpdate=` hasta que exista la política de ajustes.

#### Scenario: Servicio con etiqueta

- **WHEN** se crea un servicio para una tarjeta
- **THEN** el fichero SHALL llevar `Label=podpot.stack=<nombre>`

#### Scenario: Recurso sin etiqueta

- **WHEN** se crea un recurso
- **THEN** el fichero NO SHALL llevar etiqueta de tarjeta

#### Scenario: Referencias por archivo conservadas

- **WHEN** el borrador lleva referencias por archivo
- **THEN** el render SHALL escribirlas y la lectura SHALL devolverlas

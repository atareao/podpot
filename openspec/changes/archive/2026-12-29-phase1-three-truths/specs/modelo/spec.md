# modelo Specification

## Purpose

El modelo de dominio de podpot: tarjetas por etiqueta, recursos sin
dueña, externos sin Quadlet y las tres verdades —archivo, systemd y
Podman— unidas con referencias resueltas y discrepancias visibles.

## ADDED Requirements

### Requirement: Tarjetas por etiqueta y tarjeta propia

Las tarjetas SHALL agrupar `.container` solo por
`Label=podpot.stack=<nombre>`, clave fija y no configurable. Un
`.container` sin etiqueta SHALL obtener tarjeta propia nombrada por
su unidad, sin tarjeta común de no agrupados. Cada servicio y recurso
SHALL identificarse por su nombre de archivo. El estado agregado de
una tarjeta SHALL distinguir todo en marcha, todo parado, mezcla,
algún servicio fallido, discrepancia que impide actuar con seguridad
y estado desconocido por error de lectura; un agregado verde con un
servicio fallido dentro NO SHALL permitirse.

#### Scenario: Dos servicios con la misma etiqueta

- **WHEN** dos `.container` llevan `Label=podpot.stack=atareao`
- **THEN** el modelo SHALL enseñar una tarjeta `atareao` con los dos
  servicios

#### Scenario: Servicio sin etiqueta

- **WHEN** un `.container` no lleva la etiqueta
- **THEN** SHALL aparecer en tarjeta propia, marcada como tal

### Requirement: Recursos sin dueña y grafo de uso

Cada `.volume`, `.network`, `.image` y `.build` SHALL existir una
sola vez como recurso con ficha propia: archivo, unidad resuelta,
objeto real resuelto, quién lo usa y discrepancias. En cada tarjeta
cuyos servicios lo referencian SHALL aparecer como referencia. Si lo
usan varias tarjetas SHALL marcarse compartido indicando con cuáles.
Un recurso que nadie usa SHALL seguir visible en la lista de
recursos.

#### Scenario: Recurso compartido entre dos tarjetas

- **WHEN** servicios de dos tarjetas referencian la misma red
  declarada
- **THEN** la red SHALL aparecer una vez como recurso, referenciada
  desde ambas tarjetas y marcada compartida con las dos

#### Scenario: Recurso sin uso

- **WHEN** un `.volume` descubierto no es referenciado por ningún
  servicio
- **THEN** SHALL aparecer en recursos sin uso, sin desaparecer

### Requirement: Externos sin Quadlet

Todo objeto de Podman que ningún archivo descubierto reclama SHALL
aparecer como externo, marcado sin Quadlet, clasificado por tipo y
sin acciones de ciclo de vida. No SHALL adoptarse automáticamente ni
generársele un Quadlet.

#### Scenario: Contenedor lanzado a mano

- **WHEN** el inventario trae un contenedor que ningún archivo
  reclama
- **THEN** SHALL aparecer en externos sin acciones

### Requirement: Tres verdades y nombres resueltos

Cada servicio y recurso SHALL enseñar las tres capas: archivo
descubierto, unidad systemd resuelta y objeto Podman resuelto. La
unidad esperada SHALL salir del sufijo del tipo o de `ServiceName=`;
el nombre real, de `ContainerName=`, `VolumeName=` o `NetworkName=`
o del nombre por defecto `systemd-<stem>`. Archivo, unidad y objeto
real pueden tener tres nombres distintos y la ficha SHALL enseñarlos.

#### Scenario: Nombres personalizados

- **WHEN** un archivo declara `ContainerName=`, `VolumeName=`,
  `NetworkName=` o `ServiceName=`
- **THEN** el modelo SHALL enlazar archivo, unidad y objeto real por
  esos nombres

### Requirement: Referencias resueltas

Una referencia por archivo SHALL enlazar con la ficha del recurso
nombrado. Una referencia por nombre crudo que coincide con el nombre
real de un recurso declarado SHALL enlazar con su ficha, marcada por
nombre, con discrepancia por la dependencia systemd que no crea. Una
referencia que solo coincide con un objeto externo SHALL marcarse
externa. `Pod=` SHALL enseñarse como referencia no soportada. Una
referencia a archivo del sistema SHALL enseñarse como tal, con marca
de no accesible cuando la ruta queda fuera del directorio montado
conocido. Una referencia ambigua SHALL marcarse en conflicto sin
elegir candidato en silencio.

#### Scenario: Referencia por nombre crudo

- **WHEN** un servicio declara `Network=app` y el nombre real de
  `app.network` es `app`
- **THEN** la referencia SHALL enlazar con la ficha de la red,
  marcada por nombre y con su discrepancia

#### Scenario: Referencia a pod

- **WHEN** un servicio declara `Pod=app.pod`
- **THEN** la referencia SHALL aparecer como no soportada

### Requirement: Discrepancias visibles y explicadas

El modelo SHALL marcar, con explicación en lenguaje llano y acción
posible si existe: pendiente de daemon-reload, unidad fallida con
contenedor vivo, unidad activa con contenedor ausente, recurso
declarado no creado, referencia por nombre sin dependencia,
referencia no soportada, referencia rota, referencia no accesible
desde podpot, `LogDriver` no journald y conflicto de nombre real.
Dos archivos que reclaman la misma unidad o el mismo nombre real del
mismo tipo SHALL quedar en conflicto y bloqueados en el modelo. Las
marcas de fases posteriores NO SHALL emitirse todavía.

#### Scenario: Unidad fallida con contenedor vivo

- **WHEN** systemd dice que la unidad falló y Podman dice que el
  contenedor corre
- **THEN** la ficha SHALL enseñar ambas capas y la discrepancia

#### Scenario: Recurso declarado no creado

- **WHEN** un recurso declarado no existe en el inventario de Podman
- **THEN** SHALL marcarse como no creado

#### Scenario: Conflicto de nombre real

- **WHEN** dos archivos reclaman el mismo nombre real
- **THEN** ambos SHALL enseñarse en conflicto y bloqueados

### Requirement: Capas degradables

Cada capa —archivos, systemd y Podman— SHALL declarar su salud en la
instantánea. Sin bus de systemd o sin socket de Podman, el modelo
SHALL servirse con la capa marcada como no disponible y sin inventar
estados, externos ni ausencias; NO SHALL contestarse un 500 por una
capa caída. Sin directorio de Quadlets, la capa de archivos SHALL
enseñar el error visible con el modelo vacío.

#### Scenario: Sin socket de Podman

- **WHEN** el inventario de Podman no responde
- **THEN** la instantánea SHALL servirse con la capa Podman marcada
  y sin dar recursos por no creados

#### Scenario: Sin bus de systemd

- **WHEN** la lectura de unidades falla
- **THEN** la instantánea SHALL servirse con la capa systemd marcada
  y sin dar unidades por no cargadas

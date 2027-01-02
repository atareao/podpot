# descubrimiento Specification

## Purpose
El descubrimiento de Quadlets en la raíz configurada y el parseo
conservador que construye la capa de intención del modelo, con errores
visibles por archivo y sin segunda verdad frente al generador.

## Requirements

### Requirement: Descubrimiento en la raíz

Podpot SHALL descubrir las Quadlets escaneando solo el primer nivel de
la raíz resuelta por la configuración (`PODPOT_QUADLET_DIR` si está
definida, o `$HOME/.config/containers/systemd`), sin recursión en
subdirectorios, sin drop-ins y sin leer otras rutas oficiales. Los
tipos gobernados SHALL ser `.container`, `.volume`, `.network`,
`.image` y `.build`. Los archivos `.pod`, `.kube` y `.artifact`
presentes en la raíz SHALL enseñarse como no soportados, sin acciones.
Las plantillas e instancias (nombre con `@`) SHALL quedar excluidas
del gobierno y anotadas como excluidas. El resto de archivos SHALL
ignorarse.

#### Scenario: Raíz con los cinco tipos

- **WHEN** la raíz contiene un archivo de cada tipo soportado
- **THEN** el descubrimiento SHALL devolver los cinco como archivos
  gobernados, en orden determinista y con su huella

#### Scenario: Subdirectorio y drop-in no se leen

- **WHEN** la raíz contiene un subdirectorio con Quadlets dentro y un
  directorio de drop-ins
- **THEN** ninguno de esos archivos SHALL aparecer en el
  descubrimiento

#### Scenario: Tipos excluidos visibles

- **WHEN** la raíz contiene archivos `.pod`, `.kube` y `.artifact`
- **THEN** SHALL aparecer como no soportados con su motivo, sin
  gobernarse como soportados

#### Scenario: Plantilla e instancia excluidas

- **WHEN** la raíz contiene `foo@.container` y `foo@bar.container`
- **THEN** SHALL anotarse como excluidas y no como servicios

#### Scenario: Directorio por defecto ausente

- **WHEN** `PODPOT_QUADLET_DIR` no está definida y el directorio por
  defecto no existe
- **THEN** el proceso SHALL arrancar con descubrimiento vacío y error
  visible de directorio ausente

### Requirement: Parseo conservador sin segunda verdad

El parseo SHALL leer las claves que el modelo necesita: etiqueta
`podpot.stack`, imagen, nombres personalizados, referencias
declaradas, `AutoUpdate=`, `LogDriver=` y dependencias de `[Unit]`.
Una clave desconocida NO SHALL ser error: la juzga el generador del
servidor. El contenido no modelado SHALL conservarse intacto en disco
y NO SHALL reescribirse al descubrir. Las claves repetidas SHALL
acumularse donde Quadlet las admite repetidas y, donde no, SHALL ganar
la última, como hace systemd.

`PodmanArgs=` en un `.container` SHALL juzgarse solo para
el juicio de limpieza, contra la lista cerrada de
permitidos sin referencia a objetos ni rutas: el parseo
NO SHALL convertirse en segunda verdad de `podman run`
ni rechazar el archivo por un argumento fuera de la
lista, que solo bloquea la limpieza dicho.

#### Scenario: Clave desconocida tolerada

- **WHEN** un `.container` lleva una clave que podpot no conoce junto a
  su sección principal
- **THEN** el archivo SHALL parsearse sin error y la clave SHALL
  quedar sin interpretar

#### Scenario: Etiqueta solo en contenedor y con la clave exacta

- **WHEN** `Label=podpot.stack=atareao` aparece en `[Container]`
- **THEN** la etiqueta de tarjeta SHALL ser `atareao`
- **AND** la misma etiqueta en otra sección, con otra clave o en un
  recurso NO SHALL agrupar nada

#### Scenario: Descubrir no modifica archivos

- **WHEN** se escanea una raíz con archivos válidos e inválidos
- **THEN** ningún archivo SHALL cambiar de contenido, tamaño ni fecha
  por el escaneo

#### Scenario: PodmanArgs fuera de la lista no invalida

- **WHEN** un `.container` declara un `PodmanArgs=` con
  un argumento fuera de la lista cerrada de limpieza
- **THEN** el archivo SHALL parsearse sin error y solo
  la limpieza SHALL bloquear nombrando el argumento

### Requirement: Errores visibles por archivo

Un archivo ilegible, no UTF-8, con la gramática INI rota, sin la
sección principal de su tipo, con la etiqueta repetida con valores
distintos o con nombre de archivo inválido SHALL aparecer en el
descubrimiento con su error y sin datos inventados. Ningún archivo con
nombre de Quadlet SHALL desaparecer en silencio.

#### Scenario: Inválido de cada clase

- **WHEN** la raíz contiene un archivo de cada clase de error
- **THEN** cada uno SHALL aparecer con su error concreto y sin datos
  derivados de lo que no se pudo leer

#### Scenario: Entrada que no es archivo regular

- **WHEN** una entrada con nombre de Quadlet es un directorio o un
  enlace a directorio
- **THEN** SHALL anotarse como error de descubrimiento y su contenido
  NO SHALL leerse

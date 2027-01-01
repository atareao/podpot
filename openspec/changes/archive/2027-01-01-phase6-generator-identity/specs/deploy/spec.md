# deploy Specification

## ADDED Requirements

### Requirement: Generador del anfitrión gobernado

El generador que valida SHALL ser el del anfitrión montado
en solo lectura en su misma ruta, nunca uno empaquetado en
la imagen. Sin `PODPOT_QUADLET_GENERATOR` SHALL probarse
las rutas conocidas por distribución y decirse cuál
responde en el volcado de arranque y en el panel; con la
variable declarada SHALL mandar ella sin caer a otra en
silencio. Al arrancar SHALL pedirse su versión sin efectos
y enseñarse junto a la de Podman leída por el socket, con
aviso si difieren en mayor o menor y desconocida dicha si
no se puede leer, sin inventar compatibilidad. Sin
generador alcanzable o con el montado sin correr dentro
por librerías, guardar Quadlets SHALL bloquearse con el
error y el montaje exacto que falta.

#### Scenario: Generador detectado con versión

- **WHEN** el generador montado responde en una ruta
  conocida y da su versión
- **THEN** el arranque y el panel SHALL decir qué ruta
  valida y con qué versión, junto a la de Podman

#### Scenario: Versiones que difieren

- **WHEN** la versión del generador y la del servidor
  difieren en mayor o menor
- **THEN** SHALL enseñarse el aviso de que el juez puede
  validar claves que la recarga real salta, o rechazar
  las que conoce

#### Scenario: Generador que no corre dentro

- **WHEN** el binario montado no se puede ejecutar dentro
  del contenedor por librerías distintas
- **THEN** el editor SHALL quedar en solo lectura con el
  error y el montaje exacto, sin guardar a ciegas

### Requirement: SELinux diagnosticado sin reetiquetar por defecto

El ejemplo NO SHALL llevar reetiquetado SELinux por
defecto y ninguna guía SHALL recomendar desactivar
SELinux ni ponerlo permisivo como paso de instalación. El
panel SHALL enseñar el modo leído de
`/sys/fs/selinux/enforce` —enforcing, permissive, no
presente o desconocido— con el diagnóstico: síntoma que
parece permiso corriente, denegación en el journal de
auditoría y salidas en orden sin reetiquetar HOME entero.
Lo no probado por distribución SHALL decirse como tal.

#### Scenario: SELinux en enforcing

- **WHEN** `/sys/fs/selinux/enforce` dice enforcing
- **THEN** la zona de despliegue SHALL decirlo con el
  diagnóstico y las salidas, sin prometer que no haya
  denegaciones

### Requirement: Identidad propia automática que falla hacia proteger

La propia SHALL reconocerse también sin declaración:
identificador del contenedor propio cruzado con el
inventario de Podman y su etiqueta de unidad, y Quadlet
resuelto contra los archivos descubiertos. Lo declarado
SHALL seguir mandando si está y el panel SHALL decir cuál
manda. Si declaración y detección se contradicen o la
detección es ambigua, SHALL protegerse la unión de
candidatas y enseñarse el conflicto. Sin señal, la propia
SHALL decirse no identificada sin adivinar por nombre.

#### Scenario: Solo detectada

- **WHEN** no hay declaración y el contenedor propio casa
  con una unidad y un archivo descubierto
- **THEN** esa tarjeta SHALL protegerse como la propia y
  decirse detectada

#### Scenario: Contradicción

- **WHEN** la declarada y la detectada nombran unidades
  distintas
- **THEN** SHALL protegerse la unión y enseñarse el
  conflicto, sin elegir en silencio

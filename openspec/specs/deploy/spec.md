# deploy Specification

## Purpose
El empaquetado de podpot como contenedor rootless capaz de hablar con el systemd y el Podman del host.

## Requirements

### Requirement: Imagen autocontenida

La imagen SHALL incluir todas las dependencias en tiempo de construcción —incluida la herramienta de journal que lee los logs— y correr como un usuario no-root cuyo uid coincida con el del host; NUNCA SHALL instalar paquetes en tiempo de ejecución.

#### Scenario: Arranque de la imagen

- **WHEN** el contenedor arranca con los montajes de producción
- **THEN** el proceso SHALL iniciarse sin instalar nada y `GET /api/v1/health` SHALL responder `200`

#### Scenario: Herramienta de journal en la imagen

- **WHEN** la imagen se construye
- **THEN** SHALL traer `journalctl` de la distribución base sin montar el binario del anfitrión

### Requirement: Montajes del host

El despliegue de referencia SHALL montar HOME completo
en escritura en la misma ruta dentro y fuera, el
directorio de ejecución del usuario —bus de systemd y
socket de Podman— en la misma ruta, y SHALL usar
`--userns=keep-id` (uid coincidente), sin el cual el bus
no responde, sin modo privilegiado y sin red del
anfitrión. El ejemplo SHALL ofrecer comentados los
montajes en solo lectura de los directorios de journal,
del generador Quadlet del anfitrión por distribución y
de la zona horaria, en la misma ruta; sin ellos, logs,
editor de Quadlets y hora de la comprobación periódica
SHALL degradar dichos con el montaje exacto que falta,
sin volver a otra fuente ni fingir capacidad. El
ejemplo NO SHALL llevar opción de reetiquetado SELinux
por defecto ni montajes mínimos de directorios de
dentro de HOME, porque HOME completo ya los trae. Una
referencia fuera de HOME SHALL enseñarse no accesible
con el montaje exacto que falta, para añadirlo a mano
en el Quadlet de podpot.

#### Scenario: Bus accesible

- **WHEN** el contenedor corre con `--userns=keep-id` y el bus de usuario montado
- **THEN** el cliente D-Bus SHALL poder consultar el manager de usuario

#### Scenario: Bus ausente

- **WHEN** el contenedor corre sin el bus de usuario montado
- **THEN** la aplicación SHALL informar de forma explícita de que no puede alcanzar systemd, en vez de fallar de forma opaca

#### Scenario: Journal sin montar

- **WHEN** el contenedor corre sin los directorios de journal montados
- **THEN** los logs SHALL enseñarse degradados con el montaje exacto que falta, sin volver a otra fuente

#### Scenario: HOME sin montar

- **WHEN** el contenedor corre sin HOME completo montado
- **THEN** ajustes, estado y hora del temporizador
  SHALL degradar a solo lectura enseñando el montaje
  de HOME que falta, sin fabricar una casa efímera

#### Scenario: Referencia fuera de HOME

- **WHEN** un Quadlet referencia una ruta fuera de HOME
  que no está montada
- **THEN** la referencia SHALL enseñarse no accesible
  con el montaje exacto que falta

### Requirement: Panel incorporado

La imagen SHALL incorporar el build del panel y servirlo desde el propio backend (un único contenedor autocontenido), sin depender de un servidor web externo.

#### Scenario: Panel servido por el contenedor

- **WHEN** el contenedor arranca con los montajes de producción
- **THEN** `GET /` SHALL devolver el panel y `GET /api/v1/health` SHALL responder `200`

### Requirement: Línea base de publicación

El repositorio SHALL publicar su licencia en un archivo `LICENSE` MIT con
titular y año, y los manifiestos de backend y frontend SHALL declarar la
misma licencia. Las versiones de `backend/Cargo.toml`, `backend/Cargo.lock`,
`frontend/package.json` y `.vampus.yml` SHALL coincidir, y el bump de release
SHALL actualizarlas todas.

#### Scenario: Versiones desalineadas

- **WHEN** una de las versiones difiere de las demás
- **THEN** la comprobación de publicación SHALL fallar antes de fusionar o de
  etiquetar una release

#### Scenario: Licencia ausente

- **WHEN** falta `LICENSE` o un manifiesto no declara MIT
- **THEN** la comprobación de publicación SHALL fallar

### Requirement: Sin ejemplos de despliegue inseguros

El repositorio NO SHALL incluir ejemplos de despliegue que expongan el panel
fuera de loopback sin autenticación. La única vía documentada de despliegue
SHALL ser el ejemplo Quadlet propio con OIDC completo; compose NO SHALL
presentarse como vía vigente ni soportada.

#### Scenario: Ejemplo inseguro reintroducido

- **WHEN** reaparece `compose.yaml` o un directorio literal `$HOME` en el
  árbol
- **THEN** la comprobación de publicación SHALL fallar

### Requirement: Guardas de release

El workflow de release SHALL comprobar la coherencia de versión y licencia
antes de bumpear, SHALL comprobar que el tag destino no existe antes de
etiquetar y, mientras la versión mayor sea 0, SHALL subir minor ante un
cambio rompiente en vez de saltar a 1.0.0.

#### Scenario: Tag destino ya existente

- **WHEN** la versión destino ya existe como tag local o remoto
- **THEN** el workflow SHALL fallar antes de crear el tag o publicar

#### Scenario: Cambio rompiente en 0.x

- **WHEN** los commits desde el último tag declaran un cambio rompiente y la
  versión actual es 0.x
- **THEN** el bump SHALL ser minor, no major

### Requirement: Sin base de datos ni volumen de estado

La imagen y el despliegue NO SHALL llevar base de datos, migraciones, directorio de datos ni volumen de estado. Podpot SHALL arrancar sin `DATABASE_URL`; si la variable sigue definida, el arranque SHALL fallar nombrándola sin publicar su valor.

#### Scenario: Imagen sin persistencia

- **WHEN** se inspeccionan la imagen y las recetas de despliegue
- **THEN** NO SHALL aparecer `DATABASE_URL`, migraciones, directorio de datos ni volumen de estado

#### Scenario: Despliegue viejo con la variable

- **WHEN** un despliegue anterior conserva `DATABASE_URL`
- **THEN** el nuevo binario NO SHALL arrancar hasta retirarla, y el error SHALL nombrarla

### Requirement: Exposición segura por configuración

Un despliegue que escuche fuera de loopback —incluido el `0.0.0.0:8080` de dentro del contenedor, aunque el puerto se publique solo en `127.0.0.1` del anfitrión— SHALL declarar OIDC completo, lista permitida, hosts permitidos, redirect HTTPS y los secretos montados como archivos. El proceso NO SHALL aceptar una variable de confianza que declare segura la publicación ni secretos por entorno fuera de loopback: si la cerradura está incompleta, el contenedor NO SHALL arrancar.

#### Scenario: Contenedor sin cerradura completa

- **WHEN** el contenedor escucha en `0.0.0.0:8080` sin OIDC completo, lista permitida, hosts o secretos por archivo
- **THEN** el proceso SHALL fallar al arrancar nombrando la variable que falta, sin abrir el listener

#### Scenario: Publicación en loopback no apaga la cerradura

- **WHEN** el puerto se publica solo en `127.0.0.1` del anfitrión pero el proceso escucha en `0.0.0.0:8080`
- **THEN** la cerradura completa SHALL seguir exigiéndose igual

### Requirement: Ejemplo Quadlet como única vía documentada

El repositorio SHALL incluir `examples/podpot.container`
como despliegue especificado completo: imagen publicada,
`UserNS=keep-id`, puerto publicado solo en loopback por
defecto, escucha fuera de loopback dentro del contenedor
con OIDC completo, lista permitida, hosts permitidos y
secretos montados como archivos, HOME completo en
escritura y directorio de ejecución montados en la misma
ruta dentro y fuera, journal, generador y zona horaria
comentados en solo lectura, e identidad propia
declarada. Cada montaje SHALL ir explicado con su porqué
y su riesgo, incluido que HOME en escritura más el
socket equivale en la práctica a actuar como el usuario
rootless y que la frontera real es ese usuario más OIDC.
El ejemplo NO SHALL llevar secretos en claro, modo
privilegiado, red del anfitrión, reetiquetado SELinux por
defecto ni montajes mínimos de directorios de dentro de
HOME.

#### Scenario: Ejemplo degradado

- **WHEN** el ejemplo pierde OIDC, lista permitida, hosts, secretos por
  archivo, `keep-id`, identidad propia o HOME completo,
  o gana un secreto en claro, privilegiado, red del
  anfitrión o un montaje mínimo de dentro de HOME
- **THEN** la comprobación de publicación SHALL fallar antes de fusionar

#### Scenario: Publicación en loopback con cerradura

- **WHEN** el operador copia el ejemplo tal cual y solo sustituye los
  valores de ejemplo por los de su proveedor
- **THEN** el panel SHALL exigir login OIDC aunque el puerto se publique
  solo en `127.0.0.1`, porque dentro del contenedor escucha en `0.0.0.0`

### Requirement: Guía de migración de la fase 0

La documentación SHALL incluir la migración desde compose, SQLite y OIDC
opcional: parar el despliegue viejo, retirar `DATABASE_URL` sin borrar el
volumen en automático, crear secretos de Podman sin escribirlos en el
Quadlet, registrar el redirect HTTPS exacto, rellenar lista permitida y
hosts, preservar Host tras proxy inverso, esperar nuevo login y cabecera
CSRF en clientes API.

#### Scenario: Despliegue viejo actualizado sin migrar

- **WHEN** un despliegue anterior conserva `DATABASE_URL`, secretos por
  entorno fuera de loopback u OIDC sin lista permitida
- **THEN** el proceso NO SHALL arrancar y la guía SHALL dar la receta
  completa para corregirlo

### Requirement: Método de ligereza publicado

La documentación SHALL definir el método de medición de ligereza con sus
condiciones —commit, digest y tamaño de imagen, versión de Podman,
máquina, unidades listadas, navegador y logs abiertos o no, memoria y CPU
en reposo y mirando— y un script repetible que mida un contenedor ya
desplegado sin imprimir secretos ni variables de entorno. La línea base
SHALL medirse en entorno real antes de la primera release posterior a la
fase 0; sin medición NO SHALL publicarse cifra alguna ni presupuesto.

#### Scenario: Release sin línea base

- **WHEN** se prepara la primera release posterior a la fase 0 sin línea
  base medida con condiciones
- **THEN** la release SHALL esperar a la medición en vez de inventar la
  cifra

### Requirement: Estado hecho de la fase 4 guardado

El escaparate SHALL decir consumo, terminal y limpieza
protegida como hechos, con sus guías presentes y
enlazadas desde ambos README, y el plan de la fase 4
archivado y enlazado. Ningún texto del escaparate SHALL
vender esas piezas como no hechas. La puerta de release SHALL
seguir anotada abierta hasta probar el ejemplo en la
máquina de Lorenzo y medir la ligereza allí.

#### Scenario: Consumo, terminal o limpieza vendidos como no hechos

- **WHEN** un README o `AGENTS.md` vende consumo,
  terminal o limpieza como pendiente o no hecho
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Guía o plan archivado ausente o sin enlazar

- **WHEN** falta una guía de la fase 4, falta
  `plans/PLAN-036-ARCHIVED.md` o un README no los enlaza
- **THEN** la comprobación de publicación SHALL fallar


### Requirement: Estado hecho de la fase 5 guardado

El escaparate SHALL decir Ajustes en HOME, política
`AutoUpdate=` gobernada, temporizador nativo gobernado,
comprobación sin descargar, actualización global y
periódica y vuelta atrás manual y automática como
hechos, con sus guías presentes y enlazadas desde ambos
README, y el plan de la fase 5 archivado y enlazado con
la puerta de release anotada abierta. Ningún texto del
escaparate SHALL vender esas piezas ni la fase 5 como
no hechas o en curso, ni la release como autorizada.
La puerta de release SHALL seguir anotada abierta sin
excepción hasta probar el ejemplo en la máquina de
Lorenzo, medir la ligereza allí —también con la
periódica armada, durante una comprobación y con
vigilancia en ventana— y obtener su aprobación expresa.

#### Scenario: Fase 5 vendida como no hecha o en curso

- **WHEN** un README o `AGENTS.md` vende el gobierno del
  auto-update, la comprobación, la vuelta atrás o los
  Ajustes como pendiente, o la fase 5 como en curso
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Guía o plan archivado ausente o sin enlazar

- **WHEN** falta una guía de la fase 5, falta
  `plans/PLAN-037-ARCHIVED.md` o un README no los enlaza
- **THEN** la comprobación de publicación SHALL fallar


### Requirement: Guía de despliegue como puerta

La documentación SHALL incluir `docs/despliegue.md` como
puerta de instalación del despliegue completo:
instalación paso a paso, qué monta cada línea del
ejemplo y por qué, el riesgo de HOME completo más socket
dicho sin suavizar, referencia fuera de HOME con montaje
añadido a mano, qué degrada si falta cada pieza con su
remedio exacto, y SELinux sin reetiquetado por defecto
con qué pasa en Fedora y derivados y qué salida tiene
quien lo necesite, sin recomendar desactivar SELinux. La
guía de migración de la fase 0 SHALL quedar como
histórico enlazado, no como puerta vigente.

#### Scenario: Guía de despliegue ausente o sin enlazar

- **WHEN** falta `docs/despliegue.md` o un README no la
  enlaza
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Despliegue completo vendido como pendiente

- **WHEN** un README o `AGENTS.md` vende el despliegue
  completo con HOME entero como pendiente o no hecho
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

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

### Requirement: Publicación preparada tras la puerta

El registro de la imagen SHALL ser GHCR, con etiquetas
por versión semántica exacta y `latest`, solo amd64 y
actualización manual. Mientras la mayor sea 0, una
ruptura SHALL subir minor y la 1.0 SHALL decidirse
expresamente. El ejemplo SHALL decir fijar versión o
digest en producción sin fingir que ya hay una release
que fijar, y ningún texto SHALL vender la release como
hecha o autorizada antes de cruzar la puerta. El
workflow de release SHALL estar auditado sin ejecutarlo:
qué dispara, qué permisos usa, qué construye y qué
nunca hará solo, con los cambios que pida listados para
la interfaz web. La vuelta atrás de podpot a sí mismo
SHALL estar documentada por versión o digest fijado en
su Quadlet, con aviso de corte, sin mecanismo dentro
del panel para revertirse a sí mismo.

#### Scenario: Release vendida como hecha

- **WHEN** un README, `AGENTS.md` o una guía presenta
  una release como publicada o autorizada, o la
  publicación preparada como pendiente
- **THEN** la comprobación de publicación SHALL fallar

#### Scenario: Workflow auditado con cambios pedidos

- **WHEN** la auditoría pide tocar el workflow de
  release
- **THEN** los cambios SHALL listarse con su arreglo
  exacto para la interfaz web, sin colarse por la app
  sin permiso de workflows ni darse por probados

### Requirement: Estado hecho de la fase 6 guardado

El escaparate SHALL decir las fases 0 a 6 cerradas en
`development` al fusionar el cierre, con el despliegue
completo, el generador gobernado, el diagnóstico
SELinux, la identidad propia automática, la
publicación preparada con botón de versión, el panel
entero bilingüe y las guías vivas bilingües como
hechos, con sus guías presentes y enlazadas desde
ambos README en su idioma, y el plan de la fase 6
archivado y enlazado con la puerta de release anotada
abierta. Ningún texto del escaparate SHALL vender esas
piezas ni la fase 6 como no hechas, en curso o con el
cierre pendiente, ni la release como hecha o
autorizada, ni la puerta como pasada. La puerta de
release SHALL seguir anotada abierta sin excepción
hasta probar el ejemplo completo en la máquina de
Lorenzo, medir la ligereza allí con todas sus
condiciones, rellenar la tabla y obtener su aprobación
expresa antes de `main` o release.

#### Scenario: Fase 6 vendida como pendiente

- **WHEN** un README o `AGENTS.md` vende el despliegue
  completo, el bilingüismo o la fase 6 como pendiente,
  en curso o con el cierre por hacer
- **THEN** la comprobación de publicación SHALL fallar
  antes de fusionar

#### Scenario: Release o puerta vendidas como hechas

- **WHEN** el escaparate presenta una release como
  publicada o autorizada, o la puerta de release como
  pasada o cruzada
- **THEN** la comprobación de publicación SHALL fallar

#### Scenario: Plan archivado ausente o sin enlazar

- **WHEN** falta `plans/PLAN-038-ARCHIVED.md`, un README
  no lo enlaza o el plan archivado no anota la puerta
  de release abierta
- **THEN** la comprobación de publicación SHALL fallar

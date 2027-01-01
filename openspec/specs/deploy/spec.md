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

El despliegue de referencia SHALL montar el bus de usuario, el directorio de quadlets y el socket de Podman, y SHALL usar `--userns=keep-id` (uid coincidente), sin el cual el bus no responde. El ejemplo SHALL ofrecer comentados los montajes en solo lectura de los directorios de journal en la misma ruta, sin adelantar HOME completo; sin ellos los logs SHALL nacer degradados y dichos con el montaje exacto.

#### Scenario: Bus accesible

- **WHEN** el contenedor corre con `--userns=keep-id` y el bus de usuario montado
- **THEN** el cliente D-Bus SHALL poder consultar el manager de usuario

#### Scenario: Bus ausente

- **WHEN** el contenedor corre sin el bus de usuario montado
- **THEN** la aplicación SHALL informar de forma explícita de que no puede alcanzar systemd, en vez de fallar de forma opaca

#### Scenario: Journal sin montar

- **WHEN** el contenedor corre sin los directorios de journal montados
- **THEN** los logs SHALL enseñarse degradados con el montaje exacto que falta, sin volver a otra fuente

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

El repositorio SHALL incluir `examples/podpot.container` como ejemplo
mínimo del producto actual: imagen publicada, `UserNS=keep-id`, puerto
publicado solo en loopback por defecto, escucha fuera de loopback dentro
del contenedor con OIDC completo, lista permitida, hosts permitidos y
secretos montados como archivos, directorio de Quadlets y directorio de
ejecución del usuario montados en la misma ruta dentro y fuera, e
identidad propia declarada. El ejemplo NO SHALL llevar secretos en claro,
modo privilegiado, red del anfitrión ni HOME completo.

#### Scenario: Ejemplo degradado

- **WHEN** el ejemplo pierde OIDC, lista permitida, hosts, secretos por
  archivo, `keep-id` o identidad propia, o gana un secreto en claro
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
no hechas o en curso, ni la fase 6 —despliegue
especificado completo y bilingüismo— como hecha, ni la
release como autorizada. La puerta de release SHALL
seguir anotada abierta sin excepción hasta probar el
ejemplo en la máquina de Lorenzo, medir la ligereza allí
—también con la periódica armada, durante una
comprobación y con vigilancia en ventana— y obtener su
aprobación expresa.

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

#### Scenario: Fase 6 o release vendidas como hechas

- **WHEN** el escaparate presenta el despliegue
  especificado completo, el bilingüismo o una release
  como estado hecho o autorizado
- **THEN** la comprobación de publicación SHALL fallar

### Requirement: Montajes mínimos de ajustes y estado
El Quadlet de ejemplo SHALL llevar montajes mínimos en la misma ruta para configuración y estado de podpot, sin adelantar HOME completo, y sin ellos Ajustes SHALL degradarse a solo lectura diciendo el montaje exacto.

#### Scenario: Ejemplo sin montaje de ajustes
- **WHEN** se arranca sin el montaje de configuración
- **THEN** el panel SHALL funcionar y Ajustes SHALL decir qué montar

### Requirement: Montaje mínimo de drop-ins del temporizador
El ejemplo Quadlet SHALL montar el directorio de drop-ins del temporizador en la misma ruta dentro y fuera, sin HOME completo, y decir que sin ese montaje la hora se enseña en solo lectura con el montaje exacto.

#### Scenario: Ejemplo sin HOME completo
- **WHEN** se lee el ejemplo
- **THEN** SHALL llevar el montaje del directorio de drop-ins y NO SHALL montar HOME entero

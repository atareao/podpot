# deploy Specification

## MODIFIED Requirements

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

### Requirement: Estado hecho de la fase 5 guardado

El escaparate SHALL decir Ajustes en HOME, política
`AutoUpdate=` gobernada, temporizador nativo gobernado,
comprobación sin descargar, actualización global y
periódica y vuelta atrás manual y automática como
hechos, con sus guías presentes y enlazadas desde ambos
README, y el plan de la fase 5 archivado y enlazado con
la puerta de release anotada abierta. Ningún texto del
escaparate SHALL vender esas piezas ni la fase 5 como
no hechas o en curso, ni el bilingüismo o el cierre de
la fase 6 como hechos, ni la release como autorizada.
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

#### Scenario: Bilingüismo, cierre de la fase 6 o release vendidos como hechos

- **WHEN** el escaparate presenta el bilingüismo, el
  cierre de la fase 6 o una release como estado hecho o
  autorizado
- **THEN** la comprobación de publicación SHALL fallar

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: Montajes mínimos de ajustes y estado

**Reason**: HOME completo ya trae configuración y
estado; el requisito de montajes mínimos enseñaba un
despliegue que no es el cerrado.

**Migration**: el degradado sin HOME alcanzable enseña
el montaje de HOME completo que falta, cubierto por el
requisito de montajes del host.

### Requirement: Montaje mínimo de drop-ins del temporizador

**Reason**: HOME completo ya trae el directorio de
drop-ins; el montaje mínimo sobra en el ejemplo.

**Migration**: sin HOME alcanzable la hora se enseña en
solo lectura con el montaje de HOME que falta, cubierto
por el requisito de montajes del host.

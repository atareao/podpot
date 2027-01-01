# config Specification

## Purpose
La configuración de podpot leída del entorno, con sus reglas de arranque y valores por defecto.

## Requirements

### Requirement: Variables del entorno

La configuración SHALL leerse del entorno. Los nombres sin prefijo son `BIND_ADDRESS` y `RUST_LOG`; el resto SHALL llevar prefijo `PODPOT_`. `DATABASE_URL` ya no es una variable de podpot: si sigue definida, el arranque SHALL fallar nombrándola y pidiendo retirarla, sin publicar su valor.

#### Scenario: Valor por defecto del bind

- **WHEN** `BIND_ADDRESS` no está definida
- **THEN** la dirección de escucha SHALL ser `127.0.0.1:8080`

#### Scenario: Bind vacío no cae al defecto

- **WHEN** `BIND_ADDRESS` está definida pero vacía
- **THEN** el arranque SHALL fallar nombrando la variable, sin recurrir al valor por defecto

#### Scenario: Valor malformado

- **WHEN** `BIND_ADDRESS` no es una dirección `host:puerto` válida
- **THEN** el arranque SHALL fallar nombrando la variable

#### Scenario: Variable retirada presente

- **WHEN** `DATABASE_URL` sigue definida en el entorno
- **THEN** el arranque SHALL fallar nombrando `DATABASE_URL` y pidiendo retirarla
- **AND** el valor de la variable NO SHALL aparecer en el error

### Requirement: Requisitos de arranque

Las variables obligatorias SHALL exigirse al arrancar; su ausencia SHALL ser un error que nombra la variable, no un modo degradado. Ninguna base de datos es requisito de arranque: podpot SHALL arrancar sin `DATABASE_URL`, sin directorio de datos y sin volumen de estado.

#### Scenario: Arranque sin base de datos

- **WHEN** `DATABASE_URL` no está definida
- **THEN** la configuración SHALL ser válida y el arranque SHALL seguir sin crear ningún archivo de base

### Requirement: Servicio del panel

La aplicación SHALL servir el panel estático desde el directorio indicado por `PODPOT_STATIC_DIR` cuando esté definido y exista, con reserva a `index.html` para rutas que no son de la API (SPA). Si no está definido, la aplicación SHALL funcionar solo como API.

#### Scenario: Panel en la raíz

- **WHEN** `PODPOT_STATIC_DIR` apunta al build del panel y se pide `/`
- **THEN** SHALL responder con el `index.html` del panel

#### Scenario: Ruta SPA desconocida

- **WHEN** se pide una ruta que no es de la API y no corresponde a un fichero
- **THEN** SHALL responder el `index.html` del panel (reserva SPA), no el `404` de la envoltura

#### Scenario: Sin panel configurado

- **WHEN** `PODPOT_STATIC_DIR` no está definido
- **THEN** la aplicación SHALL servir solo `/api/v1/*` y el arranque SHALL seguir siendo correcto

### Requirement: Directorio de quadlets

La configuración SHALL incluir la clave `PODPOT_QUADLET_DIR`, que indica
la raíz de descubrimiento y el directorio canónico donde se escriben
las quadlets nuevas. Cuando no esté definida, SHALL usar por defecto
`$HOME/.config/containers/systemd`. Definida expresamente, el valor
SHALL validarse como un directorio existente o el arranque SHALL
fallar nombrando la variable. Sin definir y con el directorio por
defecto ausente, el proceso SHALL arrancar con descubrimiento vacío y
error visible de directorio ausente: un usuario sin Quadlets todavía
no es un error de despliegue.

#### Scenario: Valor por defecto

- **WHEN** `PODPOT_QUADLET_DIR` no está definida
- **THEN** la raíz de descubrimiento y destino de escritura SHALL ser
  `$HOME/.config/containers/systemd`

#### Scenario: Valor explícito no es un directorio

- **WHEN** `PODPOT_QUADLET_DIR` apunta a una ruta que no es un
  directorio o que no existe
- **THEN** el arranque SHALL fallar nombrando `PODPOT_QUADLET_DIR`

#### Scenario: Directorio válido

- **WHEN** `PODPOT_QUADLET_DIR` apunta a un directorio existente
- **THEN** la aplicación SHALL usarlo como raíz de descubrimiento y
  destino de escritura de las quadlets nuevas

#### Scenario: Directorio por defecto ausente

- **WHEN** `PODPOT_QUADLET_DIR` no está definida y
  `$HOME/.config/containers/systemd` no existe
- **THEN** la configuración SHALL ser válida y el descubrimiento SHALL
  ser vacío con error visible de directorio ausente

### Requirement: Variables de autenticación

La configuración SHALL reconocer las variables del proveedor OIDC `PODPOT_OIDC_ISSUER_URL`, `PODPOT_OIDC_CLIENT_ID`, `PODPOT_OIDC_CLIENT_SECRET`, `PODPOT_OIDC_CLIENT_SECRET_FILE` y `PODPOT_OIDC_REDIRECT_URL`, la variable del secreto de firma de sesión `PODPOT_SECRET` con su variante `PODPOT_SECRET_FILE`, y las variables de lista permitida `PODPOT_ALLOWED_USERS` y `PODPOT_ALLOWED_GROUPS` y de hosts permitidos `PODPOT_ALLOWED_HOSTS`. El modo `oidc` SHALL exigir emisor, identificador y secreto del cliente —por entorno o por archivo— y una lista permitida no vacía de usuarios o de grupos. El modo `disabled` SHALL existir solo con bind loopback y sin ninguna variable de autenticación, lista, hosts o secreto de sesión definida. Una definición parcial o incoherente SHALL ser un error de arranque que nombra la variable.

#### Scenario: OIDC completo activa el modo oidc

- **WHEN** emisor, identificador, secreto del cliente, secreto de firma y lista permitida están definidos
- **THEN** el modo de autenticación SHALL ser `oidc`

#### Scenario: Ninguna definida en loopback

- **WHEN** ninguna variable de autenticación está definida y el bind es loopback
- **THEN** el modo de autenticación SHALL ser `disabled` y la aplicación SHALL arrancar sin exigir secreto de firma

#### Scenario: Definición parcial

- **WHEN** se define alguna variable del proveedor pero no todas
- **THEN** el arranque SHALL fallar nombrando la variable que falta

#### Scenario: OIDC sin lista permitida

- **WHEN** el proveedor OIDC está completo pero ni `PODPOT_ALLOWED_USERS` ni `PODPOT_ALLOWED_GROUPS` tienen entradas
- **THEN** el arranque SHALL fallar nombrando la lista permitida, también en loopback

#### Scenario: Lista con comodín o entrada vacía

- **WHEN** una lista permitida contiene `*` o una entrada vacía entre comas
- **THEN** el arranque SHALL fallar nombrando la variable de la lista, sin publicar su contenido

#### Scenario: Cerradura a medias sin OIDC

- **WHEN** hay lista permitida, hosts permitidos, redirect o secreto de sesión definidos sin OIDC completo
- **THEN** el arranque SHALL fallar nombrando la incoherencia, sin ignorarla en silencio

#### Scenario: Redirect por defecto en loopback

- **WHEN** `PODPOT_OIDC_REDIRECT_URL` no está definida, el modo es `oidc` y el bind es loopback
- **THEN** SHALL usarse un valor por defecto coherente con el bind local

#### Scenario: Falta el secreto en modo OIDC

- **WHEN** el modo es `oidc` y no hay secreto de firma por entorno ni por archivo
- **THEN** el arranque SHALL fallar nombrando la variable del secreto

### Requirement: Socket de Podman

La configuración SHALL reconocer `PODPOT_PODMAN_SOCKET`, que indica la ruta del socket de la API de Podman para el inventario y el borrado de objetos. Cuando no esté definida SHALL usar por defecto el socket rootless del usuario (`$XDG_RUNTIME_DIR/podman/podman.sock`).

#### Scenario: Valor por defecto

- **WHEN** `PODPOT_PODMAN_SOCKET` no está definida
- **THEN** la ruta del socket SHALL ser `$XDG_RUNTIME_DIR/podman/podman.sock`

#### Scenario: Valor explícito

- **WHEN** `PODPOT_PODMAN_SOCKET` apunta a un socket
- **THEN** la aplicación SHALL usarlo para la API de Podman

### Requirement: Cerradura de exposición

Loopback seguro SHALL ser solo `127.0.0.0/8` y `::1`; `0.0.0.0`, `::`, una IP de LAN y una IP de VPN SHALL contar como fuera de loopback. Fuera de loopback el arranque SHALL exigir OIDC completo, lista permitida no vacía, `PODPOT_ALLOWED_HOSTS` no vacío, `PODPOT_OIDC_REDIRECT_URL` HTTPS con host permitido y los dos secretos leídos de archivo (`PODPOT_OIDC_CLIENT_SECRET_FILE` y `PODPOT_SECRET_FILE`). Los secretos por entorno SHALL rechazarse fuera de loopback, y una variable de secreto y su variante `_FILE` definidas a la vez SHALL ser error. Issuer y redirect SHALL ser URL absolutas sin credenciales ni fragmento; el issuer SHALL ser HTTPS salvo host loopback de prueba, y el redirect SHALL ser HTTPS salvo HTTP con host loopback y bind loopback. Los hosts permitidos SHALL ser `host` o `host:puerto` sin esquema, ruta, credenciales ni comodines. Un archivo de secreto SHALL existir, ser regular, no estar vacío y tener como máximo 16 KiB; el secreto de sesión SHALL conservar el mínimo de 32 bytes tras recortar el blanco final. Ningún error ni el volcado de arranque SHALL publicar valores de secreto ni la lista completa de usuarios o grupos.

#### Scenario: Fuera de loopback sin OIDC

- **WHEN** el bind es `0.0.0.0`, `::` o una IP que no es loopback y no hay OIDC completo
- **THEN** el arranque SHALL fallar antes de abrir el listener, nombrando lo que falta

#### Scenario: Loopback sin OIDC

- **WHEN** el bind es `127.0.0.2` o `::1` y no hay variables de autenticación
- **THEN** la configuración SHALL ser válida en modo `disabled`

#### Scenario: Fuera de loopback con la cerradura completa

- **WHEN** el bind no es loopback y hay OIDC completo con lista permitida, hosts permitidos, redirect HTTPS permitido y secretos por archivo
- **THEN** la configuración SHALL ser válida en modo `oidc`

#### Scenario: Secreto por entorno fuera de loopback

- **WHEN** el bind no es loopback y un secreto viene por entorno en vez de por archivo
- **THEN** el arranque SHALL fallar nombrando la variable del secreto

#### Scenario: Secreto y su archivo a la vez

- **WHEN** una variable de secreto y su variante `_FILE` están definidas a la vez
- **THEN** el arranque SHALL fallar nombrando el conflicto

#### Scenario: Archivo de secreto inválido

- **WHEN** un archivo de secreto no existe, no es regular, está vacío o supera 16 KiB
- **THEN** el arranque SHALL fallar nombrando la variable `_FILE`, sin publicar ruta ni contenido

#### Scenario: Redirect inseguro o no permitido

- **WHEN** fuera de loopback el redirect es HTTP o su host no está en `PODPOT_ALLOWED_HOSTS`
- **THEN** el arranque SHALL fallar nombrando `PODPOT_OIDC_REDIRECT_URL`

#### Scenario: Host permitido malformado

- **WHEN** `PODPOT_ALLOWED_HOSTS` contiene esquema, ruta, credenciales, comodín o puerto inválido
- **THEN** el arranque SHALL fallar nombrando `PODPOT_ALLOWED_HOSTS`

### Requirement: Hosts permitidos en la capa HTTP

Los hosts de `PODPOT_ALLOWED_HOSTS` SHALL gobernar también la capa HTTP: una petición cuyo `Host` no esté en la lista ni sea loopback SHALL rechazarse con `403` y código `host_not_allowed`, y un `Origin` de mutación o SSE fuera de la lista SHALL rechazarse con `403` y código `origin_not_allowed`. En loopback sin hosts configurados SHALL aceptarse `127.0.0.1`, `localhost` y `[::1]` con el puerto de escucha o sin puerto. HSTS SHALL enviarse solo cuando el redirect OIDC configurado sea HTTPS. Un proxy inverso SHALL preservar el `Host` público y ese host SHALL estar declarado en `PODPOT_ALLOWED_HOSTS`.

#### Scenario: Host público declarado

- **WHEN** el panel se sirve tras un proxy que preserva el `Host` y ese host está en `PODPOT_ALLOWED_HOSTS`
- **THEN** las peticiones SHALL atenderse con normalidad

#### Scenario: HSTS según redirect

- **WHEN** el redirect OIDC configurado es HTTPS
- **THEN** las respuestas SHALL llevar HSTS; con redirect HTTP loopback o sin OIDC, NO SHALL llevarlo

### Requirement: Generador Quadlet y directorio de copias

La configuración SHALL leer `PODPOT_QUADLET_GENERATOR` como ruta
absoluta declarada del binario generador y `PODPOT_BACKUP_DIR` como
ruta absoluta declarada del directorio de copias previas. Una
variable definida vacía o con ruta relativa SHALL ser error de
arranque que nombra la variable sin publicar su valor. Sin
`PODPOT_QUADLET_GENERATOR`, la implementación real SHALL buscar las
rutas conocidas del generador de usuario y declarar el generador no
alcanzable si ninguna existe, sin impedir arrancar. Una ruta
declarada que no existe SHALL ser generador no alcanzable, no error
de arranque. Sin `PODPOT_BACKUP_DIR`, el directorio SHALL ser
`$XDG_STATE_HOME/podpot/backups` o
`~/.local/state/podpot/backups`; sin ninguno de los tres SHALL
quedar sin resolver y guardar se bloqueará con motivo, sin impedir
arrancar. Un directorio de copias dentro de la raíz descubierta
SHALL ser error de arranque. El volcado de arranque SHALL publicar
el generador declarado o su búsqueda y el directorio de copias o su
ausencia, sin secretos.

#### Scenario: Generador declarado

- **WHEN** `PODPOT_QUADLET_GENERATOR` declara una ruta absoluta
- **THEN** esa SHALL ser la ruta que valida, exista o no todavía

#### Scenario: Generador sin declarar

- **WHEN** no se declara el generador
- **THEN** se SHALL buscar en las rutas conocidas y declararse no
  alcanzable si ninguna existe, sin impedir arrancar

#### Scenario: Copias por defecto

- **WHEN** no se declara `PODPOT_BACKUP_DIR`
- **THEN** el directorio SHALL colgar del estado del usuario, fuera
  de la raíz descubierta

#### Scenario: Copias dentro de la raíz

- **WHEN** `PODPOT_BACKUP_DIR` apunta dentro del directorio de
  Quadlets
- **THEN** el arranque SHALL fallar nombrando la variable

### Requirement: Journal de logs

La configuración SHALL reconocer `PODPOT_JOURNALCTL` con la ruta absoluta del binario que lee journald y `PODPOT_JOURNAL_DIRS` con directorios absolutos de journal separados por dos puntos. Sin declarar SHALL usarse el `journalctl` del `PATH` y los directorios conocidos `/run/log/journal` y `/var/log/journal`. Declarada vacía, relativa o con entrada vacía SHALL ser error de arranque que nombra la variable sin publicar su valor. Sin binario o sin directorio existente el proceso SHALL arrancar igual y los logs SHALL nacer degradados y dichos.

#### Scenario: Valores por defecto

- **WHEN** ninguna de las dos variables está definida
- **THEN** SHALL usarse el `journalctl` del `PATH` y los directorios conocidos que existan

#### Scenario: Valor relativo

- **WHEN** `PODPOT_JOURNALCTL` o una entrada de `PODPOT_JOURNAL_DIRS` es relativa o vacía
- **THEN** el arranque SHALL fallar nombrando la variable sin publicar su valor

#### Scenario: Sin journal alcanzable

- **WHEN** ningún directorio configurado existe
- **THEN** el proceso SHALL arrancar y el flujo de logs SHALL nacer degradado y dicho

### Requirement: URL del webhook de fallos

La configuración SHALL aceptar `PODPOT_WEBHOOK_URL` como
variable opcional semilla heredada del webhook: si
Ajustes declara URL o apagado expreso, eso manda y la
variable queda tapada diciéndolo; si Ajustes no dice
nada y la variable existe, se usa enseñando su origen
heredado. Su ausencia, sin nada en Ajustes, SHALL apagar
el webhook. Definida vacía o con un valor que no sea una
URL `http` o `https` con host, el arranque SHALL fallar
nombrando la variable sin publicar su valor. El volcado
de arranque SHALL decir solo si el webhook está
activado, nunca la URL.

#### Scenario: Sin variable, webhook apagado

- **WHEN** `PODPOT_WEBHOOK_URL` no está definida
- **THEN** la configuración SHALL ser válida y el webhook
  SHALL quedar apagado

#### Scenario: URL inválida no arranca

- **WHEN** `PODPOT_WEBHOOK_URL` lleva un valor que no es
  una URL `http` o `https` con host
- **THEN** el arranque SHALL fallar nombrando la variable
- **AND** el valor NO SHALL aparecer en el error

#### Scenario: La URL no sale en el volcado

- **WHEN** el webhook está activado y se vuelca la
  configuración efectiva al arrancar
- **THEN** SHALL decir que está activado sin publicar la
  URL

### Requirement: Rutas de ajustes y estado al arrancar
La configuración SHALL resolver al arrancar las rutas de ajustes y estado desde XDG absoluto o HOME absoluto, ignorando XDG relativo y diciéndolo, sin impedir arrancar cuando no se resuelven. `PODPOT_WEBHOOK_URL` SHALL seguir validándose como semilla heredada sin publicar su valor.

#### Scenario: XDG relativo
- **WHEN** `XDG_CONFIG_HOME` es relativo
- **THEN** SHALL ignorarse, SHALL caerse al defecto de HOME si existe y el aviso SHALL enseñarse

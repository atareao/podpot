## MODIFIED Requirements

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

## ADDED Requirements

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

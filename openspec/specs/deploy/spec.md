# deploy Specification

## Purpose
El empaquetado de podpot como contenedor rootless capaz de hablar con el systemd y el Podman del host.

## Requirements

### Requirement: Imagen autocontenida

La imagen SHALL incluir todas las dependencias en tiempo de construcción y correr como un usuario no-root cuyo uid coincida con el del host; NUNCA SHALL instalar paquetes en tiempo de ejecución.

#### Scenario: Arranque de la imagen

- **WHEN** el contenedor arranca con los montajes de producción
- **THEN** el proceso SHALL iniciarse sin instalar nada y `GET /api/v1/health` SHALL responder `200`

### Requirement: Montajes del host

El despliegue de referencia SHALL montar el bus de usuario, el directorio de quadlets y el socket de Podman, y SHALL usar `--userns=keep-id` (uid coincidente), sin el cual el bus no responde.

#### Scenario: Bus accesible

- **WHEN** el contenedor corre con `--userns=keep-id` y el bus de usuario montado
- **THEN** el cliente D-Bus SHALL poder consultar el manager de usuario

#### Scenario: Bus ausente

- **WHEN** el contenedor corre sin el bus de usuario montado
- **THEN** la aplicación SHALL informar de forma explícita de que no puede alcanzar systemd, en vez de fallar de forma opaca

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
fuera de loopback sin autenticación. Mientras no exista el ejemplo Quadlet con
OIDC, la documentación SHALL decir que no hay vía de despliegue soportada y
que el desarrollo local en loopback es la vía segura.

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

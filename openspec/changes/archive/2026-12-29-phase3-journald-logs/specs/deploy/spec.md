## MODIFIED Requirements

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

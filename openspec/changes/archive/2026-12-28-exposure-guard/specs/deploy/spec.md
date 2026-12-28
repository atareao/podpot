## ADDED Requirements

### Requirement: Exposición segura por configuración

Un despliegue que escuche fuera de loopback —incluido el `0.0.0.0:8080` de dentro del contenedor, aunque el puerto se publique solo en `127.0.0.1` del anfitrión— SHALL declarar OIDC completo, lista permitida, hosts permitidos, redirect HTTPS y los secretos montados como archivos. El proceso NO SHALL aceptar una variable de confianza que declare segura la publicación ni secretos por entorno fuera de loopback: si la cerradura está incompleta, el contenedor NO SHALL arrancar.

#### Scenario: Contenedor sin cerradura completa

- **WHEN** el contenedor escucha en `0.0.0.0:8080` sin OIDC completo, lista permitida, hosts o secretos por archivo
- **THEN** el proceso SHALL fallar al arrancar nombrando la variable que falta, sin abrir el listener

#### Scenario: Publicación en loopback no apaga la cerradura

- **WHEN** el puerto se publica solo en `127.0.0.1` del anfitrión pero el proceso escucha en `0.0.0.0:8080`
- **THEN** la cerradura completa SHALL seguir exigiéndose igual

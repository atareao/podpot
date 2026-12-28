## MODIFIED Requirements

### Requirement: Modo de autenticación

La aplicación SHALL operar en modo `disabled` o `oidc`. En modo `disabled` SHALL servir toda la superficie sin autenticar, y ese modo SHALL existir solo con bind loopback (`127.0.0.0/8` o `::1`) y sin ninguna variable de autenticación definida. En modo `oidc` SHALL exigir una sesión válida para la superficie de negocio, y la configuración SHALL exigir una lista permitida no vacía de usuarios o grupos (`PODPOT_ALLOWED_USERS` / `PODPOT_ALLOWED_GROUPS`) también en loopback. Fuera de loopback el modo `oidc` SHALL ser el único que arranca, con hosts permitidos, redirect HTTPS y secretos por archivo según el requisito de cerradura de exposición de `config`. Una definición parcial o incoherente SHALL ser un error de arranque que nombra la variable que falta. El estado de salud SHALL publicar el modo activo.

#### Scenario: Modo deshabilitado por defecto en loopback

- **WHEN** no hay ninguna variable de autenticación definida y el bind es loopback
- **THEN** la aplicación SHALL arrancar en modo `disabled` y servir la superficie sin exigir sesión

#### Scenario: Sin autenticación fuera de loopback

- **WHEN** el bind no es loopback y no hay OIDC completo con lista permitida
- **THEN** el arranque SHALL fallar y el panel NO SHALL quedar expuesto sin autenticación

#### Scenario: Configuración OIDC parcial

- **WHEN** se define alguna variable de autenticación pero no todas las exigidas
- **THEN** el arranque SHALL fallar nombrando la variable que falta, sin arrancar en un modo a medias

#### Scenario: Modo OIDC anunciado

- **WHEN** se consulta el estado de salud en modo `oidc`
- **THEN** SHALL indicar que el modo activo es `oidc`

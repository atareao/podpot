## ADDED Requirements

### Requirement: Hosts permitidos en la capa HTTP

Los hosts de `PODPOT_ALLOWED_HOSTS` SHALL gobernar también la capa HTTP: una petición cuyo `Host` no esté en la lista ni sea loopback SHALL rechazarse con `403` y código `host_not_allowed`, y un `Origin` de mutación o SSE fuera de la lista SHALL rechazarse con `403` y código `origin_not_allowed`. En loopback sin hosts configurados SHALL aceptarse `127.0.0.1`, `localhost` y `[::1]` con el puerto de escucha o sin puerto. HSTS SHALL enviarse solo cuando el redirect OIDC configurado sea HTTPS. Un proxy inverso SHALL preservar el `Host` público y ese host SHALL estar declarado en `PODPOT_ALLOWED_HOSTS`.

#### Scenario: Host público declarado

- **WHEN** el panel se sirve tras un proxy que preserva el `Host` y ese host está en `PODPOT_ALLOWED_HOSTS`
- **THEN** las peticiones SHALL atenderse con normalidad

#### Scenario: HSTS según redirect

- **WHEN** el redirect OIDC configurado es HTTPS
- **THEN** las respuestas SHALL llevar HSTS; con redirect HTTP loopback o sin OIDC, NO SHALL llevarlo

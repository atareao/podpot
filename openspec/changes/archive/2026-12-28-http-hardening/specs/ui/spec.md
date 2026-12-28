## ADDED Requirements

### Requirement: Cliente del panel con cabecera CSRF

El cliente HTTP del panel SHALL mandar `x-podpot-request: 1` en POST, PUT, PATCH y DELETE, y NO SHALL mandarla en GET. Un `403` con código `csrf_rejected`, `host_not_allowed` u `origin_not_allowed` NO SHALL tratarse como pérdida de sesión ni como acceso denegado por lista: solo el `401` es sin sesión y solo el `403` `forbidden` es sin acceso. El tipo de la salud SHALL llevar solo estado y modo de autenticación, sin versión. El `index.html` NO SHALL llevar script inline: el tema inicial SHALL fijarse desde un archivo propio para que la CSP pueda prohibir el script inline.

#### Scenario: Mutación del panel

- **WHEN** el panel crea, edita, borra, acciona o cierra sesión
- **THEN** la petición SHALL llevar `x-podpot-request: 1`; una lectura GET NO SHALL llevarla

#### Scenario: Rechazo CSRF en el panel

- **WHEN** la API contesta `403` con código `csrf_rejected`
- **THEN** el panel NO SHALL descartar la sesión ni volver a la portada como si hubiera caducado

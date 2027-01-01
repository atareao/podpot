# api-shell Specification

## ADDED Requirements

### Requirement: Ruta de versión de podpot cerrada

La comprobación de versión de podpot SHALL vivir en
`POST /api/v1/auto-update/self-version`, tras el gate de
sesión y la guarda CSRF y Origin de mutaciones, con
cuerpo cerrado sin campos: el cliente NO SHALL elegir
destino, registro ni etiqueta. Sin reautenticación
reciente, porque es una lectura ordenada por el
usuario que no descarga, no ejecuta unidades y no
reinicia nada.

#### Scenario: Cuerpo con destino del cliente

- **WHEN** el cuerpo trae un registro o una etiqueta
- **THEN** la ruta SHALL contestar error sin llamar a
  ningún registro

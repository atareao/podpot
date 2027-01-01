# ajustes Specification

## ADDED Requirements

### Requirement: Idioma en Ajustes

La preferencia `language` SHALL vivir en
`settings.toml` con valores `auto`, `es` y `en`,
origen enseñado como el resto y degradado de solo
lectura dicho sin fingir persistencia. Guardarla SHALL
aplicarla sin reiniciar y NO SHALL tocar arranque ni
cerradura.

# api-shell Specification

## ADDED Requirements

### Requirement: Ruta acotada de idioma

Cambiar el idioma SHALL vivir en
`PUT /api/v1/settings/language`, tras el gate y la
guarda CSRF y Origin de mutaciones, con cuerpo cerrado
de una sola clave y valores `auto`, `es` o `en`. SHALL
tocar solo esa clave sobre el conjunto vigente, sin
arrastrar el webhook ni pedir reautenticación reciente.

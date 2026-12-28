# Spec Delta

## ADDED Requirements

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

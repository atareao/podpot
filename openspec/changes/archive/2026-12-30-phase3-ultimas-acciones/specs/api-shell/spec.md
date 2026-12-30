# api-shell Specification

## ADDED Requirements

### Requirement: Ruta de últimas acciones

`GET /api/v1/actions` SHALL atender tras el gate con la
envoltura de la casa: la fuente —journal o memoria—, el
estado del journal con su degradado si lo hay y las
últimas 100 acciones de más reciente a más antigua, cada
una con identificador, hora, actor, acción, objetivo y
resultado. Sin parámetros de filtro ni paginación. En
modo OIDC sin sesión SHALL contestar el `401` del gate;
en loopback sin sesión se atiende igual.

#### Scenario: Últimas acciones con sesión

- **WHEN** se piden las últimas acciones con sesión válida
- **THEN** la respuesta trae la fuente, el estado del
  journal y la lista acotada dentro de `data`

#### Scenario: Sin sesión en modo OIDC

- **WHEN** se piden sin cookie en modo OIDC
- **THEN** el gate contesta `401` con la envoltura y no se
  lee ningún journal

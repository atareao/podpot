# deploy Specification

## ADDED Requirements

### Requirement: Publicación preparada tras la puerta

El registro de la imagen SHALL ser GHCR, con etiquetas
por versión semántica exacta y `latest`, solo amd64 y
actualización manual. Mientras la mayor sea 0, una
ruptura SHALL subir minor y la 1.0 SHALL decidirse
expresamente. El ejemplo SHALL decir fijar versión o
digest en producción sin fingir que ya hay una release
que fijar, y ningún texto SHALL vender la release como
hecha o autorizada antes de cruzar la puerta. El
workflow de release SHALL estar auditado sin ejecutarlo:
qué dispara, qué permisos usa, qué construye y qué
nunca hará solo, con los cambios que pida listados para
la interfaz web. La vuelta atrás de podpot a sí mismo
SHALL estar documentada por versión o digest fijado en
su Quadlet, con aviso de corte, sin mecanismo dentro
del panel para revertirse a sí mismo.

#### Scenario: Release vendida como hecha

- **WHEN** un README, `AGENTS.md` o una guía presenta
  una release como publicada o autorizada, o la
  publicación preparada como pendiente
- **THEN** la comprobación de publicación SHALL fallar

#### Scenario: Workflow auditado con cambios pedidos

- **WHEN** la auditoría pide tocar el workflow de
  release
- **THEN** los cambios SHALL listarse con su arreglo
  exacto para la interfaz web, sin colarse por la app
  sin permiso de workflows ni darse por probados

# modelo Specification

## MODIFIED Requirements

### Requirement: Externos sin Quadlet

Todo objeto de Podman que ningún archivo descubierto reclama SHALL
aparecer como externo, marcado sin Quadlet, clasificado por tipo y
sin acciones de ciclo de vida. No SHALL adoptarse automáticamente ni
generársele un Quadlet. Su única salida SHALL ser la página de
limpieza protegida, con lista exacta y confirmaciones; un externo
referenciado por nombre desde un Quadlet NO SHALL ser elegible
aunque no tenga archivo propio, y su ficha SHALL enseñar quién lo
referencia.

#### Scenario: Contenedor lanzado a mano

- **WHEN** el inventario trae un contenedor que ningún archivo
  reclama
- **THEN** SHALL aparecer en externos sin acciones

#### Scenario: Externo referenciado no elegible

- **WHEN** un Quadlet referencia por nombre un volumen o una red
  sin archivo propio
- **THEN** el externo SHALL enseñar quién lo referencia y NO SHALL
  ofrecerse en la limpieza

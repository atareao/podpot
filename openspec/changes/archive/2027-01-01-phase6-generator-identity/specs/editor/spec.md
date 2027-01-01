# editor Specification

## MODIFIED Requirements

### Requirement: Estado del generador consultable

El estado del generador —alcanzable o no, ruta que valida o
que falta, versión si la da o desconocida dicha, motivo y
rutas buscadas— SHALL poder consultarse sin abrir ningún
archivo, para que crear también nazca en solo lectura con
motivo cuando no hay generador alcanzable. Sin generador o
con el montado sin correr dentro, el motivo SHALL nombrar
el montaje exacto que falta.

#### Scenario: Consultar sin generador

- **WHEN** se consulta el estado sin generador alcanzable
- **THEN** SHALL decirse no alcanzable con su motivo, el
  montaje exacto y las rutas buscadas

#### Scenario: Consultar con versión

- **WHEN** el generador responde y da su versión
- **THEN** el estado SHALL enseñar la ruta y la versión

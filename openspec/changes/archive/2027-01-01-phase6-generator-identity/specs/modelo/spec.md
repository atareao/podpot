# modelo Specification

## ADDED Requirements

### Requirement: Identidad propia resuelta en la instantánea

La instantánea SHALL resolver la identidad propia contra
esa foto: declarada, detectada por contenedor propio e
inventario, coincidente, contradictoria protegiendo la
unión de candidatas, o ausente dicha sin adivinar. Los
servicios y tarjetas protegidos SHALL salir de esa
resolución, y la instantánea SHALL enseñar la fuente y el
conflicto si lo hay.

#### Scenario: Detectada en la foto

- **WHEN** el inventario trae el contenedor propio con su
  etiqueta de unidad y un archivo descubierto la genera
- **THEN** ese servicio y su tarjeta SHALL salir protegidos
  y la identidad SHALL decirse detectada

#### Scenario: Ambigua en la foto

- **WHEN** la detección casa con más de un archivo
- **THEN** SHALL protegerse la unión y enseñarse la
  ambigüedad

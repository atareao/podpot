# registros Specification

## ADDED Requirements

### Requirement: Unidad del build en el hub de la tarjeta

El lector del hub de una tarjeta SHALL incluir las unidades
de los `.build` que la tarjeta referencia, además de las de
sus servicios, con el mismo criterio de procedencia. La
membresía SHALL ser una sola lista compartida por la
suscripción de logs y por la publicación de salida de
acciones, para que publicar nunca sustituya el hub que un
visor abierto está leyendo.

#### Scenario: Salida de construcción en el flujo

- **WHEN** una tarjeta construye su `.build` referenciado con
  el visor de logs abierto
- **THEN** las líneas del journal de la unidad del build
  llegan al mismo flujo sin reconectar

# registros Specification

## ADDED Requirements

### Requirement: Unidad del .image en el hub de la tarjeta

El lector del hub de una tarjeta SHALL incluir las unidades
de los `.image` que la tarjeta referencia, además de las de
sus servicios y sus `.build`, con el mismo criterio de
procedencia. La membresía SHALL ser una sola lista
compartida por la suscripción de logs y por la publicación
de salida de acciones, para que publicar nunca sustituya el
hub que un visor abierto está leyendo.

#### Scenario: Salida de descarga en el flujo

- **WHEN** una tarjeta actualiza su `.image` referenciado con
  el visor de logs abierto
- **THEN** las líneas del journal de la unidad del `.image`
  llegan al mismo flujo sin reconectar

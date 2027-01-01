# registros Specification

## ADDED Requirements

### Requirement: Observación registrada sin secretos
Armar, cancelar, cerrar y ejecutar la vuelta automática SHALL registrarse con actor podpot —o la persona que cancela a mano—, servicio, señal y resultado, sin contenido ni secretos. La salida de la vuelta SHALL mezclarse en el flujo de cada tarjeta afectada.

#### Scenario: Vuelta automática registrada
- **WHEN** la señal dispara la vuelta atrás
- **THEN** últimas acciones SHALL enseñarla firmada por podpot con su resultado

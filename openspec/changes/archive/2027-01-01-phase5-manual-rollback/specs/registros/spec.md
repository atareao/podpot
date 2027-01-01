# registros Specification

## ADDED Requirements

### Requirement: Vuelta atrás registrada sin secretos
El plan, la vuelta atrás y el descarte SHALL registrarse por servicio con actor, objetivo y resultado, sin contenido, secretos ni digests completos innecesarios, y la salida del trabajo SHALL mezclarse en el flujo de cada tarjeta afectada. La vuelta manual NO SHALL emitir webhook.

#### Scenario: Vuelta atrás ejecutada
- **WHEN** un servicio se revierte y se reinicia
- **THEN** últimas acciones SHALL enseñar la vuelta atrás con su resultado y ningún secreto

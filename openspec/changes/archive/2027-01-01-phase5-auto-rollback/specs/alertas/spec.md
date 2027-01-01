# alertas Specification

## ADDED Requirements

### Requirement: Webhook de vuelta atrás
Si el webhook está activo, una vuelta atrás automática SHALL avisar una vez con el evento `update_rolled_back` y claves exactas —tarjeta, servicio, unidad, señal, imagen declarada, digest de la candidata si se conoce y hora—, sin logs, contenido, secretos ni la URL, con el mismo plazo y un reintento que el resto de eventos. Sin webhook no SHALL salir ninguna llamada.

#### Scenario: Vuelta con webhook
- **WHEN** la vuelta automática revierte un servicio con webhook activo
- **THEN** SHALL llegar un único aviso con la señal y sin secretos

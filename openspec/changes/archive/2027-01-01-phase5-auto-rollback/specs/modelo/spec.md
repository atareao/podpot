# modelo Specification

## ADDED Requirements

### Requirement: Estado de observación
El modelo SHALL enseñar por servicio su observación —en ventana hasta cuándo, cancelada a mano, cerrada sin señal o revertida automática con su señal— y agregar los observados en su tarjeta, derivado del estado persistente sin pedir inspecciones al construir la foto.

#### Scenario: En ventana en la tarjeta
- **WHEN** un servicio está en observación vigente
- **THEN** su tarjeta y su ficha SHALL decirlo con el fin de la ventana

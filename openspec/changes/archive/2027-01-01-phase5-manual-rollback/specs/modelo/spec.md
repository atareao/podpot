# modelo Specification

## ADDED Requirements

### Requirement: Marca revertida y estado de vuelta atrás
El modelo SHALL marcar el servicio revertido con bloqueo vigente y agregar los revertidos en su tarjeta, sin marcar disponible la candidata bloqueada. Cada servicio SHALL llevar su estado de vuelta atrás —disponible, revertida, anterior ausente, caducada, estado ilegible o Podman sin responder— con el motivo en llano y la candidata nombrada, derivado del estado, el plazo y el inventario de la misma foto.

#### Scenario: Anterior ausente en la ficha
- **WHEN** la imagen anterior anotada ya no está en disco
- **THEN** el servicio SHALL decir anterior ausente con su motivo y no ofrecer la vuelta

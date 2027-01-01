# modelo Specification

## ADDED Requirements

### Requirement: Aviso real de política sin temporizador
Una política declarada activa SHALL avisar según el estado real del temporizador nativo: con temporizador activo NO SHALL avisarse; parado SHALL decirse que la etiqueta no se aplicará sola; ausente, degradado o bus caído SHALL decirse sin inventar estado, con la salida de la página de actualizaciones.

#### Scenario: Política activa con temporizador activo
- **WHEN** un servicio declara política activa y el temporizador corre
- **THEN** NO SHALL llevar aviso de temporizador

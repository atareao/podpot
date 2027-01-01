# ui Specification

## ADDED Requirements

### Requirement: Página de actualizaciones con temporizador
La página diferida de actualizaciones, enlazada desde la principal, SHALL enseñar estado y calendario del temporizador, próxima y último disparo, políticas activas sin temporizador avisadas, degradados con remedio, hora propia y confirmaciones que dicen qué se programa, qué se para y la poda leída o desconocida. La comprobación en seco SHALL decirse pendiente sin botón muerto y el resultado de la inmediata SHALL seguirse como trabajo.

#### Scenario: Políticas activas sin temporizador
- **WHEN** hay política activa y el temporizador está parado
- **THEN** la página SHALL listar los servicios afectados y ofrecer activarlo

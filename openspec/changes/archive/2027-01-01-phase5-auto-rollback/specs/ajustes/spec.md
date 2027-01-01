# ajustes Specification

## ADDED Requirements

### Requirement: Ventana y observación en el estado
La ventana de vuelta atrás de Ajustes SHALL mandar al armar cada observación, entre 1 y 60 minutos con 10 por defecto, sin reescribir las abiertas al cambiarla. El estado de actualizaciones SHALL guardar por servicio la observación —estado, inicio, fin, señal, origen y base de reinicios— conservando claves desconocidas y el digest avisado, y SHALL sobrevivir a reiniciar podpot dentro de la ventana.

#### Scenario: Reinicio en ventana
- **WHEN** podpot reinicia con una observación abierta sin vencer
- **THEN** la vigilancia SHALL retomarla hasta su fin anotado

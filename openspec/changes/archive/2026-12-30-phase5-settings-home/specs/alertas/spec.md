# alertas Specification

## ADDED Requirements

### Requirement: Webhook gobernado desde Ajustes
La URL del webhook SHALL mandarse desde Ajustes: valor o apagado expreso en Ajustes manda sobre `PODPOT_WEBHOOK_URL`, que queda como semilla heredada con su origen enseñado mientras Ajustes no diga nada. Guardar SHALL reconstruir el avisador sin reiniciar, sin avisar del estado inicial y sin comparar ni llamar cuando está apagado.

#### Scenario: Apagar desde Ajustes con variable puesta
- **WHEN** Ajustes apaga el webhook expresamente y la variable sigue declarada
- **THEN** NO SHALL salir ninguna llamada y la página SHALL decir que la variable queda tapada

# ui Specification

## ADDED Requirements

### Requirement: Sección de versión de podpot distinguida

La página de actualizaciones SHALL enseñar una sección
de versión de podpot distinguida de la comprobación de
servicios, diciendo que no se pregunta nada hasta
pulsar. Al pulsar SHALL enseñar versión actual, digest
que corre, digest disponible y veredicto en llano, con
enlace al procedimiento manual de actualización y
vuelta atrás. NO SHALL ofrecer actualizar podpot desde
esa sección.

#### Scenario: Resultado tras pulsar

- **WHEN** la comprobación contesta disponible, al día
  o no comprobable
- **THEN** la sección SHALL enseñarlo con su motivo y
  salida si los hay, sin botón de actualizar podpot

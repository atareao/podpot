# ui Specification

## MODIFIED Requirements

### Requirement: Sección de versión de podpot distinguida

La página de actualizaciones SHALL enseñar una sección
de versión de podpot distinguida de la comprobación de
servicios, diciendo que no se pregunta nada hasta
pulsar. Al pulsar SHALL enseñar versión actual, digest
que corre, digest disponible y veredicto en llano, con
enlace al procedimiento manual de actualización y
vuelta atrás en la guía de publicación del idioma del
panel. NO SHALL ofrecer actualizar podpot desde esa
sección.

#### Scenario: Resultado tras pulsar

- **WHEN** la comprobación contesta disponible, al día
  o no comprobable
- **THEN** la sección SHALL enseñarlo con su motivo y
  salida si los hay, sin botón de actualizar podpot

### Requirement: Panel entero bilingüe

El panel entero SHALL enseñarse en español e inglés
según la preferencia guardada, con selector en la
cabecera: shell, principal con tarjetas y ficha,
editor, crear, limpieza, actualizaciones, ajustes,
terminal y diálogos. Ningún texto del escaparate SHALL
vender el panel entero bilingüe, la documentación
bilingüe o el cierre de la fase 6 como pendientes, ni
la release como hecha o autorizada.

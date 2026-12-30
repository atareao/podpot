# ui Specification

## ADDED Requirements

### Requirement: Últimas acciones en el panel

La pantalla principal SHALL enseñar una zona de últimas
acciones con hora, actor, acción y resultado en lenguaje
llano y el objetivo de cada entrada, con la fuente dicha.
Sin journal alcanzable SHALL decir que enseña solo desde
el arranque y enseñar el motivo y el montaje que falta.
La zona SHALL leerse entera en móvil, sin esconder
acciones críticas, y SHALL refrescarse al terminar
acciones de la sesión y a mano, sin sondeo.

#### Scenario: Lista de últimas acciones

- **WHEN** hay acciones registradas
- **THEN** la zona las enseña de más reciente a más
  antigua con hora, actor, acción, objetivo y resultado

#### Scenario: Degradado en memoria

- **WHEN** el journal no se alcanza
- **THEN** la zona dice que enseña solo desde el arranque
  y enseña el montaje que falta

#### Scenario: Sin acciones todavía

- **WHEN** no hay ninguna acción en la ventana
- **THEN** la zona lo dice sin fingir que nunca pasó nada
  antes del arranque

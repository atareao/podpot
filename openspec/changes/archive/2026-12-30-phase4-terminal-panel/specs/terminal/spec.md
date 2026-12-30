# terminal Specification

## ADDED Requirements

### Requirement: Diagnóstico legible de rechazos

El servidor SHALL ofrecer
`POST /api/v1/model/entities/{file}/terminal/check`
tras el gate con lista revalidada, con Host permitido,
Origin juzgado, cabecera CSRF y reautenticación
reciente comprobada antes de resolver nada. El
diagnóstico SHALL repetir las comprobaciones de
apertura en el mismo orden —servicio conocido, propia
protegida, capa Podman presente, contenedor real en
marcha con archivo válido y sin bloqueo, límites de
sesión y shell probada en orden fijo— y SHALL
contestar el mismo código y mensaje que la apertura
cuando algo falla, o la shell que abriría cuando todo
pasa. El diagnóstico NO SHALL reservar hueco, abrir
sesión ni registrar acción alguna: quien registra la
apertura y sus rechazos es el intento de WebSocket,
una sola vez. El puerto de terminal SHALL poder
comprobar la shell sin abrir sesión, reutilizando la
sonda en orden fijo.

#### Scenario: Diagnóstico que pasa

- **WHEN** se diagnostica un servicio en marcha con
  shell y hueco libre
- **THEN** SHALL contestar la shell que abriría sin
  abrir sesión, sin reservar hueco y sin registrar

#### Scenario: Sin shell diagnosticado

- **WHEN** el contenedor no tiene ninguna shell de la
  lista
- **THEN** el diagnóstico SHALL contestar
  `422 terminal_no_shell` sin crear sesión

#### Scenario: Sin reautenticación reciente

- **WHEN** la última autenticación fue hace más de
  15 minutos
- **THEN** el diagnóstico SHALL contestar
  `403 reauth_required` sin sondear shell alguna

#### Scenario: Límites diagnosticados sin reservar

- **WHEN** el servicio ya tiene terminal o ya hay
  cuatro abiertas
- **THEN** el diagnóstico SHALL contestar
  `409 terminal_session_already_open` o
  `409 terminal_session_limit` sin tocar el registro
  de sesiones

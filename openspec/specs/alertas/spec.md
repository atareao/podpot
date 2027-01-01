# alertas Specification

## Purpose

Avisos de fallo y recuperación de las unidades gobernadas
por un webhook genérico opcional, sin telemetría: la única
salida es la URL que el usuario configura.

## Requirements

### Requirement: Webhook genérico opcional

Podpot SHALL avisar por un webhook genérico opcional
cuando un servicio gobernado pase a fallida y cuando se
recupere desde fallida, con tarjeta, servicio, unidad,
estado anterior, estado nuevo y hora. Sin URL configurada
SHALL NOT hacer ninguna llamada. NO SHALL avisar por cada
reinicio rutinario ni del estado inicial al arrancar, y NO
SHALL atarse a un servicio concreto de avisos.

#### Scenario: Unidad que pasa a fallida

- **WHEN** un servicio gobernado pasa de un estado conocido
  no fallido a fallida con webhook configurado
- **THEN** SHALL enviarse un aviso con evento de fallida,
  tarjeta, servicio, unidad, estados y hora

#### Scenario: Recuperación desde fallida

- **WHEN** un servicio gobernado pasa de fallida a un
  estado conocido no fallido
- **THEN** SHALL enviarse un aviso de recuperación, una
  sola vez por transición

#### Scenario: Arranque con unidad ya fallida

- **WHEN** podpot arranca con un servicio ya en fallida
- **THEN** NO SHALL enviarse aviso por ese estado inicial

#### Scenario: Sin URL no hay llamada

- **WHEN** no hay URL de webhook configurada y una unidad
  pasa a fallida
- **THEN** NO SHALL salir ninguna llamada

#### Scenario: Reinicio rutinario sin aviso

- **WHEN** un servicio se reinicia sin pasar por fallida
- **THEN** NO SHALL enviarse aviso

### Requirement: Detección por comparación de instantáneas

La detección SHALL comparar el estado activo de los
servicios gobernados entre reconstrucciones del modelo
disparadas por el vigilante de unidades, sin sondeo propio.
Un estado desconocido —capa systemd degradada— NO SHALL
fabricar transiciones ni borrar el último estado conocido.
Un servicio que aparece ya fallido tras el arranque SHALL
sembrarse sin aviso y su recuperación SHALL avisar.

#### Scenario: Capa systemd caída entre comparaciones

- **WHEN** una comparación no conoce el estado de un
  servicio que estaba fallido y la siguiente lo conoce
  activo
- **THEN** SHALL avisarse la recuperación una vez, sin
  aviso intermedio inventado

### Requirement: Envío acotado y fallo sin bucle

Cada aviso SHALL enviarse con plazo corto y como mucho un
reintento. Si el receptor no responde o responde error,
el fallo SHALL registrarse y NO SHALL repetirse en bucle
ni bloquear el panel, el fan-out o la acción principal.
El payload NO SHALL llevar logs, contenido de archivos,
secretos ni la URL configurada.

#### Scenario: Receptor caído

- **WHEN** el receptor del webhook no responde
- **THEN** SHALL reintentarse como mucho una vez, el fallo
  SHALL quedar registrado y nada SHALL bloquearse

#### Scenario: Payload sin secretos

- **WHEN** se construye el payload de un aviso
- **THEN** SHALL llevar solo evento, tarjeta, servicio,
  unidad, estado anterior, estado nuevo y hora

### Requirement: Webhook gobernado desde Ajustes
La URL del webhook SHALL mandarse desde Ajustes: valor o apagado expreso en Ajustes manda sobre `PODPOT_WEBHOOK_URL`, que queda como semilla heredada con su origen enseñado mientras Ajustes no diga nada. Guardar SHALL reconstruir el avisador sin reiniciar, sin avisar del estado inicial y sin comparar ni llamar cuando está apagado.

#### Scenario: Apagar desde Ajustes con variable puesta
- **WHEN** Ajustes apaga el webhook expresamente y la variable sigue declarada
- **THEN** NO SHALL salir ninguna llamada y la página SHALL decir que la variable queda tapada

### Requirement: Webhook de disponible una vez por digest
Con el aviso activado en Ajustes y URL efectiva, una comprobación manual o periódica anotada SHALL avisar por webhook una vez por digest nuevo de cada servicio disponible, con claves exactas de evento, tarjeta, servicio, unidad, imagen declarada, digest y hora, sin logs, contenido, secretos ni URL, con plazo y un reintento. La en seco NO SHALL avisar y sin activar NO SHALL salir ninguna llamada.

#### Scenario: Mismo digest otra vez
- **WHEN** la siguiente comprobación encuentra el mismo digest ya avisado
- **THEN** NO SHALL enviarse otro aviso por ese servicio

### Requirement: Webhook de vuelta atrás
Si el webhook está activo, una vuelta atrás automática SHALL avisar una vez con el evento `update_rolled_back` y claves exactas —tarjeta, servicio, unidad, señal, imagen declarada, digest de la candidata si se conoce y hora—, sin logs, contenido, secretos ni la URL, con el mismo plazo y un reintento que el resto de eventos. Sin webhook no SHALL salir ninguna llamada.

#### Scenario: Vuelta con webhook
- **WHEN** la vuelta automática revierte un servicio con webhook activo
- **THEN** SHALL llegar un único aviso con la señal y sin secretos

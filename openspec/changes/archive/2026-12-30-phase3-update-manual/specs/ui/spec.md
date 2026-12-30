# ui Specification

## ADDED Requirements

### Requirement: Update desde el panel

El panel SHALL ofrecer Update en la tarjeta y en su ficha,
y la acción de descargar en la ficha del `.image`. Antes de
actualizar SHALL enseñarse la confirmación con el plan:
servicios con su vía y si corren, fuentes deduplicadas con
compartidos y tarjetas afectadas, bloqueos por servicio con
su motivo y la nota de que solo se reinicia lo que corría y
cambió y de que una tarjeta parada se queda parada. Los
bloqueos del plan SHALL enseñarse sin ofrecer ejecutar. La
tarjeta propia protegida SHALL poder actualizarse con el
aviso expreso de corte, y si corre, la reautenticación
SHALL guiarse sin reejecutar solo al volver.

#### Scenario: Confirmación con lista exacta

- **WHEN** se abre Update en una tarjeta con un `.image`
  compartido y un servicio parado
- **THEN** la confirmación lista las tarjetas afectadas,
  dice que el parado no se levantará y que solo se reinicia
  lo que corría y cambió

#### Scenario: Descargar desde la ficha

- **WHEN** se descarga desde la ficha de un `.image`
  compartido
- **THEN** la misma confirmación avisa de las tarjetas
  afectadas y dice que ningún servicio se reinicia

#### Scenario: Propia con aviso de corte

- **WHEN** se abre Update en la tarjeta de podpot en marcha
- **THEN** la confirmación avisa de que el panel se cortará
  unos segundos si la imagen cambió

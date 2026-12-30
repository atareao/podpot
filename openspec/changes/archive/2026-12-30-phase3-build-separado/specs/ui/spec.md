# ui Specification

## ADDED Requirements

### Requirement: Build desde el panel

El panel SHALL ofrecer Build en la tarjeta y en su ficha, y
la acción de construir en la ficha del `.build`. Sin `.build`
referenciado, el botón de tarjeta SHALL aparecer desactivado
con el motivo escrito. Antes de construir SHALL enseñarse la
confirmación con el plan: builds a construir, compartidos con
las tarjetas afectadas y la nota de que ningún contenedor se
reinicia y aplicar la imagen nueva es Update o Restart. Los
bloqueos del plan SHALL enseñarse sin ofrecer ejecutar. La
tarjeta propia protegida SHALL poder construir, con el aviso
de que la imagen nueva afectará a podpot en su próximo
reinicio.

#### Scenario: Botón desactivado con motivo

- **WHEN** una tarjeta no referencia ningún `.build`
- **THEN** su botón Build aparece desactivado y el motivo se
  lee junto a él

#### Scenario: Confirmación con aviso de compartido

- **WHEN** se abre Build en una tarjeta cuyo `.build` comparte
  con otra
- **THEN** la confirmación lista las tarjetas afectadas antes
  de construir y dice que nada se reinicia

#### Scenario: Construir desde la ficha

- **WHEN** se construye desde la ficha de un `.build`
  compartido
- **THEN** la misma confirmación avisa de las tarjetas
  afectadas y el progreso se sigue como trabajo de acción

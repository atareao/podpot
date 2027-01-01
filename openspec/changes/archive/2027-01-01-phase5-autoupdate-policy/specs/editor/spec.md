# editor Specification

## ADDED Requirements

### Requirement: Reescritura conservadora de AutoUpdate
Reescribir la política SHALL tocar solo la línea `AutoUpdate=` dentro de `[Container]` dejando el resto byte a byte, insertando tras `Image=` si falta y retirando la línea al pasar a sin política. Duplicada, continuada o sin sección SHALL bloquear dicho sin escribir.

#### Scenario: Insertar tras la imagen
- **WHEN** un servicio sin política pasa a `local`
- **THEN** `AutoUpdate=local` SHALL nacer tras su línea `Image=` y el resto SHALL quedar byte a byte

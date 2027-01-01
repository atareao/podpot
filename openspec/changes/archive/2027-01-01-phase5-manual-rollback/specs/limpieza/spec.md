# limpieza Specification

## ADDED Requirements

### Requirement: Protección solo vigente
La limpieza SHALL proteger la imagen anterior y la candidata solo mientras la anotación viga —plazo sin caducar o bloqueo de revertida vigente— y SHALL volver a ofrecerlas como huérfanas tras descartar la vuelta atrás o caducar el plazo si nada más las protege. Con el estado de actualizaciones ilegible NO SHALL ofrecer imágenes ni caché y SHALL decirlo, dejando el resto de categorías.

#### Scenario: Anterior caducada ofrecible
- **WHEN** el plazo de vuelta atrás caducó y nada más referencia la anterior
- **THEN** la limpieza SHALL ofrecerla como huérfana

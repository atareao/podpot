# ajustes Specification

## ADDED Requirements

### Requirement: Anterior y candidata anotadas antes de actualizar
Antes de descargar o reiniciar, cada servicio actualizado por podpot SHALL anotar en el estado persistente imagen declarada, identificador y digest de la imagen anterior, digests de repositorio conocidos, candidata conocida, hora y origen; al terminar SHALL completarse la candidata con el identificador resuelto. Sin anotación posible NO SHALL descargarse nada y SHALL decirse el montaje que falta. Comprobar SHALL conservar anterior, candidata, marca de revertida, bloqueo y digest avisado. La anotación SHALL enseñarse como imagen anterior guardada, sin botón de vuelta atrás en este paso.

#### Scenario: Sin montaje de estado
- **WHEN** se actualiza sin directorio de estado escribible
- **THEN** NO SHALL descargarse nada y SHALL decirse el montaje exacto que falta

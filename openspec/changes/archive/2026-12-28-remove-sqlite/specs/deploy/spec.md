## ADDED Requirements

### Requirement: Sin base de datos ni volumen de estado

La imagen y el despliegue NO SHALL llevar base de datos, migraciones, directorio de datos ni volumen de estado. Podpot SHALL arrancar sin `DATABASE_URL`; si la variable sigue definida, el arranque SHALL fallar nombrándola sin publicar su valor.

#### Scenario: Imagen sin persistencia

- **WHEN** se inspeccionan la imagen y las recetas de despliegue
- **THEN** NO SHALL aparecer `DATABASE_URL`, migraciones, directorio de datos ni volumen de estado

#### Scenario: Despliegue viejo con la variable

- **WHEN** un despliegue anterior conserva `DATABASE_URL`
- **THEN** el nuevo binario NO SHALL arrancar hasta retirarla, y el error SHALL nombrarla

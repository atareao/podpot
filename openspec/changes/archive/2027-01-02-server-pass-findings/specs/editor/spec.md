# editor Specification

## MODIFIED Requirements

### Requirement: Validación con el generador en contexto

Guardar, crear por el pipeline o restaurar un Quadlet SHALL validar
antes el candidato con el generador Quadlet en `--dryrun`, en
contexto: un temporal con los archivos Quadlet de la raíz y el
candidato sustituido o añadido, con `QUADLET_UNIT_DIRS` apuntando a
ese temporal, argumentos separados sin shell y plazo. La salida del
generador SHALL drenarse entera en flujo buscando el bloque de la
unidad esperada de cada candidato: acotar la captura a un prefijo
NO SHALL rechazar un candidato cuyo bloque caiga más allá, ni
dejar al generador bloqueado o muerto por tubo roto. Lo que se
enseña de la salida SHALL seguir acotado a la cola recortada y
marcada como salida de la herramienta. Si el generador rechaza el
candidato, el archivo real NO SHALL tocarse, no SHALL copiarse ni
recargarse, y la salida SHALL devolverse sin escribirse en el
journal. El temporal SHALL borrarse siempre.

#### Scenario: Candidato válido

- **WHEN** el generador acepta el candidato en contexto
- **THEN** el guardado SHALL seguir con copia, escritura atómica y
  recarga, sin reiniciar nada

#### Scenario: Candidato rechazado

- **WHEN** el generador rechaza el candidato
- **THEN** el archivo SHALL quedar intacto, sin copia ni recarga, y
  la salida del generador SHALL enseñarse a quien guarda

#### Scenario: Referencia a un vecino de la raíz

- **WHEN** el candidato referencia un archivo Quadlet que existe en
  la raíz
- **THEN** la validación SHALL juzgarlo junto a ese vecino y no
  suelto

#### Scenario: Raíz grande con salida larga

- **WHEN** la raíz tiene tantos Quadlets que el `--dryrun` imprime
  mucho más de 64 KiB antes del bloque del candidato
- **THEN** el candidato válido SHALL aceptarse igual, sin que la
  captura acotada lo juzgue no generado

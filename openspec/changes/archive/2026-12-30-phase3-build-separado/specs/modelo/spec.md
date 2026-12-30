# modelo Specification

## ADDED Requirements

### Requirement: Build resuelto contra el grafo

Build SHALL resolverse contra el modelo reconstruido en dos
llamadas: un plan ligero que lista los `.build` referenciados
por la tarjeta deduplicados, si son compartidos y con qué
otras tarjetas, las tarjetas afectadas y los servicios que
usarán la imagen nueva en su próximo reinicio; y una ejecución
que devuelve la lista confirmada y bloquea sin ejecutar si la
membresía cambió desde el plan. La ejecución SHALL reiniciar
la unidad de cada `.build` por D-Bus en secuencia como trabajo
de acción, con resultado por elemento, y un build fallido
SHALL NOT detener los demás. Build SHALL NOT reiniciar ningún
contenedor ni aplicar la imagen nueva a lo que corre: aplicar
es Update o Restart. La ficha de un `.build` SHALL seguir la
misma vía con un solo elemento y el mismo aviso de compartido.
Una tarjeta sin `.build` referenciado SHALL decirlo con el
motivo y no ser ejecutable.

#### Scenario: Build de tarjeta

- **WHEN** se confirma el Build de una tarjeta con un `.build`
  referenciado por dos servicios
- **THEN** el `.build` se construye una sola vez, su salida se
  lee en el flujo de la tarjeta y ningún contenedor se
  reinicia

#### Scenario: Build compartido

- **WHEN** el `.build` lo referencia también otra tarjeta
- **THEN** el plan avisa antes de las tarjetas afectadas y la
  salida se publica en el flujo de cada una

#### Scenario: Sin build referenciado

- **WHEN** la tarjeta no referencia ningún `.build`
- **THEN** el plan lo dice con el motivo y no es ejecutable

#### Scenario: Build que falla

- **WHEN** una construcción falla y hay otra en el mismo
  trabajo
- **THEN** el elemento fallido se dice con su unidad y su
  salida a la vista, y el otro resultado se enseña igualmente

#### Scenario: Grafo cambiado desde el plan

- **WHEN** la membresía de builds cambió entre el plan y la
  ejecución confirmada
- **THEN** la ejecución bloquea sin construir nada y dice qué
  cambió

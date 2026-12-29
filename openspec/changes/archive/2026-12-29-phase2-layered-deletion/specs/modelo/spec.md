## ADDED Requirements

### Requirement: Borrado resuelto contra el grafo

El plan y la ejecución del borrado SHALL resolverse contra
la instantánea del modelo reconstruida: la tarjeta por su
identidad, el servicio y el recurso por su archivo, quién
usa cada recurso por el grafo de referencias —incluidas las
de nombre crudo y las de la tarjeta propia— y el objeto real
por el nombre o id que el modelo resolvió, nunca por un
nombre libre del cliente. Ejecutar SHALL exigir la misma
membresía y las mismas huellas enseñadas en el plan; si el
grafo cambió desde el plan, NO SHALL ejecutarse nada. Tras
borrar, la instantánea siguiente SHALL reflejar lo borrado y
lo conservado: los recursos de una tarjeta borrada siguen
visibles con su ficha, y un objeto real conservado sin
archivo pasa a externo sin Quadlet.

#### Scenario: Tarjeta borrada conserva sus recursos visibles

- **WHEN** se borra una tarjeta que referenciaba una red
  compartida con otra
- **THEN** la instantánea siguiente SHALL enseñar la red con
  su ficha, usada ya solo por la otra tarjeta

#### Scenario: Grafo cambiado desde el plan bloquea

- **WHEN** entre el plan y la ejecución un servicio entra en
  la tarjeta o un recurso gana una referencia
- **THEN** ejecutar SHALL bloquearse sin tocar nada y decir
  qué cambió

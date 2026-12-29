## ADDED Requirements

### Requirement: Sin vía de escritura por campos modelados

Crear, editar, mover, renombrar y borrar SHALL pasar solo por
el pipeline seguro de texto entero y sus planes exactos. NO
SHALL quedar ninguna ruta, formulario ni guarda que escriba
un Quadlet renderizándolo desde campos modelados, ni aviso
de formulario provisional, ni rechazo por contenido no
modelado: las claves desconocidas y los comentarios se
conservan porque el texto viaja entero. La lectura tipada de
la definición para la ficha es solo lectura y NO SHALL
aceptarse como cuerpo de escritura en ninguna ruta.

#### Scenario: Clave desconocida al guardar

- **WHEN** se guarda un Quadlet con una clave que podpot no
  modela y el generador lo valida
- **THEN** el archivo SHALL conservar la clave tal cual
- **AND** ninguna guarda SHALL rechazarlo por no modelado

#### Scenario: Definición como cuerpo de escritura

- **WHEN** un cliente intenta crear o editar enviando campos
  modelados en vez de texto entero
- **THEN** ninguna ruta SHALL escribir el Quadlet desde esos
  campos

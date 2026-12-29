## ADDED Requirements

### Requirement: Creación por la API de contenido

Crear un Quadlet nuevo SHALL pasar por el mismo pipeline que
guardar: identidad gobernada, contenido de hasta 1 MiB, validación
en contexto con el candidato añadido a la raíz, escritura sin pisar
nombre existente y `daemon-reload` sin arrancar nada. Sin generador
alcanzable SHALL bloquearse como guardar. No SHALL exigir
directorio de copias, porque no hay versión anterior que copiar.
Crear SHALL pedir reautenticación reciente y registrarse con actor,
archivo, acción y resultado, nunca con contenido.

#### Scenario: Crear válido

- **WHEN** se crea un archivo nuevo cuyo candidato el generador acepta
- **THEN** el archivo SHALL escribirse, SHALL pedirse la recarga y
  ninguna unidad SHALL arrancarse

#### Scenario: Nombre en uso al crear

- **WHEN** se crea un archivo cuyo nombre ya existe en la raíz
- **THEN** SHALL contestarse el duplicado sin pisar el existente

#### Scenario: Crear sin generador

- **WHEN** se crea sin generador alcanzable
- **THEN** SHALL bloquearse con motivo y sin escribir nada

### Requirement: Estado del generador consultable

El estado del generador —alcanzable o no, ruta que valida o que
falta, motivo y rutas buscadas— SHALL poder consultarse sin abrir
ningún archivo, para que crear también nazca en solo lectura con
motivo cuando no hay generador alcanzable.

#### Scenario: Consultar sin generador

- **WHEN** se consulta el estado sin generador alcanzable
- **THEN** SHALL decirse no alcanzable con su motivo y las rutas
  buscadas

### Requirement: Quadlet propia editable por el pipeline

Guardar, crear y restaurar la Quadlet propia declarada SHALL
permitirse por el pipeline seguro, validado, con copia y recarga,
sin aplicar hasta el siguiente reinicio. Parar y borrar la propia
SHALL seguir bloqueado con motivo. Abrir el contenido SHALL decir
si el archivo es el propio.

#### Scenario: Editar la propia

- **WHEN** se guarda la Quadlet propia con autenticación reciente y
  el generador acepta el candidato
- **THEN** SHALL guardarse con copia y recarga, sin reiniciar el
  panel

#### Scenario: Borrar la propia

- **WHEN** se intenta borrar la Quadlet propia
- **THEN** SHALL bloquearse con motivo y el archivo SHALL quedar
  intacto

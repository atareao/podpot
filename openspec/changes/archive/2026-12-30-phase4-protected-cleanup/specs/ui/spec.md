# ui Specification

## MODIFIED Requirements

### Requirement: Externos y no soportados sin acciones

Los objetos de Podman sin archivo descubierto SHALL mostrarse en
su zona, marcados *sin Quadlet*, con tipo, nombre, estado, imagen
cuando aplique y consumo cuando es un contenedor, sin acciones de
ciclo de vida y con el aviso de que su única salida es la página
de limpieza protegida, enlazada desde la zona. Los archivos no
soportados o excluidos SHALL mostrarse con su motivo, sin
acciones.

#### Scenario: Externo visible sin acciones

- **WHEN** Podman tiene un contenedor que ningún archivo reclama
- **THEN** SHALL aparecer en externos marcado *sin Quadlet*, con su
  consumo si corre y sin botones de acción

#### Scenario: Salida de externos enlazada

- **WHEN** se mira la zona de externos
- **THEN** SHALL enlazarse la página de limpieza como su única
  salida, sin acciones sobre cada externo

## ADDED Requirements

### Requirement: Página de limpieza protegida

La página de limpieza SHALL vivir en ruta diferida y enlazarse
desde la pantalla principal y desde la zona de externos. SHALL
pedir el plan al abrir y al refrescar a mano, sin sondeo, y
enseñar por categoría la lista exacta de huérfanos con motivo y
espacio estimado, desconocido o no aplicable, selección por
elemento y ningún botón genérico de limpiar todo. Con bloqueos
SHALL enseñarlos y NO SHALL ofrecer selección ejecutable. La
confirmación SHALL listar lo seleccionado, el total estimado si
lo hay y lo que se respeta por conteo; cada volumen SHALL pedir
su nombre escrito con aviso de datos y confirmar SHALL activarse
solo con todos los nombres exactos. Si falta reautenticación
reciente SHALL guiarse al step-up y al volver NO SHALL ejecutarse
nada solo. El resultado SHALL esperarse por el canal de trabajos
y enseñarse por elemento, con el parcial dicho; al terminar, el
plan SHALL refrescarse sin dar por borrado lo no confirmado.

#### Scenario: Selección por elemento sin limpiar todo

- **WHEN** el plan trae huérfanos en varias categorías
- **THEN** cada elemento SHALL seleccionarse por su casilla y NO
  SHALL existir botón de limpiar todo

#### Scenario: Volumen con nombre escrito

- **WHEN** se selecciona un volumen y se abre la confirmación
- **THEN** SHALL pedirse su nombre exacto con aviso de datos y
  confirmar SHALL esperar a que case

#### Scenario: Parcial enseñado por elemento

- **WHEN** el trabajo de limpieza termina con un elemento
  borrado y otro retenido por Podman
- **THEN** la página SHALL enseñar ambos desenlaces sin resumir
  el parcial como éxito

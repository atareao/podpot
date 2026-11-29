# pagina-creacion Specification

## Purpose
La creacion de quadlets desde el panel ocurre en una pagina propia, separada del listado principal, accesible mediante un boton de navegacion en el dashboard.

## Requirements

### Requirement: Pagina propia de creacion

La aplicacion SHALL exponer una ruta (p.ej. /quadlets/nueva) que renderice el card Nueva quadlet con FormularioDeCreacion en modo crear.

#### Scenario: Render de la pagina de creacion

- WHEN el usuario navega a la ruta de creacion
- THEN se muestra el card Nueva quadlet con el formulario de creacion (tipo, nombre, e imagen para container)

### Requirement: Navegacion desde el dashboard

El dashboard SHALL ofrecer un boton/enlace Nueva quadlet que navegue a la pagina de creacion.

#### Scenario: Boton de navegacion en el dashboard

- WHEN el usuario esta en el dashboard (/)
- THEN existe un boton Nueva quadlet que lleva a la ruta de creacion

### Requirement: El card de creacion deja el dashboard

El card Nueva quadlet SHALL dejar de renderizarse inline dentro de pages/unidades.tsx.

#### Scenario: Card inline eliminado del dashboard

- WHEN se renderiza pages/unidades.tsx
- THEN no aparece el card Nueva quadlet inline; solo el boton de navegacion

### Requirement: Creacion y retroalimentacion

La creacion desde la pagina propia sigue el contrato existente: al crear con exito se avisa por notificacion y se invalida/refresca el listado; al fallar se muestra error.message y no se refresca.

#### Scenario: Creacion exitosa desde la pagina propia

- WHEN el usuario envia el formulario valido en la pagina de creacion
- THEN se muestra notificacion de exito y el formulario se limpia

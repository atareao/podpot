# Proposal

## Why

El panel tiene el card «Nueva quadlet» renderizado inline dentro de `pages/unidades.tsx`, lo que ocupa espacio vertical en el dashboard y mezcla la creación con el listado. Además, los controles de búsqueda y filtro están dispersos: el texto de búsqueda vive en `BarraDeBusqueda` pero no hay controles UI para filtrar por tipo ni por estado, aunque el componente ya los acepta como `filtros`.

## What Changes

- Mover el card «Nueva quadlet» (`FormularioDeCreacion` en modo crear) a una nueva página propia (ruta `/quadlets/nueva`), accesible desde el dashboard mediante un botón de navegación.
- Añadir a `BarraDeBusqueda` un `Select` de tipo (`TipoDeQuadlet`) y un `Select` de estado (`ActiveState`) junto al input de búsqueda, en una misma línea horizontal (`Space`).
- Aplicar los tres filtros (texto con debounce, tipo, estado) al listado de unidades resultante.
- Quitar el card inline de creación de `pages/unidades.tsx`; la edición sigue inline en el dashboard.

## Capabilities

### New Capabilities

- Ruta `/quadlets/nueva` con el formulario de creación de quadlet.

### Modified Capabilities

- `ui`: se añade navegación a página de creación propia y filtros de tipo/estado en la misma línea del dashboard.

## Impact

- Frontend: `App.tsx`, `pages/unidades.tsx`, `pages/nuevaQuadlet.tsx` (nuevo), `components/BarraDeBusqueda/` y sus tests.
- Backend, API y esquema SQLite: sin cambios.
- BREAKING: ninguno. No hay cambios en la API ni en el contrato de datos.

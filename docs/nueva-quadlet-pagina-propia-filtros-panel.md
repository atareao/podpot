# Feature: Nueva quadlet en página propia y filtros del dashboard en la misma línea

## Resumen

Dos cambios en el panel frontend:

1. **Card «Nueva quadlet» en página propia**: el `FormularioDeCreacion` en modo crear se movió de `pages/unidades.tsx` a una nueva página propia (`pages/nuevaQuadlet.tsx`, ruta `/quadlets/nueva`), accesible desde el dashboard mediante un botón «Nueva quadlet». La edición sigue funcionando inline en el dashboard.

2. **Filtros del dashboard en una misma línea**: `BarraDeBusqueda` ahora incluye un `Select` de tipo (`TipoDeQuadlet`) y un `Select` de estado (`ActiveState`) junto al input de búsqueda, en una línea horizontal (`Space`). Los tres filtros (texto con debounce, tipo, estado) se aplican simultáneamente al listado de unidades.

## Ficheros implicados

| Fichero | Cambio |
|---|---|
| `frontend/src/App.tsx` | Ruta `/quadlets/nueva` añadida (envuelta en `SoloConSesion` + `ErrorBoundary`). |
| `frontend/src/pages/nuevaQuadlet.tsx` (nuevo) | Página propia con Card «Nueva quadlet» + `FormularioDeCreacion` en modo crear; conecta `useCrearQuadlet`, notificación de exito/error. |
| `frontend/src/pages/nuevaQuadlet.test.tsx` (nuevo) | Tests de render y envío de creación. |
| `frontend/src/pages/unidades.tsx` | Quitado el `Card` inline «Nueva quadlet»; reemplazado por botón de navegación a `/quadlets/nueva` (`useNavigate`). |
| `frontend/src/pages/unidades.test.tsx` | Eliminados tests de creación inline (ahora en `nuevaQuadlet.test.tsx`); ajustados tests de edición para no esperar botón «Crear». |
| `frontend/src/components/BarraDeBusqueda/BarraDeBusqueda.tsx` | Añadidos `Select` de tipo y estado en línea horizontal con el input de búsqueda; aplican los tres filtros al listado. |
| `frontend/src/components/BarraDeBusqueda/BarraDeBusqueda.test.tsx` | 2 tests nuevos de filtro por tipo, estado y búsqueda combinada. |

## Cómo verificar

```sh
just ui-check   # typecheck + lint + tests del panel
```

Los tests preexistentes de `unidadesEnVivo.test.tsx` y `unidadesProgreso.test.tsx` fallan de forma independiente a esta feature y no se modificaron.

## Decisiones

- La creación se prueba en `nuevaQuadlet.test.tsx` (página propia). Los tests de creación inline se eliminaron de `unidades.test.tsx` para no duplicar cobertura.
- El botón «Nueva quadlet» navega con `react-router-dom` `useNavigate`; `App.tsx` define la ruta `/quadlets/nueva`.
- `BarraDeBusqueda` usa `Select` de Ant Design con `onChange` que recibe el valor directamente (no un objeto `{value}`).


# Proposal

## Why

El panel utiliza un único fondo translúcido para página y tarjetas, por lo que en tema oscuro no se distingue visualmente la jerarquía entre la página, un stack y los elementos que lo componen. Además, las acciones sobre un stack solo pueden ejecutarse de una en una, y no hay una forma rápida de saber cuántos elementos están funcionando ni si el stack está completo, parcial o parado.

## What Changes

- Exponer tres niveles de fondo (`--podpot-fondo-pagina`, `--podpot-fondo-stack`, `--podpot-fondo-elemento`) derivados de los tokens de Ant Design, con orden estricto de oscuridad en tema oscuro.
- Añadir a la cabecera de cada stack los controles «Arrancar stack» y «Parar stack», que actúan sobre todos los elementos accionables del stack reutilizando la mutación existente.
- Añadir un indicador de estado del stack con tres valores: verde (todo funcionando), amarillo (parcial) y rojo (parado), acompañado de texto accesible.
- Añadir un contador `(funcionando/total)` por stack, calculado desde `active_state`.
- Añadir funciones puras `capasDeTema` y `estadoDelStack` con tests unitarios.
- **BREAKING**: ninguno. No hay cambios en la API ni en el contrato de datos.

## Capabilities

### New Capabilities

(ninguna)

### Modified Capabilities

- `ui`: se añaden requisitos de jerarquía visual en tema oscuro, acciones masivas por stack e indicador/contador de estado.

## Impact

- Frontend: `App.tsx`, `estilos.css`, `lib/capasDeTema.ts` (nuevo), `lib/estadoDelStack.ts` (nuevo), `components/GrupoDeUnidades/`, `components/TablaDeUnidades/`, `pages/unidades.tsx` y sus tests.
- Backend, API y esquema SQLite: sin cambios.
- Accesibilidad: el indicador SHALL incluir texto y `aria-label`.

# PLAN-031 — Capas de tema oscuro y controles de stack

- Issue: #72 (https://github.com/atareao/podpot/issues/72)
- Cambio OpenSpec: `stack-layering-controls` (fase de propuesta)
- Rama objetivo: `feature/stack-layering-controls`, desde `development` (se crea tras aprobar el spec)
- Alcance: solo frontend. Sin cambios en backend, API, esquema SQLite ni contratos de datos.

## Objetivos

- [x] O1. En tema oscuro, el fondo de la página SHALL ser notablemente más oscuro que el fondo del contenedor de cada stack, y este SHALL ser más oscuro que el fondo de las tarjetas de elementos.
- [x] O2. Cada stack SHALL ofrecer botones para arrancar y parar todos sus elementos accionables, reutilizando la mutación existente y respetando las operaciones en curso.
- [x] O3. Cada stack SHALL mostrar un indicador de estado con tres valores: verde (todo funcionando), amarillo (parcialmente) y rojo (parado).
- [x] O4. Cada stack SHALL mostrar un contador `(funcionando/total)`, donde «funcionando» significa `active_state ∈ {active, activating, reloading}`.
- [x] O5. El indicador SHALL ser accesible: color más texto/`aria-label`, sin depender solo del color.
- [x] O6. Sin regresiones en tema claro, filtros, orden, plegado ni tests existentes.

## Mapa arquitectónico

| Capa | Fichero | Responsabilidad |
|---|---|---|
| Tokens de tema | `frontend/src/lib/capasDeTema.ts` (nuevo) | Deriva `--podpot-fondo-pagina`, `--podpot-fondo-stack`, `--podpot-fondo-elemento` de los tokens de Ant Design; en oscuro: `colorBgLayout` < `colorBgContainer` < `colorBgElevated`. |
| Aplicación del tema | `frontend/src/App.tsx` | Publica las variables y `data-podpot-tema` en el contenedor raíz. |
| Estilos | `frontend/src/estilos.css` | Consume las variables para página, `.podpot-grupo` y `.podpot-tarjeta`. |
| Estado derivado | `frontend/src/lib/estadoDelStack.ts` (nuevo) | Función pura: `{ total, funcionando, estado: 'correcto'|'parcial'|'parado' }`. |
| Cabecera del stack | `frontend/src/components/GrupoDeUnidades/GrupoDeUnidades.tsx` | Indicador, contador y botones bulk; prop `onAccionEnLote?`. |
| Orquestación | `frontend/src/pages/unidades.tsx` y `frontend/src/components/TablaDeUnidades/TablaDeUnidades.tsx` | Prop drilling de `onAccionEnLote`; `Promise.allSettled`, progreso y notificación agregada. |

## Tareas (TDD)

- [x] T01 (RED): tests de `estadoDelStack` para todo-en-marcha, parcial, parado, vacío y estados transient.
- [x] T02 (GREEN): implementar `estadoDelStack` y verificar `npx vitest run`.
- [x] T03 (RED): tests de `capasDeTema` que exijan orden estricto de luminancia en modo oscuro y definición de variables en claro.
- [x] T04 (GREEN): implementar `capasDeTema`, cablear `App.tsx` y `estilos.css`; verificar tests y `npx tsc --noEmit`.
- [x] T05 (RED): tests de `GrupoDeUnidades` para indicador, contador `(4/5)`, `aria-label`, botones y estados deshabilitados.
- [x] T06 (GREEN): añadir cabecera con indicador/contador/botones sin romper plegado ni orden.
- [x] T07 (RED): tests de la página `unidades` para el handler bulk: éxitos, fallos parciales y elementos ya en el estado destino.
- [x] T08 (GREEN): implementar `onAccionEnLote` reutilizando `useAccionDeUnidad`, `enCurso`/`progresoPorUnidad` y notificación agregada.
- [x] T09 (REFACTOR): `just ui-check`, `just check-all`, auditoría `@react-reviewer` y corrección de hallazgos.
- [x] T10 (CIERRE): `docs/stack-layering-controls.md`, marcar tareas, archivar OpenSpec y merge por PR a `development` con checks en verde.

## Verificación obligatoria

```sh
just ui-check
just check-all
openspec validate stack-layering-controls --strict
git status --short
```

Criterio de aceptación: todos los comandos en verde, auditoría `@react-reviewer` sin bloqueos y despliegue local con `/api/v1/health` 200 tras `just build` + reinicio si el códigofrontend cambia.

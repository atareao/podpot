# Design

## Decisiones

1. **Jerarquía de fondos.** `lib/capasDeTema.ts` exporta `capasDeTema(tema)` que devuelve los colores a aplicar en `--podpot-fondo-pagina`, `--podpot-fondo-stack` y `--podpot-fondo-elemento`. En modo oscuro se usan los tokens de Ant Design `colorBgLayout`, `colorBgContainer` y `colorBgElevated` (en ese orden de luminancia creciente). `App.tsx` publica las variables y `data-podpot-tema` en el contenedor raíz; `estilos.css` las consume en `.podpot-pagina`, `.podpot-grupo` y `.podpot-tarjeta`.

2. **Estado derivado.** `lib/estadoDelStack.ts` exporta `estadoDelStack(unidades)`: función pura que devuelve `{ total, funcionando, estado }`. `funcionando` cuenta `active|activating|reloading`; `estado` es `correcto` si `funcionando === total` y `total > 0`, `parado` si `funcionando === 0`, y `parcial` en cualquier otro caso (incluido `total === 0`).

3. **Acciones masivas.** `GrupoDeUnidades` recibe una prop opcional `onAccionEnLote?: (unidades, accion) => Promise<void>`. La página `unidades` la implementa reutilizando `useAccionDeUnidad`, filtrando por estado destino y usando `Promise.allSettled` para no abortar las demás acciones ante un fallo. Se reutilizan `enCurso` y `progresoPorUnidad` para deshabilitar controles y mostrar avance. No se añade ningún endpoint nuevo.

4. **Accesibilidad.** El indicador usa `role="status"` y un `aria-label` con el estado y el contador; el color se complementa con un carácter o etiqueta textual. Los botones tienen nombres accesibles explícitos.

5. **Sin cambios de backend.** La agrupación existente `groupByStack` y el campo `QuadletUnit.stack` no se modifican; el nuevo cálculo es solo de presentación.

## Ficheros a crear o modificar

- Crear `frontend/src/lib/capasDeTema.ts` y su test.
- Crear `frontend/src/lib/estadoDelStack.ts` y su test.
- Modificar `frontend/src/App.tsx`, `frontend/src/estilos.css`.
- Modificar `frontend/src/components/GrupoDeUnidades/GrupoDeUnidades.tsx` y su test.
- Modificar `frontend/src/components/TablaDeUnidades/TablaDeUnidades.tsx` (prop drilling).
- Modificar `frontend/src/pages/unidades.tsx` y sus tests.

## Riesgos

- Los tokens de Ant Design pueden cambiar entre versiones: los tests comparan luminancia, no valores hexadecimales concretos.
- `Promise.allSettled` puede lanzar varias notificaciones: se unifican en una sola al terminar.

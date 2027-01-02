# stack-layering-controls

*Nota de archivo: documento histórico o interno conservado solo en español. Las guías vivas están en español e inglés; esta no se finge bilingüe.*

> **Documento histórico.** Describe la cabecera de stack y el lote del panel anterior; la jerarquía visual sigue, con la variable de fondo de tarjeta, y las acciones son de tarjeta sobre sus contenedores desde la fase 1. Se conserva como historia;
> no es la vía vigente.

Feature del panel de podpot que introduce una jerarquía visual clara en tema oscuro y permite gestionar un stack completo desde su cabecera. Issue: #72.

## Qué es

- Tres niveles de fondo: página, contenedor de stack y tarjeta de elemento. En oscuro, la página es notablemente más oscura que el contenedor, y este más oscuro que la tarjeta del elemento.
- Botones «Arrancar todo en el stack» y «Parar todo en el stack» por cada stack.
- Indicador de estado (verde correcto, amarillo parcial, rojo parado) con `role="status"` y `aria-label`.
- Contador `(funcionando/total)`, p. ej. `(4/5)`, donde funcionando = `active`, `activating` o `reloading`.

## Ficheros implicados

- `frontend/src/lib/capasDeTema.ts`: deriva los colores de los tokens de Ant Design (`colorBgLayout`, `colorBgContainer`, `colorBgElevated`).
- `frontend/src/lib/estadoDelStack.ts`: función pura `estadoDelStack` y conjuntos centralizados de estados.
- `frontend/src/App.tsx` y `frontend/src/estilos.css`: publicación y consumo de `--podpot-fondo-pagina|--podpot-fondo-stack|--podpot-fondo-elemento` y `data-podpot-tema`.
- `frontend/src/components/GrupoDeUnidades/`: cabecera con indicador, contador y botones.
- `frontend/src/components/TablaDeUnidades/` y `frontend/src/pages/unidades.tsx`: Prop drilling y handler `onAccionEnLote`.
- Tests colocados junto a cada módulo.

## Cómo funciona

1. `estadoDelStack` calcula `total`, `funcionando` y `estado` a partir de `QuadletUnit.active_state` en cada render.
2. `capasDeTema` usa `theme.getDesignToken` con el algoritmo claro u oscuro; `App` inyecta las variables CSS en el raíz y `estilos.css` las aplica a página, stack y tarjeta.
3. El handler bulk filtra los elementos accionables según la acción, lanza las peticiones con `Promise.allSettled` y emite una única notificación agregada. Reutiliza `enCurso` y `progresoPorUnidad`, acotando `enCurso` a las unidades del stack.

## Variables / configuración

No hay variables de entorno ni ajustes nuevos. Los colores se derivan de los tokens de Ant Design; en claro se conserva la apariencia previa.

## Cómo habilitar / desplegar

Solo afecta al frontend. Tras mergear en `development`, reconstruir con `just build` y reiniciar `podpot.service`. No requiere migraciones ni cambios de API.

## Decisiones

- Reutilizar la mutación `useAccionDeUnidad` en lugar de añadir un endpoint bulk: evita cambios de backend y conserva el progreso por unidad.
- Omitir elementos ya en el estado destino para no generar errores redundantes.
- Centralizar los conjuntos de estados en `estadoDelStack.ts` para evitar divergencias entre componentes.

## Follow-ups

- Comprobar visualmente en devtools los valores `--ant-color-*` con `cssVar: true` y el contraste del indicador en ambos temas.

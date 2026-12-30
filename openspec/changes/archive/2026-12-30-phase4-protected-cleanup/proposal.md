# Proposal

## Why

La fase 4 ya enseña consumo y abre terminal, pero los
externos siguen sin salida y la imagen vieja que Update
deja huérfana no se puede retirar desde el panel. Este
PR 5 construye la limpieza protegida por referencias:
solo huérfanos reales, lista exacta por categoría,
espacio estimado o desconocido dicho como tal,
volúmenes con nombre escrito y ejecución como trabajo
con parcial por elemento. Es la pieza destructiva de la
fase y la puerta de release sigue abierta: no se da
por buena en producción hasta probarla en la máquina
de Lorenzo sin tocar lo referenciado en su casa.

## What Changes

- Elegibilidad calculada en backend contra la
  instantánea reconstruida y el inventario detallado:
  contenedores parados sin unidad que los reclame,
  imágenes etiquetadas sin referencia, caché de
  construcción como imágenes intermedias sin etiqueta,
  redes y volúmenes que ningún archivo menciona.
  Todo lo referenciado por un Quadlet queda fuera,
  corra o no corra; ante la duda se protege.
- Inventario ampliado con los campos que los listados
  ya traen: uso de volúmenes y redes por contenedor,
  padre, fecha y tamaño de imagen, fecha y tamaño de
  volumen si la API lo da sin recorrer contenido, y
  contenedores de red si vienen. Sin petición de disco
  nueva y sin recorrer volúmenes.
- Plan y ejecución en dos llamadas en el molde de la
  casa: plan exacto por categoría con motivo de
  huérfano y espacio estimado o desconocido,
  ejecución con selección confirmada, re-resolución
  contra el modelo, reautenticación reciente siempre,
  nombre escrito por volumen comprobado en servidor y
  trabajo de acción con resultado por elemento.
- Puerto de borrado ampliado a contenedor parado, sin
  forzado y sin borrar sus volúmenes. La negativa de
  Podman se enseña por elemento con su motivo.
- Página de limpieza en ruta diferida, enlazada desde
  la pantalla principal y desde la zona de externos
  como su única salida: selección por elemento, sin
  botón genérico de limpiar todo, confirmación con lo
  seleccionado y lo que se respeta, volúmenes
  reforzados y resultado esperando el trabajo.
- Registro de plan y de cada elemento limpiado, sin
  contenido ni secretos, con etiquetas en llano en
  últimas acciones y en el progreso del trabajo.
- Documentación en estado hecho sin vender el cierre
  de la fase: guía nueva de limpieza protegida,
  README EN/ES, `AGENTS.md` y `plans/PLAN-036.md` con
  el PR 4 fusionado en el #107 y el PR 5 hecho en
  local.

## Capabilities

### New Capabilities

- `limpieza`: elegibilidad protegida por referencias,
  espacio estimado bajo demanda o desconocido y
  ejecución con plan confirmado y parcial.

### Modified Capabilities

- `modelo`: externos con salida por la página de
  limpieza y lo referenciado nunca elegible.
- `ui`: enlace de externos a limpieza y página de
  limpieza protegida en ruta diferida.
- `api-shell`: rutas de plan y ejecución de limpieza
  con sus guardas y códigos estables.
- `registros`: limpieza en el registro de acciones,
  sin contenido ni secretos.
- `progreso-de-trabajos`: trabajo de limpieza sin
  tarjeta dueña, serializado contra el resto.

## Impact

- Backend: inventario detallado, elegibilidad pura,
  rutas de limpieza, error propio y borrado de
  contenedor parado por el puerto existente.
- Frontend: tipos y API de limpieza, página diferida,
  enlaces desde principal y externos, etiquetas de
  trabajo y de últimas acciones. Sin librería nueva.
- Fuera, con su fase: cierre de la fase PR 6,
  gobierno del auto-update, comprobación, vuelta
  atrás y Ajustes fase 5 —la protección de la imagen
  anterior se añade sobre este cálculo allí—,
  despliegue completo y bilingüismo fase 6, prune
  genérico, limpieza programada y borrado de archivos
  Quadlet, que sigue siendo el borrado por capas.

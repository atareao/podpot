# Proposal

## Why

La imagen anterior y la candidata ya se anotan antes de descargar y quedan protegidas en limpieza, pero todavía no hay forma de volver atrás desde el panel. Este PR 6 de la fase 5 añade la vuelta atrás manual: botón en la ficha del servicio, marca de revertida en tarjeta y ficha, candidata bloqueada durante el plazo y limpieza sin ofrecer la anterior protegida. No hay vuelta atrás automática ni vigilancia: eso es el PR 7.

## What Changes

- Puerto de reetiquetado separado por la API compat de Podman, con su doble: pone la referencia efectiva declarada sobre la imagen anterior anotada, sin editar el Quadlet, descargar ni borrar.
- Plan exacto en dos llamadas desde la ficha: todos los servicios que comparten la referencia efectiva, avisos y bloqueos; si alguno no entra, el plan entero bloquea. Ejecutar devuelve la lista confirmada y re-resuelve: membresía cambiada bloquea sin reetiquetar.
- Vuelta atrás como trabajo: reetiquetar una vez, anotar la revertida con el bloqueo de la candidata durante el plazo de Ajustes —7 días por defecto— y reiniciar solo lo que corría; lo parado queda pendiente de arranque sin levantarse. Si reetiquetar falla, nada se anota ni se reinicia.
- Marca de revertida en tarjeta, fila y ficha, con el aviso honesto de que el temporizador nativo no obedece el bloqueo y la salida de quitar la política o parar el temporizador.
- Candidata bloqueada: la comprobación no la marca disponible ni avisa por webhook, la actualización global la excluye o bloquea dicha con la candidata nombrada, y el Update manual de tarjeta y la descarga de ficha `.image` avisan y piden confirmación expresa exacta.
- Descarte con plan exacto: reetiqueta la candidata como declarada si sigue en disco, sin reiniciar, limpia la anotación y libera la protección en limpieza. Caducar el plazo libera igual y la vuelta deja de ofrecerse.
- Limpieza completa la protección adelantada en el PR 5: solo protege la anotación vigente; descartada o caducada, anterior y candidata vuelven a ser huérfanas ofrecibles. Estado ilegible sigue bloqueando imágenes y caché dicho.
- Plan y ejecución de vuelta y descarte piden reautenticación reciente; registro por servicio sin contenido ni secretos y sin webhook de vuelta manual.
- Guía de vuelta atrás manual y panel habitable: botón desactivado con motivo si la anterior no está, caducó o el estado es ilegible.

## Capabilities

### Modified Capabilities

- `actualizaciones`: vuelta atrás manual, descarte, candidata bloqueada y confirmación expresa en Update manual.
- `ajustes`: revertida, bloqueo y caducidad en el estado; plazo mandando.
- `api-shell`: rutas de vuelta atrás y descarte tras la cerradura con reautenticación reciente.
- `limpieza`: protección solo vigente, liberada por descarte o caducidad.
- `modelo`: marca revertida y estado de vuelta atrás por servicio y tarjeta.
- `registros`: vuelta atrás y descarte registrados por servicio.
- `ui`: marca revertida, botón y diálogo con plan exacto en la ficha.

## Impact

Backend: puerto de reetiquetado, resolución compartida, trabajos de vuelta y descarte, bloqueo en comprobación y global, confirmación expresa en Update manual y protección vigente en limpieza. Frontend: marcas, sección de vuelta atrás en la ficha, diálogo con plan exacto y etiquetas en últimas acciones. Sin dependencias nuevas y sin tocar workflows. La puerta de release sigue abierta: vuelta atrás y descarte contra el Podman real de Lorenzo y limpieza sin ofrecer la anterior protegida entran en ella.

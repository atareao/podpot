# Proposal

## Why

La fase 3 cerró el panel que opera la casa entera, pero
todavía no enseña cuánto consume: ni puerto de
estadísticas, ni colector, ni canal, ni cifra de CPU o
memoria en tarjeta, servicio o externo. La especificación
pide consumo como dockrs, muestreado solo si se mira: cada
2 segundos con el panel abierto, ventana de 2 minutos,
colector dormido sin nadie mirando y primera lectura
inmediata al volver sin datos viejos como actuales. Es el
PR 1 de la fase 4: el backend aprende a medir y el panel
lo pinta en el PR 2. La puerta de release sigue abierta.

## What Changes

- Puerto de medición nuevo en `backend/src/podman/`,
  separado del inventario, del borrador y del descargador:
  una petición acotada por contenedor en marcha a las
  estadísticas de la API compat que ya se habla, con plazo
  corto, cuerpo acotado y doble para pruebas que entrega
  muestras fabricadas y puede fallar por contenedor o
  entero. Sin CLI de Podman en la imagen y sin exponer el
  socket fuera de la máquina.
- Colector único que duerme: con al menos un suscriptor
  del canal de consumo muestrea cada 2 segundos los
  contenedores en marcha del modelo —servicios y
  externos—, guarda 60 muestras por contenedor y por
  tarjeta, y tras 15 segundos sin suscriptores deja de
  muestrear y suelta la ventana. Al volver, la primera
  lectura es inmediata y la ventana nace vacía. La
  concurrencia de medición tiene tope de cuatro.
- Agregación honesta en backend: la tarjeta suma solo sus
  servicios con muestra y dice cuántos faltan; parado o
  fallido es ausencia con hueco, nunca cero; primera
  muestra con memoria inmediata y CPU pendiente hasta la
  segunda, enseñada como pendiente y no como cero.
- Canal SSE de consumo tras el gate y con las guardas de
  canal de la casa, instantánea al conectar y muestra
  nueva en cada ciclo. Capa Podman caída: el canal abre
  degradado con motivo y sin cifras inventadas, y el resto
  del panel sigue habitable. Suscriptor lento cerrado
  para que reconecte con instantánea fresca.
- Sin panel todavía: el README no vende consumo como
  hecho hasta el PR 2 y `AGENTS.md` anota el colector
  como backend hecho y panel pendiente.

## Capabilities

### New Capabilities

- `consumo`: puerto de medición, colector que duerme,
  ventana de 2 minutos, agregación por tarjeta honesta y
  degradado dicho.

### Modified Capabilities

- `api-shell`: ruta de stream de consumo bajo el gate y
  las guardas SSE.

## Impact

- Backend: puerto y cliente de medición con su doble,
  módulo de consumo con colector y agregación, canal SSE
  nuevo y estado compartido que lo lleva. Sin
  dependencias nuevas, sin base de datos y sin persistencia
  de muestras: la ventana vive en memoria y se suelta al
  dormir.
- Frontend: nada en este PR; las cifras y la gráfica son
  el PR 2.
- Fuera, con su fase: consumo en el panel y gráfica PR 2
  de esta fase; terminal PR 3 y 4; limpieza protegida
  PR 5; gobierno del auto-update, comprobación, vuelta
  atrás y Ajustes fase 5; despliegue completo y
  bilingüismo fase 6.

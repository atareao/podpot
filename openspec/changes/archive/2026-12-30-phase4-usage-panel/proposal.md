# Proposal

## Why

El PR 1 de la fase 4 dejó el colector midiendo en el
backend, pero el panel todavía no enseña ni una cifra: ni
CPU ni memoria en tarjeta, servicio o externo, ni la
gráfica de 2 minutos que la especificación pide con la
paridad de dockrs. Es el PR 2 de la fase 4: lo medido se
ve donde se mira la casa, y la suscripción del panel es
lo que despierta el colector y lo suelta al salir. La
puerta de release sigue abierta.

## What Changes

- Hook del canal de consumo en el molde de los canales
  de la casa: se suscribe al montar la pantalla principal
  —eso despierta el colector—, reemplaza la instantánea
  entera en cada evento sin reconciliar deltas, ignora
  eventos ilegibles y se cierra al desmontar, dejando
  dormir el colector tras su gracia. Al reconectar, la
  instantánea fresca sustituye a la vieja: ningún dato
  viejo se pinta como actual.
- Cifras de CPU y memoria por tarjeta, por servicio en
  su fila y en su ficha, y por externo contenedor en su
  zona, con la identidad del modelo como llave. Parcial
  de tarjeta con su conteo, ausencia con guion y motivo,
  primera CPU pendiente dicha como pendiente y degradado
  con el motivo del canal, sin ceros inventados.
- Gráfica de los últimos 2 minutos dibujada en casa con
  SVG propio, sin librería de gráficas: dos series —CPU
  y memoria—, hueco donde no hubo muestra, valores
  extremos en texto y resumen accesible con actual,
  máximo de la ventana y servicios que faltan. En la
  tarjeta y en la ficha de servicio; la fila y el externo
  llevan sus cifras sin gráfica que nadie leería a ese
  tamaño.
- `MetricasDelPanel` se queda y se reapunta su nombre
  visible: cuenta servicios por estado y no es consumo;
  con las cifras de consumo en cada tarjeta, los
  recuentos se titulan como recuentos para que nadie los
  confunda con CPU o memoria.
- Documentación en estado hecho: la guía del colector
  pasa a decir que el panel ya enseña cifras y gráfica,
  README EN/ES mueven el consumo a hecho sin vender
  terminal ni limpieza, y `AGENTS.md` actualiza su fila.

## Capabilities

### Modified Capabilities

- `consumo`: el panel enseña lo medido —cifras, gráfica,
  parciales, ausencias y degradado— y su suscripción es
  la que despierta y suelta el colector.
- `ui`: consumo en tarjeta, servicio, ficha y externos,
  y recuentos del panel titulados como recuentos.

## Impact

- Frontend: tipos del canal, hook de suscripción,
  componente de consumo con gráfica SVG propia, cifras
  en `PanelDelModelo` y su ficha, y cableado en la
  pantalla principal. Sin dependencias nuevas y sin peso
  nuevo en la primera carga.
- Backend: nada; el contrato del PR 1 se consume tal
  cual.
- Fuera, con su fase: terminal PR 3 y 4 de esta fase;
  limpieza protegida PR 5; gobierno del auto-update,
  comprobación, vuelta atrás y Ajustes fase 5;
  despliegue completo y bilingüismo fase 6.

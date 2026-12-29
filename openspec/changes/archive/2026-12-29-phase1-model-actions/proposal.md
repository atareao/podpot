# Proposal

## Why

El PR 3 de la fase 1 dejó el panel sobre el modelo con las acciones
de tarjeta en lote desactivadas con motivo: reutilizar el lote del
modelo anterior habría parado recursos compartidos por la puerta de
atrás. Este es el PR 4 de la fase 1 del plan `plans/PLAN-033.md`:
accionar respetando el grafo.

## What Changes

- Start, Stop y Restart de tarjeta solo sobre sus `.container`, en
  secuencia, con resultado por servicio y parcial dicho parcial.
  systemd tira de los recursos referenciados al arrancar; podpot no
  los acciona por su cuenta. Sin `ActionJob` completo: eso es fase 3.
- Acciones individuales de servicio y de recurso desde su ficha,
  sobre la identidad del modelo (nombre de archivo), con
  confirmación que lista tarjetas y servicios afectados cuando el
  recurso es compartido.
- Bloqueos con motivo escrito y sin ejecutar ni a medias: archivo
  con error, unidad no cargada o pendiente de daemon-reload,
  conflicto de nombre, referencia rota, ambigua o no soportada que
  impida actuar con seguridad, tarjeta propia protegida para Stop y
  reautenticación para reiniciar la propia. En una tarjeta, si un
  servicio está bloqueado no se acciona ninguno.
- Guarda reescrita sobre el modelo: solo se acciona lo descubierto
  en la raíz. Una unidad generada desde otra ruta se contesta como
  no encontrada aunque systemd la conozca, igual en la ruta vieja de
  acciones y en la de logs mientras convivan.
- Registro de cada acción en el journal con actor, tarjeta o
  recurso, acción y resultado por elemento, sin contenido ni
  secretos.
- El panel reactiva las acciones de tarjeta con confirmación de
  Stop que lista los servicios y dice qué recursos compartidos se
  respetan, y enseña el resultado por servicio sin resumir éxito
  cuando fue parcial.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `modelo`: qué discrepancias bloquean actuar y resultado por
  elemento de las acciones de tarjeta y entidad.
- `systemd-dbus`: la guarda de acciones pasa de Quadlet reconocida
  a descubierto en la raíz.
- `api-shell`: rutas de acción del modelo y guarda nueva en las
  rutas viejas de acción y logs.
- `ui`: acciones de tarjeta reactivadas con confirmación y
  resultado por servicio; confirmación de recurso compartido.

## Impact

- Backend: módulo de acciones del modelo, rutas nuevas tras el gate
  y la guarda CSRF, guarda de raíz en acción y logs viejos, doble
  fake con registro de acciones ejecutadas por unidad.
- Frontend: cliente de acciones del modelo, tarjeta y fichas con
  confirmaciones, página con resultado por servicio y reautenticación
  conservada.
- Fuera: Down, Build y Update no nacen aquí; logs siguen de Podman;
  crear sigue con el formulario viejo hasta el PR 5; el modelo
  anterior se retira en el PR 6.

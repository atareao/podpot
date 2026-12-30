# Tasks

## 1. Change y plan del repo

- [x] 1.1 Change de OpenSpec antes que el código, con
  deltas de consumo y api-shell.
- [x] 1.2 Plan de la fase 4 en `plans/PLAN-036.md` con el
  PR 1 en curso y la puerta de release abierta.

## 2. Puerto de medición

- [x] 2.1 Puerto `MedidorPodman` con contadores crudos y
  doble que entrega muestras fabricadas por contenedor,
  puede fallar por contenedor o entero y cuenta pedidos
  y concurrencia.
- [x] 2.2 Cliente real sobre la API compat: una petición
  acotada por contenedor, plazo corto, cuerpo acotado,
  parseo tolerante a campos ausentes y memoria sin caché
  inactiva cuando la respuesta la trae.
- [x] 2.3 Tests del cliente contra socket de mentira:
  ruta pedida, forma de respuesta, memoria, límite,
  previa utilizable y fallo dicho sin ruta del socket.

## 3. Colector y agregación

- [x] 3.1 Módulo de consumo: objetivos desde la
  instantánea del modelo, colector único que duerme con
  gracia de 15 segundos, ventana de 60, primera lectura
  inmediata y suscriptor lento cerrado al reconectar.
- [x] 3.2 Agregación por tarjeta con parcial y conteo,
  ausencia de parado o fallido sin cero, primera CPU
  pendiente y degradado por elemento y de capa.
- [x] 3.3 Tests con esperas por condición: sin
  suscriptores cero peticiones, al volver ventana vacía,
  concurrencia máxima de cuatro, parcial honesto y capa
  caída sin cifras.

## 4. Canal y estado

- [x] 4.1 `GET /api/v1/usage/stream` en la mitad de
  canales, tras el gate y con guardas SSE, instantánea al
  conectar y apagado ordenado que cierra flujo y tarea.
- [x] 4.2 Estado compartido con colector y medidor,
  composición en el binario y dobles en el entorno de
  pruebas.
- [x] 4.3 Tests de ruta: disponible con instantánea,
  método no permitido y sin sesión en modo OIDC sin
  despertar el colector.

## 5. Documentación y cierre del PR

- [x] 5.1 Guía del colector en `docs/`, `AGENTS.md` con
  backend hecho y panel pendiente, y README sin vender
  consumo como hecho hasta el PR 2.
- [x] 5.2 Specs fundidas, plan del repo actualizado y
  change archivado.
- [ ] 5.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

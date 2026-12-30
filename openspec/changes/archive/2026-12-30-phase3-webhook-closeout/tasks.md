# Tasks

## 1. Change y configuración

- [x] 1.1 Change de OpenSpec antes que el código, con
  deltas de alertas, config, systemd-dbus y registros.
- [x] 1.2 `PODPOT_WEBHOOK_URL` opcional en configuración:
  ausente apaga, vacía o inválida es error de arranque que
  nombra la variable sin publicar su valor, y el volcado
  de arranque solo dice activado o ausente.

## 2. Webhook

- [x] 2.1 Módulo de webhook: evento con payload de claves
  fijas, detector de transiciones sobre instantáneas y
  puerto de envío con doble.
- [x] 2.2 Envío real con plazo corto y un reintento,
  fallo registrado sin bucle y desenlace en el registro
  de acciones sin la URL.
- [x] 2.3 Fan-out extendido solo con webhook: siembra
  inicial sin avisar, comparación en cada aviso y envío
  fuera del camino de los avisos al modelo.
- [x] 2.4 Tests: fallida y recuperación una vez, inicial
  sin aviso, sin URL cero llamadas, receptor caído sin
  bucle, payload sin secretos y estado desconocido que no
  fabrica transiciones.

## 3. Retirada del vigilante de jobs

- [x] 3.1 Fuera puerto, tipos, escucha de señales de job
  y canal del doble; la espera del job propio al accionar
  intacta.
- [x] 3.2 Barrido de restos: textos que prometan logs por
  Podman, acción síncrona o webhook como no hecho.

## 4. Cierre de la fase

- [x] 4.1 Guía del webhook, ejemplo con la variable
  comentada y mudanza a Ajustes anunciada para la fase 5.
- [x] 4.2 README EN/ES y `AGENTS.md` en estado hecho con
  lo que falta nombrado por fase.
- [x] 4.3 Plan archivado como `PLAN-035-ARCHIVED.md` con
  criterios comprobados y puerta de release abierta, y
  guardas de la fase en la comprobación de publicación
  con prueba negativa.
- [x] 4.4 Specs fundidas y change archivado.
- [ ] 4.5 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

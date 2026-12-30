# Tasks

## 1. Puerto y cliente de terminal

- [x] 1.1 Puerto de terminal en `backend/src/podman/`
      con abrir, enviar, recibir, redimensionar y
      cerrar, error tipado sin shell, parado y no
      disponible, y tamaño con cotas.
- [x] 1.2 Cliente real sobre exec de la API compat por
      el socket: sonda de shell en orden fijo, creación
      con tty y entorno mínimo, arranque secuestrado
      sobre conexión propia, redimensionado, inspección
      y retirada con forzado al cerrar.
- [x] 1.3 Doble de pruebas con eco, fallos programados
      de sin shell, parado y socket caído, y conteo de
      sesiones abiertas y cerradas.
- [x] 1.4 Tests del cliente contra un Podman de
      mentira sobre socket unix que habla el protocolo
      fijado, incluida la sonda y la retirada.

## 2. Ruta WebSocket y límites

- [x] 2.1 Registro de sesiones en el estado: una por
      servicio, cuatro en total, reserva antes de crear
      el exec y liberación al caer la guarda.
- [x] 2.2 Ruta en su mitad del router con gate, Host,
      Origin y reautenticación antes de aceptar;
      identidad resuelta contra el modelo y rechazos
      tipados antes del upgrade.
- [x] 2.3 Puente de mensajes con topes en ambas
      direcciones, redimensionado de control, eventos
      `ready` y `closed`, muerte al cerrar el WebSocket
      y cierre dicho si el contenedor se para a mitad.
- [x] 2.4 Registro de apertura y rechazos sin tecleo,
      con etiqueta en llano en últimas acciones.
- [x] 2.5 Tests de ruta: eco, redimensionado, cierre,
      reautenticación, parado, desconocido, propio,
      sin shell, segunda sesión, quinta sesión, parado
      a mitad y registro sin contenido.

## 3. Documentación y cierre

- [x] 3.1 Guía de la terminal en backend en estado
      hecho sin vender el panel del PR 4, con lo que
      queda por probar contra Podman real.
- [x] 3.2 README EN/ES, `AGENTS.md` y
      `plans/PLAN-036.md` actualizados: PR 2 fusionado
      en el #105 y PR 3 hecho en local.
- [x] 3.3 Specs fundidas en `terminal`, `api-shell` y
      `registros`, y change archivado.
- [x] 3.4 Verificación local completa: rustfmt,
      clippy, tests de librería sin el bloque lento,
      integración `arranque`, `git diff --check` y
      publicación.
- [ ] 3.5 `openspec validate --strict` si la
      herramienta existe en la máquina.

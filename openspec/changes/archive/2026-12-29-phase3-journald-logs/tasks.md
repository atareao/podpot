# Tasks

## 1. Especificación

- [x] 1.1 Change `phase3-journald-logs` con proposal, design, tasks y deltas de `registros`, `api-shell`, `ui`, `config` y `deploy` escritos antes que el código
- [x] 1.2 `plans/PLAN-035.md` creado con la fase 3 y el PR 1 en curso

## 2. Backend

- [x] 2.1 Configuración de journal: `PODPOT_JOURNALCTL` y `PODPOT_JOURNAL_DIRS` con errores que nombran la variable y volcado de arranque
- [x] 2.2 Puerto de journald por CLI canónica con doble: cola, cursor, degradado con motivo y montaje, sin shell y con topes
- [x] 2.3 Hub por tarjeta: lector compartido, anillo en líneas y bytes, secuencia y reanudación, reinicio dicho, apagado tras la gracia y líneas de acción
- [x] 2.4 API de flujo por tarjeta tras el gate con guardas SSE; ruta por entidad retirada; tarjeta desconocida sin abrir flujo
- [x] 2.5 Retirada de la fuente Podman: cliente por socket, demultiplexado y errores viejos fuera

## 3. Panel

- [x] 3.1 Hook de registros de tarjeta con estado del journal, reinicio y tope; tipos espejo de la línea nueva
- [x] 3.2 Visor de tarjeta con filtro por servicio, búsqueda, descarga de lo visible, marca de `LogDriver=` y degradado dicho; abrir desde servicio filtrado
- [x] 3.3 Botón de logs en la tarjeta y en su ficha; un solo visor

## 4. Imagen, ejemplo y documentación

- [x] 4.1 Herramienta de journal en la imagen de runtime, medida, y ejemplo con montajes de journal comentados e identidad propia corregida
- [x] 4.2 Guía de logs de journald, nota de histórico en la de registros por Podman, README EN/ES y `AGENTS.md` en estado hecho del PR

## 5. Tests y cierre

- [x] 5.1 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [ ] 5.2 `openspec validate phase3-journald-logs --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 5.3 Archivar el change fundiendo los deltas en `openspec/specs/` y `plans/PLAN-035.md` con el PR 1 hecho

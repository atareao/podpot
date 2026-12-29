# Tasks

## 1. Especificación

- [x] 1.1 Change `phase2-safe-save` con proposal, design, tasks y deltas de `editor`, `config`, `modelo` y `api-shell` escritos antes que el código
- [x] 1.2 `plans/PLAN-034.md` creado con la fase 2 entera y este PR como primero

## 2. Backend

- [x] 2.1 Puerto del generador con implementación real por CLI en contexto, doble de tests y estado no alcanzable declarado
- [x] 2.2 Copias previas con manifiesto, permisos cerrados, retención de 20 y 90 días y listado por archivo
- [x] 2.3 Pipeline de guardado seguro: huella y conflicto, validación, copia, atómico, recarga sin reiniciar, sin-cambios y recarga fallida con copia
- [x] 2.4 API de contenido de Quadlets con abrir, guardar, copias y restaurar tras gate, CSRF y reautenticación delicada
- [x] 2.5 Marca de cambio pendiente de aplicar en el modelo con fecha de arranque, afectadas y desconocido honesto
- [x] 2.6 Configuración del generador y de copias, ejemplo con montajes mínimos comentados y guía sin generador

## 3. Tests y cierre

- [x] 3.1 Tests del plan: válido guarda y no reinicia, rechazado no toca, sin generador bloquea, conflicto, copias y retención, restaurar, recarga fallida, marca pendiente y contrato HTTP
- [x] 3.2 Verificación local con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`
- [x] 3.3 `plans/PLAN-034.md` actualizado con el estado del PR
- [ ] 3.4 `openspec validate phase2-safe-save --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 3.5 Archivar el change fundiendo los deltas en `openspec/specs/`

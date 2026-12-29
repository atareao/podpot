# Tasks

## 1. Especificación

- [x] 1.1 Change `phase1-closeout` con proposal, design, tasks y deltas de `api-shell`, `unidades-en-vivo`, `systemd-dbus`, `ui`, `registros` y `autenticacion` escritos antes que el código

## 2. Backend

- [x] 2.1 Retirar la API vieja de unidades y su canal; logs sobre la identidad del modelo por nombre de archivo
- [x] 2.2 Retirar `quadlet/groups.rs` y `quadlet/stack.rs`; `groups.toml` deja de leerse en cualquier sitio
- [x] 2.3 Puerto de systemd sin listado viejo y fan-out sin canal de instantáneas de unidades

## 3. Panel

- [x] 3.1 Retirar componentes, hooks y cliente de la API vieja sin consumidor
- [x] 3.2 Tipo interno de unidad sin campo `stack` e identidad siempre el nombre de archivo, sin *fallback*

## 4. Documentación y cierre

- [x] 4.1 Guía de migración de stacks a etiquetas y README bilingüe con el modelo nuevo como estado real
- [x] 4.2 `AGENTS.md` en estado hecho con las trampas del modelo, nota histórica en lo superado y comprobación de publicación ampliada
- [x] 4.3 `plans/PLAN-033.md` archivado con checklist cerrado y puerta de release anotada como abierta
- [x] 4.4 Búsqueda en el árbol: sin `groups.toml` leído, sin campo `stack` de unidad y sin agrupación por prefijo en código ni OpenSpec vigente
- [ ] 4.5 `openspec validate phase1-closeout --strict` si la herramienta existe
- [x] 4.6 Archivar el change fundiendo los deltas en `openspec/specs/`

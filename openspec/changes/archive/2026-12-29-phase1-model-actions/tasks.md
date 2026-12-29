# Tasks

## 1. Especificación

- [x] 1.1 Change `phase1-model-actions` con proposal, design, tasks y deltas de `modelo`, `systemd-dbus`, `api-shell` y `ui` escritos antes que el código

## 2. Backend

[x] ] 2.1 Acciones de tarjeta solo sobre `.container`, en secuencia, con resultado por servicio y parcial dicho parcial
[x] ] 2.2 Acciones individuales de servicio y recurso por identidad del modelo
[x] ] 2.3 Bloqueos con motivo y sin ejecutar: archivo con error, unidad no cargada, conflicto, referencia insegura, propia protegida y reautenticación
[x] ] 2.4 Guarda de raíz en acciones y logs: unidad de otra ruta como no encontrada
[x] ] 2.5 Registro en journal por elemento con actor, objetivo, acción y resultado

## 3. Panel

[x] ] 3.1 Acciones de tarjeta reactivadas con confirmación de Stop que lista servicios y compartidos respetados
[x] ] 3.2 Confirmación de recurso compartido con tarjetas y servicios afectados
[x] ] 3.3 Resultado por servicio enseñado sin resumir éxito parcial; reautenticación conservada

## 4. Tests y cierre

[x] ] 4.1 Tests del plan: compartido intacto en Stop y Start, parcial por servicio, bloqueos sin llamadas en el doble, fuera de raíz y afectados listados
[x] ] 4.2 `plans/PLAN-033.md` actualizado con el estado del PR
- [ ] 4.3 `openspec validate phase1-model-actions --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
[x] ] 4.4 Archivar el change fundiendo los deltas en `openspec/specs/`

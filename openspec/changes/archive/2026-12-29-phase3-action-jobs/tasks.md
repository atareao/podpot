# Tasks

## 1. Especificación

- [x] 1.1 Change `phase3-action-jobs` con proposal, design, tasks y deltas de `progreso-de-trabajos`, `modelo`, `api-shell`, `ui` y `registros` escritos antes que el código
- [x] 1.2 `plans/PLAN-035.md` con el PR 2 en curso

## 2. Backend

- [x] 2.1 Entidad `ActionJob` y registro en memoria acotado: ventana de 100, salida acotada, estados y desenlace por elemento
- [x] 2.2 Planificador con serialización por claves, límite global de cuatro y cancelación solo en cola
- [x] 2.3 Start, Stop y Restart de tarjeta, servicio y recurso como trabajos: preflight entero antes de nacer, bloqueo sin trabajo, salida en el hub y registro por elemento
- [x] 2.4 API: `202` con el trabajo, consulta por identificador, cancelación en cola y canal con instantánea y cambios; fuera las transiciones del job de systemd como contrato

## 3. Panel

- [x] 3.1 Tipos y cliente del trabajo; hook de trabajos con instantánea y reemplazo por identificador
- [x] 3.2 Progreso por tarjeta y por servicio desde el trabajo, en cola dicho con su cancelar y aviso de desenlace al terminar
- [x] 3.3 Aplicar cambio pendiente esperando cada trabajo, sin resumir parcial

## 4. Documentación

- [x] 4.1 Guía de trabajos de acción, nota de histórico en la de progreso por job, README EN/ES y `AGENTS.md` en estado hecho del PR

## 5. Tests y cierre

- [x] 5.1 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [ ] 5.2 `openspec validate phase3-action-jobs --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 5.3 Archivar el change fundiendo los deltas en `openspec/specs/` y `plans/PLAN-035.md` con el PR 2 hecho

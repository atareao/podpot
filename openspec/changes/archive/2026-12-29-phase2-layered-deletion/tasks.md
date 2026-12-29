# Tasks

## 1. Especificación

- [x] 1.1 Change `phase2-layered-deletion` con proposal, design, tasks y deltas de `editor`, `modelo`, `ui` y `api-shell` escritos antes que el código

## 2. Backend

- [x] 2.1 Puerto de borrado de Podman separado del inventario: volumen, red e imagen por la API, sin forzado, con cliente sobre el socket y doble que registra y puede fallar
- [x] 2.2 Plan de borrado resuelto contra el modelo: archivos con huella, unidades a parar, conservados con compartidos, objeto real y bloqueos con quién usa el recurso
- [x] 2.3 Ejecución por capas con preflight entero: parar con resultado por servicio, copias de todos, borrar archivos, una recarga y objeto real solo con casilla y nombre de volumen escrito; parcial dicho por capas
- [x] 2.4 API de plan y ejecución de tarjeta, servicio y recurso con reautenticación también en el plan, tarjeta propia protegida y registro por capa sin contenido; retirada del `DELETE` genérico

## 3. Frontend

- [x] 3.1 Tipos y cliente del borrado por capas con plan, ejecución y detalle de bloqueo o parcial
- [x] 3.2 Diálogo de confirmación exacta en el panel para servicio, tarjeta y recurso: lista de archivos, unidades, conservados y objeto real, casilla sin marcar y nombre de volumen escrito
- [x] 3.3 Avisos de desenlace por capas en la página de unidades y reautenticación sin reejecutar solo; fuera la confirmación genérica

## 4. Tests y cierre

- [x] 4.1 Tests del plan: servicio en marcha para, borra, recarga, conserva y copia; Stop fallido no borra; tarjeta con recurso compartido lo conserva vivo; recurso referenciado también por nombre crudo bloqueado diciendo quién; recurso sin casilla solo archivo, con casilla archivo y objeto, volumen sin nombre exacto bloqueado en servidor; objeto que Podman se niega parcial por capas; tarjeta propia bloqueada y sin reautenticación nada se toca
- [x] 4.2 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [x] 4.3 `plans/PLAN-034.md`, tabla de estado de `AGENTS.md`, guía del editor y README actualizados
- [x] 4.4 `openspec validate phase2-layered-deletion --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 4.5 Archivar el change fundiendo los deltas en `openspec/specs/`

# Tasks

## 1. Especificación

- [x] 1.1 Change `phase2-move-rename` con proposal, design, tasks y deltas de `editor`, `modelo`, `ui` y `api-shell` escritos antes que el código

## 2. Backend

- [x] 2.1 Reescritor conservador de la etiqueta: sustituir, añadir y quitar solo la línea de `podpot.stack` en `[Container]`, byte a byte en el resto, con bloqueos dichos
- [x] 2.2 Validación de conjunto en el puerto del generador: un contexto con todos los candidatos y bloque de unidad exigido por candidato
- [x] 2.3 Pipeline múltiple: plan por huellas, conflicto sin escribir ninguno, copias de todos, escritura atómica, una recarga y parcial restaurado y dicho
- [x] 2.4 API de plan y ejecución de mover y renombrar resuelta contra el modelo, con reautenticación, tarjeta propia protegida y registro sin contenido

## 3. Frontend

- [x] 3.1 Tipos y cliente de mover y renombrar con plan, ejecución y detalle de bloqueo o parcial
- [x] 3.2 Diálogos de mover servicio y renombrar tarjeta en el panel: destino existente, nuevo o tarjeta propia, lista exacta, unión dicha y confirmación
- [x] 3.3 Avisos de desenlace en la página de unidades y reautenticación sin reejecutar solo

## 4. Tests y cierre

- [x] 4.1 Tests del plan: byte a byte salvo la etiqueta, sin etiqueta gana la suya, quitar deja tarjeta propia, validación de todos antes de escribir ninguno, parcial restaurado con lista, nombre inválido, etiqueta repetida y sin generador bloquean sin tocar disco, sin reinicios y con reautenticación
- [x] 4.2 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [x] 4.3 `plans/PLAN-034.md`, tabla de estado de `AGENTS.md`, guía del editor y README actualizados
- [ ] 4.4 `openspec validate phase2-move-rename --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 4.5 Archivar el change fundiendo los deltas en `openspec/specs/`

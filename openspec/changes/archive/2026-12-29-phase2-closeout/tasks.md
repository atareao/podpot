# Tasks

## 1. Especificación

- [x] 1.1 Change `phase2-closeout` con proposal, design, tasks y delta de `editor` escritos antes que el código

## 2. Retirada de restos

- [x] 2.1 La lectura de la definición deja de ser borrador: nombre de definición leída, sin deserialización ni resolvedores de escritura, ficha intacta
- [x] 2.2 Búsqueda en el árbol sin aviso provisional, sin `unmodelled_content`, sin escritura por campos modelados y sin borrado genérico en código, specs vigentes, README ni `AGENTS.md`

## 3. Documentación en estado hecho

- [x] 3.1 `AGENTS.md` con la fase 2 cerrada, filas en estado hecho y trampas nuevas escritas
- [x] 3.2 README EN/ES con la fase 2 cerrada y limitaciones con su fase; guía del editor contrastada; notas de histórico donde falten
- [x] 3.3 Documento de cierre de la fase y `plans/PLAN-034.md` archivado con checklist cerrado, criterios comprobados y puerta de release abierta
- [x] 3.4 Comprobación de publicación ampliada con guardas de la fase y prueba negativa

## 4. Tests y cierre

- [x] 4.1 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [ ] 4.2 `openspec validate phase2-closeout --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 4.3 Archivar el change fundiendo el delta en `openspec/specs/`

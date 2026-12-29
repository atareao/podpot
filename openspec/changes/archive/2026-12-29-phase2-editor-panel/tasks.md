# Tasks

## 1. Especificación

- [x] 1.1 Change `phase2-editor-panel` con proposal, design, tasks y deltas de `editor`, `quadlet-creation`, `quadlet-edition`, `ui` y `api-shell` escritos antes que el código

## 2. Backend

- [x] 2.1 Crear por la API de contenido y estado del generador consultable, con reautenticación delicada y registro sin contenido
- [x] 2.2 Quadlet propia editable: la guarda sale de guardar, crear y restaurar y se queda en borrar; abrir publica si es la propia
- [x] 2.3 Retirada de la escritura tipada: fuera `POST` y `PATCH /api/v1/quadlets`, render, validación de campos y guarda `unmodelled_content` con su código

## 3. Frontend

- [x] 3.1 Cliente y tipos del editor, detalle del error conservado y tipos del modelo con marca pendiente
- [x] 3.2 Página de editor en ruta diferida con resaltado propio, números de línea, desenlaces dichos, conflicto con diferencia y borrador de reautenticación
- [x] 3.3 Creación con tres caminos que termina en editor con plantilla, sin aviso provisional ni formulario tipado
- [x] 3.4 Panel: editar abre el editor también con archivo inválido y propia editable, marca pendiente con botón de aplicar y copias previas en la ficha con restaurar
- [x] 3.5 Retirada de `FormularioDeCreacion` y de la edición tipada en la página principal, con tests sustituidos

## 4. Tests y cierre

- [x] 4.1 Tests del plan: guardar válido marca pendiente y no reinicia, no valida conserva texto, conflicto con diferencia, sin generador solo lectura, tres caminos con plantilla, reautenticación con borrador y propia editable con borrado bloqueado
- [x] 4.2 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [x] 4.3 `plans/PLAN-034.md` y tabla de estado de `AGENTS.md` actualizados
- [ ] 4.4 `openspec validate phase2-editor-panel --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 4.5 Archivar el change fundiendo los deltas en `openspec/specs/`

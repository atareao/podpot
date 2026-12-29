# Tasks

## 1. Especificación

- [x] 1.1 Change `phase2-referenced-files` con proposal, design, tasks y deltas de `editor`, `modelo`, `ui` y `api-shell` escritos antes que el código

## 2. Backend

- [x] 2.1 Modelo: resolución enseñable de referencias de archivo con expansión de `%h`, `~` y relativos, ruta real, editable o motivo, montaje que falta y fecha para la marca pendiente
- [x] 2.2 Pipeline de referenciado: abrir, guardar, copias y restaurar sobre el destino real con huella, conflicto, copia y atomicidad, sin generador ni recarga
- [x] 2.3 API por entidad, clave y valor declarados, con reautenticación también al abrir y registro sin contenido; lo no declarado se rechaza sin leerlo

## 3. Frontend

- [x] 3.1 Tipos y cliente del referenciado, y tipos del modelo con la resolución enseñable
- [x] 3.2 Ficha con referencias de archivo accionables: abrir, enlace al Quadlet destino, motivo y montaje si no
- [x] 3.3 Editor en modo referenciado con ruta real, copias, conflicto, borrador de reautenticación y sin solo lectura por generador

## 4. Tests y cierre

- [x] 4.1 Tests del plan: accesible y secreto con copia y conflicto sin filtrar contenido, fuera de montaje con montaje exacto, especificador no expandible, enlace al destino con permisos, reauth al abrir y guardar, pendiente sin recarga y ruta arbitraria rechazada
- [x] 4.2 Verificación local: backend con toolchain 1.97 por bloques, formato, clippy, publicación y `git diff --check`; frontend a CI por falta de pnpm
- [x] 4.3 `plans/PLAN-034.md`, tabla de estado de `AGENTS.md`, guía del editor y README actualizados
- [ ] 4.4 `openspec validate phase2-referenced-files --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 4.5 Archivar el change fundiendo los deltas en `openspec/specs/`

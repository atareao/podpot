# Tasks

## 1. Especificación

- [x] 1.1 Change `phase1-creation-page` con proposal, design, tasks y deltas de `quadlet-creation`, `quadlet-edition` y `ui` escritos antes que el código

## 2. Backend

- [x] 2.1 Cinco tipos gobernados: `.image` y `.build` creables y editables en campos mínimos, `.pod` fuera de crear y editar con motivo
- [x] 2.2 Borrador tipado con etiqueta `podpot.stack` y referencias por archivo; nombres de tarjeta y servicio validados antes de tocar disco
- [x] 2.3 Conflicto de nombre bloqueado sin pisar; nada se arranca al crear

## 3. Panel

- [x] 3.1 Página propia de creación con tres caminos y plantillas mínimas precargadas, dicha provisional sin vender formulario por editor
- [x] 3.2 Atajos desde tarjeta y recursos; página principal sin formulario siempre visible
- [x] 3.3 Errores enseñados y vuelta a la tarjeta creada sin inventar estado

## 4. Tests y cierre

- [x] 4.1 Tests del plan: tres caminos con etiqueta cuando toca y sin arrancar, pod rechazado, image y build creados, nombre en uso sin pisar, edición etiquetada conserva etiqueta y referencias, clave no modelada bloqueada
- [x] 4.2 `plans/PLAN-033.md` y tabla de estado de `AGENTS.md` actualizados
- [ ] 4.3 `openspec validate phase1-creation-page --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 4.4 Archivar el change fundiendo los deltas en `openspec/specs/`

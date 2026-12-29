# Tasks

## 1. Especificación

- [x] 1.1 Change `phase1-cards-panel` con proposal, design, tasks y delta de `ui` escritos antes que el código

## 2. Cliente del modelo

- [x] 2.1 Tipos del modelo en `frontend/src/types/modelo.ts`, espejo de la instantánea del backend
- [x] 2.2 Cliente `GET /api/v1/model` y hook con canal SSE `model` que reemplaza la caché; mutaciones existentes invalidando también el modelo
- [x] 2.3 Filtrado puro búsqueda/tipo/estado sobre la instantánea, con tests

## 3. Panel nuevo

- [x] 3.1 Tarjetas por etiqueta y propia, estado agregado, servicios, referencias a recursos, discrepancias explicadas y tarjeta propia señalada
- [x] 3.2 Ficha de servicio y de recurso con tres verdades, tres nombres, imagen, `AutoUpdate=` declarada, referencias y enlaces entre fichas
- [x] 3.3 Zona de recursos con quién los usa, compartido y sin uso; zona de externos sin acciones; no soportados visibles con motivo
- [x] 3.4 Filtros en una línea y capas degradadas enseñadas sin romper el panel
- [x] 3.5 Acciones individuales conservadas; lote de tarjeta desactivado con motivo hasta el PR 4 y demás bloqueos dichos sin fingir

## 4. Página y tests

- [x] 4.1 Página principal consumiendo el modelo, conservando creación, edición, borrado, logs, reautenticación y guardas actuales
- [x] 4.2 Tests de frontend: tarjeta etiquetada y propia, recurso compartido, externos sin acciones, discrepancia visible, filtros en una línea, lote desactivado con motivo y capa degradada
- [x] 4.3 Tests de página, en vivo y progreso adaptados al modelo sin perder la cobertura de reautenticación y guardas

## 5. Cierre

- [x] 5.1 `plans/PLAN-033.md` actualizado con el estado del PR
- [ ] 5.2 `openspec validate phase1-cards-panel --strict` si la herramienta existe (no existe en esta máquina: sin marcar)
- [x] 5.3 Archivar el change fundiendo el delta en `openspec/specs/`

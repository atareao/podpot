# Tasks

## 1. Especificación

- [x] 1.1 Change `phase0-publication-baseline` con proposal, design, tasks y delta de `deploy` escritos antes que el código

## 2. Licencia y versión

- [x] 2.1 `LICENSE` MIT, Lorenzo Carbonell, 2026
- [x] 2.2 Versión `0.3.1` alineada en Cargo, Cargo.lock, frontend y vampus, con MIT en frontend y reemplazo vampus para `frontend/package.json`

## 3. Publicación y CI

- [x] 3.1 `scripts/check-publication.sh` y receta `publication-check` en `.justfile`
- [x] 3.2 CI con publicación, imagen sin push y Rust 1.97 fijado
- [x] 3.3 Guardas de release: coherencia previa, tag destino inexistente y breaking a minor mientras la mayor sea 0

## 4. Documentación honesta

- [x] 4.1 README en inglés y `README.es.md` enlazados, con estado real y limitaciones
- [x] 4.2 `AGENTS.md` reescrito: estado actual frente a objetivo, spike y trampas conservados
- [x] 4.3 Notas de documento histórico en los docs superados
- [x] 4.4 `plans/PLAN-032.md` con los PR de la fase 0 y su estado

## 5. Retirada de ejemplos inseguros

- [x] 5.1 Retirar `compose.yaml`
- [x] 5.2 Retirar el directorio literal `$HOME`

## 6. Verificación y cierre

- [x] 6.1 `scripts/check-publication.sh` en verde y prueba negativa en copia temporal
- [x] 6.2 `git diff --check` y búsqueda de compose u OIDC opcional como vía vigente
- [ ] 6.3 `just check-all`, `just publication-check`, `just justfile-check` y job de imagen en verde en CI o en la máquina de Lorenzo
- [x] 6.4 Archivar el change y actualizar `plans/PLAN-032.md`

# Tasks

## 1. Especificación

- [x] 1.1 Change `remove-sqlite` con proposal, design, tasks y deltas de `persistencia`, `config`, `api-shell`, `quadlet-creation`, `quadlet-edition` y `deploy` escritos antes que el código

## 2. Retirada de la base

- [x] 2.1 Fuera `backend/src/db.rs` y `backend/migrations/`
- [x] 2.2 Fuera `sqlx` de `backend/Cargo.toml` y `backend/Cargo.lock`
- [x] 2.3 `lib.rs`, `main.rs` y `state.rs` sin pool ni cierre de pool
- [x] 2.4 `config.rs` sin `database_url`; `DATABASE_URL` presente es error que la nombra sin publicar su valor

## 3. Registro en journal

- [x] 3.1 Servicio de Quadlets sin registro en base; éxito por archivo y daemon-reload
- [x] 3.2 API de Quadlets y acciones de unidad registran evento estructurado con actor `sub` si hay sesión, sin contenido ni secretos
- [x] 3.3 Fuera la variante de error de persistencia y su traducción HTTP

## 4. Despliegue y documentación

- [x] 4.1 `Containerfile` sin migraciones, directorio de datos ni comentarios de SQLite
- [x] 4.2 `.justfile` sin variables ni recetas de base de datos; `dev` y `run` sin `DATABASE_URL` ni volumen de estado
- [x] 4.3 Nota histórica en `docs/unificar-error-persistencia.md`
- [x] 4.4 `plans/PLAN-032.md` con PR 1 hecho y PR 2 en curso

## 5. Tests y cierre

- [x] 5.1 Tests de configuración sin y con `DATABASE_URL`
- [x] 5.2 Tests de servicio y API sin pool
- [x] 5.3 Test de proceso: arranca sin base, no crea archivo de base y apaga limpio con SIGTERM
- [x] 5.4 Búsqueda sin `sqlx`, `SqlitePool`, `DATABASE_URL` como requisito, migraciones ni `podpot_data` en código, Containerfile, justfile y OpenSpec vigente
- [x] 5.5 `bash scripts/check-publication.sh` y `git diff --check` en verde
- [ ] 5.6 `just check`, `just doc` y `just check-all` en verde en CI o en la máquina de Lorenzo
- [x] 5.7 Archivar el change retirando la capacidad `persistencia`

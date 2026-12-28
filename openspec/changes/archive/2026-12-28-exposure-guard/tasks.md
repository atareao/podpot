# Tasks

## 1. Especificación

- [x] 1.1 Change `exposure-guard` con proposal, design, tasks y deltas de `config`, `autenticacion` y `deploy` escritos antes que el código

## 2. Cerradura de configuración

- [x] 2.1 Variables `PODPOT_ALLOWED_USERS`, `PODPOT_ALLOWED_GROUPS`, `PODPOT_ALLOWED_HOSTS`, `PODPOT_OIDC_CLIENT_SECRET_FILE` y `PODPOT_SECRET_FILE` en `config.rs`
- [x] 2.2 Validación cruzada bind/OIDC: sin OIDC solo loopback; OIDC exige lista permitida también en loopback; fuera de loopback exige hosts, redirect HTTPS permitido y secretos por archivo
- [x] 2.3 Parseo de listas y hosts sin entradas vacías ni comodines, con deduplicación
- [x] 2.4 Issuer y redirect como URL absolutas sin credenciales ni fragmento, con las excepciones loopback de desarrollo
- [x] 2.5 Lectura acotada de secretos por archivo en `secret.rs` y conflicto entorno/`_FILE`
- [x] 2.6 Volcado de arranque con modo, hosts y conteos, sin usuarios ni secretos

## 3. Entornos y documentación

- [x] 3.1 `test_support.rs` con lista permitida coherente en los entornos OIDC
- [x] 3.2 Test de proceso: fuera de loopback sin OIDC no arranca; en loopback sin OIDC sí
- [x] 3.3 README y README.es.md con la cerradura como estado actual
- [x] 3.4 `AGENTS.md` y `plans/PLAN-032.md` actualizados (PR 2 hecho, PR 3 en curso)

## 4. Tests y cierre

- [x] 4.1 Matriz de configuración: binds, OIDC parcial, lista, hosts, redirect y secretos
- [x] 4.2 Los errores no contienen valores de secreto ni la lista completa
- [x] 4.3 rustfmt 1.97 `--check` en los `.rs` tocados, `bash scripts/check-publication.sh` y `git diff --check` en verde
- [ ] 4.4 `openspec validate exposure-guard --strict` si la herramienta existe
- [x] 4.5 Archivar el change fundiendo los deltas en `openspec/specs/`

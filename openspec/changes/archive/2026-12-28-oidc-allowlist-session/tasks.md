# Tasks

## 1. Especificación

- [x] 1.1 Change `oidc-allowlist-session` con proposal, design, tasks y deltas de `autenticacion`, `api-shell` y `ui` escritos antes que el código

## 2. Lista permitida

- [x] 2.1 Tipo `Allowlist` reutilizable en `config.rs` con `permite(sub, email, email_verified, groups)`
- [x] 2.2 Scope `openid email groups` y claims `groups`, `email_verified` y `auth_time` en la identidad verificada, con rechazo de claims malformados
- [x] 2.3 Callback aplica la lista antes de emitir cookie: `403` sin cookie ni lista revelada
- [x] 2.4 Gate revalida la lista en cada petición: fuera de lista, `403` con cookie borrada
- [x] 2.5 Refresh contrastado con la lista; otro `sub` no reetiqueta la sesión
- [x] 2.6 `AppError::Forbidden` con código `forbidden`

## 3. Sesión de 7 días

- [x] 3.1 Claims de sesión con email verificado, grupos y `auth_time` obligatorios; cookies antiguas dejan de valer
- [x] 3.2 Vida de 7 días, `Max-Age` 604800 y ventana de renovación de 24 horas
- [x] 3.3 Renovación conserva identidad, grupos, `jti`, `logout_epoch` y `auth_time`
- [x] 3.4 Logout invalida en servidor mientras el proceso vive; purgas coherentes con la nueva vida
- [x] 3.5 Respuesta de sesión con `auth_time` y `recent_auth_until`, sin grupos

## 4. Panel y documentación

- [x] 4.1 Tipos y consulta de sesión con `auth_time` y `recent_auth_until`
- [x] 4.2 Guarda y portada distinguen autenticado no permitido sin bucle ni lista
- [x] 4.3 README y README.es.md con lista aplicada y sesión de 7 días como estado actual
- [x] 4.4 `AGENTS.md` y `plans/PLAN-032.md` actualizados (PR 3 hecho, PR 4 en curso)

## 5. Tests y cierre

- [x] 5.1 Callback: entra por `sub`, por email verificado y por grupo; no entra fuera de lista, con email sin verificar ni sin claim `groups` con lista de grupos
- [x] 5.2 Gate: salir de la lista invalida la sesión viva; cookie antigua sin grupos con lista de grupos no entra
- [x] 5.3 Sesión: caduca a los 7 días, renueva solo en las últimas 24 horas, conserva `auth_time`, logout invalida
- [x] 5.4 rustfmt 1.97 `--check`, clippy `--locked --all-targets -- -D warnings`, tests de auth/config, `bash scripts/check-publication.sh` y `git diff --check` en verde
- [ ] 5.5 `openspec validate oidc-allowlist-session --strict` si la herramienta existe
- [x] 5.6 Archivar el change fundiendo los deltas en `openspec/specs/`

# Tasks

## 1. Especificación

- [x] 1.1 Change `reauth-and-guards` con proposal, design, tasks y deltas de `autenticacion`, `api-shell`, `quadlet-edition`, `systemd-dbus` y `ui` escritos antes que el código

## 2. Reautenticación delicada

- [x] 2.1 `auth/oidc.rs`: URL de reautenticación con `prompt=login` y `max_age=0`; el login normal sin ninguno
- [x] 2.2 `auth/state.rs`: login pendiente con destino local, marca de reautenticación, emisión y `sub`/`jti` esperados
- [x] 2.3 `auth/session.rs` y `auth/middleware.rs`: autenticación reciente de 15 minutos y ayudante de exigencia para manejadores
- [x] 2.4 `api/auth.rs`: login con `reauth` y retorno local validado; callback de step-up con mismo `sub`, `auth_time` fresco, `jti` conservado y vuelta a la ruta local sin reejecutar la acción
- [x] 2.5 `error.rs`: códigos `reauth_required`, `protected_unit` y `unmodelled_content` (el `unit_not_found` ya existe)

## 3. Guardas provisionales

- [x] 3.1 `config.rs`: `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET` juntas y validadas; fake rechazado en release
- [x] 3.2 `api/quadlets.rs`: editar y borrar exigen autenticación reciente y bloquean la Quadlet propia
- [x] 3.3 `api/units.rs`: parar la propia bloqueado, reiniciarla con step-up, listado con `protected`
- [x] 3.4 `quadlet/service.rs`: edición bloqueada si el fichero no es el render canónico de sus campos modelados
- [x] 3.5 `systemd/mod.rs`, `systemd/dbus.rs` y `systemd/fake.rs`: la acción comprueba que la unidad es Quadlet antes de llamar a systemd; fake solo en tests/debug
- [x] 3.6 `api/logs.rs`: logs solo de unidades Quadlet reconocidas
- [x] 3.7 `main.rs`: el fake solo se compone en tests/debug

## 4. Panel y documentación

- [x] 4.1 Cliente y sesión del panel: detección de `reauth_required` y navegación a step-up con retorno local
- [x] 4.2 Borrador de edición en `sessionStorage` solo al saltar a reautenticar, restaurado al volver a la misma Quadlet y borrado al guardar o cancelar; el borrado no se reejecuta solo
- [x] 4.3 Avisos de unidad protegida, controles deshabilitados, lote de parada sin la propia y confirmación de reinicio propio que avisa del corte
- [x] 4.4 README, README.es.md, `AGENTS.md` y `plans/PLAN-032.md` actualizados (PR 5 hecho #82, PR 6 en curso)

## 5. Tests y cierre

- [x] 5.1 Borrar/editar con `auth_time` de 16 minutos da `reauth_required` sin tocar el fichero; con 14 ejecuta; crear y acciones ordinarias no piden step-up
- [x] 5.2 URL step-up con `prompt=login` y `max_age=0` y login normal sin ellos; retorno externo, doble barra o barra invertida cae a raíz y el local válido se respeta
- [x] 5.3 Callback step-up con otro `sub` no sustituye la sesión; con `auth_time` viejo o ausente no actualiza la ventana; correcto conserva `jti` y vuelve a la ruta local
- [x] 5.4 Editar con clave no modelada, comentario o sección ajena da `unmodelled_content` con el fichero intacto; el canónico funciona
- [x] 5.5 Parar la unidad propia da `protected_unit`; borrar o editar su Quadlet también; reiniciarla sin step-up da `reauth_required`; sin declaración no se adivina por nombre
- [x] 5.6 Accionar una unidad no Quadlet da `unit_not_found` sin ejecutar la acción; logs de no Quadlet dan `unit_not_found`
- [x] 5.7 Release con fake no arranca; tests y debug con fake siguen pasando
- [x] 5.8 Frontend conserva el borrador al volver de step-up y no reejecuta el borrado solo (tests escritos; sin pnpm no se ejecutan en local)
- [x] 5.9 rustfmt 1.97, clippy `--locked --all-targets -- -D warnings`, tests por bloques, `bash scripts/check-publication.sh` y `git diff --check` en verde
- [ ] 5.10 `openspec validate reauth-and-guards --strict` si la herramienta existe
- [x] 5.11 Archivar el change fundiendo los deltas en `openspec/specs/`

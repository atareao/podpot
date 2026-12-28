# Tasks

## 1. Especificación

- [x] 1.1 Change `http-hardening` con proposal, design, tasks y deltas de `api-shell`, `autenticacion`, `config` y `ui` escritos antes que el código

## 2. Capa HTTP

- [x] 2.1 `backend/src/api/security.rs`: Host permitido, cabeceras de seguridad con CSP y HSTS según redirect, límite de cuerpo de 1 MiB con envoltura
- [x] 2.2 CSRF `x-podpot-request: 1`, Origin y Sec-Fetch-Site en mutaciones y SSE, sin romper `404`/`405` ni la partición público/negocio
- [x] 2.3 Errores `host_not_allowed`, `origin_not_allowed`, `csrf_rejected` y `payload_too_large` con códigos estables
- [x] 2.4 Salud reducida a estado y modo de autenticación
- [x] 2.5 Ayudantes de prueba con Host y cabecera CSRF por defecto, y crudos para casos negativos

## 3. Panel y documentación

- [x] 3.1 Cliente manda `x-podpot-request: 1` solo en mutaciones; un `403` CSRF no se convierte en pérdida de sesión
- [x] 3.2 `theme-init.js` externo y `index.html` sin script inline; tipo `Health` sin versión
- [x] 3.3 README y README.es.md con el endurecimiento como estado actual
- [x] 3.4 `AGENTS.md` y `plans/PLAN-032.md` actualizados (PR 4 hecho #81, PR 5 en curso)

## 4. Tests y cierre

- [x] 4.1 Mutación sin cabecera CSRF da `403` sin ejecutar; con cabecera ejecuta; logout sin cabecera no borra sesión
- [x] 4.2 Host ajeno da `403` en API, panel y salud; Host permitido y healthcheck loopback pasan
- [x] 4.3 Origin ajeno en mutación y SSE da `403`; permitido pasa; sin Origin con CSRF pasa; Sec-Fetch-Site cruzado se rechaza
- [x] 4.4 Cabeceras en API, error, panel y SSE; HSTS solo con redirect HTTPS
- [x] 4.5 Cuerpo mayor de 1 MiB da `413` con envoltura; salud sin versión ni bind
- [x] 4.6 rustfmt 1.97 `--check`, clippy `--locked --all-targets -- -D warnings`, tests por bloques, `bash scripts/check-publication.sh` y `git diff --check` en verde
- [ ] 4.7 `openspec validate http-hardening --strict` si la herramienta existe
- [x] 4.8 Archivar el change fundiendo los deltas en `openspec/specs/`

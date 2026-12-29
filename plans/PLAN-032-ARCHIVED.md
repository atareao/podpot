# PLAN-032 — Fase 0: seguridad y publicación inmediata

Plan de la fase 0 de podpot: cerrar la cerradura y el escaparate público antes
de construir el modelo nuevo de tarjetas por `podpot.stack`. Se ejecuta en PR
secuenciales a `development`, cada uno con su change de OpenSpec aprobado antes
que el código. No se fusiona nada a `main` ni se publica release hasta cerrar
el PR 7 y pasar la puerta de release.

## PR de la fase

| Orden | PR | Rama | Estado |
|---:|---|---|---|
| 1 | Contención editorial, licencia y versión | `chore/phase0-publication-baseline` | hecho: PR #78 fusionado en `development`, CI en verde |
| 2 | Retirada completa de SQLite | `chore/remove-sqlite` | hecho: PR #79 fusionado en `development`, CI en verde |
| 3 | Cerradura de exposición en configuración | `feature/exposure-guard` | hecho: PR #80 fusionado en `development`, CI en verde |
| 4 | Lista permitida OIDC y sesión de 7 días | `feature/oidc-allowlist-session` | hecho: PR #81 fusionado en `development`, CI en verde |
| 5 | Endurecimiento HTTP y CSRF | `feature/http-hardening` | hecho: PR #82 fusionado en `development`, CI en verde |
| 6 | Reautenticación delicada y guardas provisionales | `feature/reauth-and-guards` | en curso |
| 7 | Quadlet de ejemplo, migración y cierre | `feature/quadlet-deployment-example` | hecho en este PR: ejemplo Quadlet, guía de migración, método de ligereza y cierre de la fase |

## Decisiones que aplica la fase

- SQLite se retira entera; ajustes en HOME y auditoría en journal.
- Sin migración asistida de stacks antiguos a etiquetas; etiquetado manual.
- El issue #74 se construye con los tres caminos de creación, en su fase.
- LICENSE MIT, Lorenzo Carbonell, 2026, también en el frontend.
- `compose.yaml` se retira; la única vía documentada será el Quadlet propio.
- OIDC genérico obligatorio fuera de loopback, con lista permitida, sesión de
  7 días y reautenticación delicada tras 15 minutos. Sin roles.
- Mientras la versión mayor sea 0, un cambio rompiente sube minor.

## Criterios de salida

- Sin `compose.yaml` ni directorio literal `$HOME`; licencia y versiones
  coherentes y comprobadas por `scripts/check-publication.sh`.
- Sin SQLite en código, configuración, imagen, justfile ni OpenSpec vigente.
- Fuera de loopback sin OIDC completo y lista permitida, podpot no arranca.
- Sesión de 7 días, reautenticación delicada, CSRF, hosts y origen guardados.
- Editar contenido no modelado se bloquea sin tocar el archivo.
- Ejemplo Quadlet como única vía documentada, exigiendo OIDC.
- CI en verde en cada PR: suites, publicación e imagen sin push.
- Método de ligereza publicado y línea base medida antes de release.

## Cierre

Fase 0 cerrada en `development` con el PR 7: ejemplo Quadlet como única
vía documentada, guía de migración en `docs/migracion-fase-0.md`, método de
ligereza en `docs/ligereza.md` y documento de feature
`docs/FEATURE-003-phase0-security-publication.md`.

Cerrar la fase no autoriza fusionar a `main` ni publicar release. La puerta
de release sigue pendiente: aprobación expresa de Lorenzo, ejemplo Quadlet
probado en su entorno, línea base de ligereza medida con condiciones, notas
con la migración y la ruptura, y versión destino sin tag ni imagen previos.
La siguiente fase es la 1, el modelo nuevo de tarjetas y recursos.

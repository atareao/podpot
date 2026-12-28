# Proposal

## Why

El escaparate público del repositorio es peligroso o falso antes de tocar
comportamiento: no hay archivo `LICENSE`, las versiones de backend, frontend y
vampus no coinciden, el README es mínimo con líneas de relleno, `AGENTS.md`
dice que no hay código y presenta OIDC opcional, SQLite y compose como
arquitectura vigente, y el ejemplo `compose.yaml` expone el panel en todas las
interfaces sin autenticación. Además existe un directorio literal `$HOME` con
un Quadlet roto dentro.

Este es el PR 1 de la fase 0 (seguridad y publicación inmediata) del plan
`plans/PLAN-032.md`. La especificación de producto manda sobre el estado
anterior; este change solo contiene el escaparate, sin cambiar comportamiento
de la aplicación.

## What Changes

- Añadir `LICENSE` MIT con titular Lorenzo Carbonell y año 2026, y declarar
  MIT también en `frontend/package.json`.
- Alinear la versión de partida a `0.3.1` en `backend/Cargo.toml`,
  `backend/Cargo.lock`, `frontend/package.json` y `.vampus.yml`, con reemplazo
  vampus también para el frontend.
- README principal en inglés y `README.es.md` en español, enlazados, que
  describen el estado real y sus limitaciones sin vender el modelo objetivo
  como si ya existiera.
- Reescribir `AGENTS.md` distinguiendo estado actual, objetivo y fase en la
  que cambia, conservando el spike validado y las trampas de D-Bus.
- Añadir `scripts/check-publication.sh` y la receta `publication-check` del
  `.justfile`.
- CI con comprobación de publicación, build de imagen sin push y Rust fijado a
  la línea 1.97 del `Containerfile`.
- Guardas en el workflow de release: coherencia de versión antes de bumpear,
  tag destino inexistente antes de etiquetar y, mientras la mayor sea 0, un
  cambio rompiente sube minor en vez de saltar a 1.0.0.
- Retirar `compose.yaml` y el directorio literal `$HOME`.
- Marcar como históricos los documentos que presentan compose, SQLite, OIDC
  opcional o edición tipada como vía vigente.

## Capabilities

### New Capabilities

(ninguna)

### Modified Capabilities

- `deploy`: se añaden los requirements de línea base de publicación, ausencia
  de ejemplos inseguros y coherencia de versión y licencia.

## Impact

- Código de aplicación: sin impacto. No se toca SQLite, OIDC ni el modelo de
  dominio; eso es PR 2 en adelante.
- Despliegue documentado: temporalmente no hay vía soportada hasta el ejemplo
  Quadlet del PR 7. Es deliberado: mejor ningún ejemplo que un ejemplo que
  expone el panel sin autenticación.
- Riesgo: el build de imagen en CI puede descubrir deuda del `Containerfile`;
  solo se arregla rotura mecánica.

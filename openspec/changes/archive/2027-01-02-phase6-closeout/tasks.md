# Tasks

## 1. Change

- [x] 1.1 Change de OpenSpec antes que el cierre, con
  deltas de `deploy`, `idiomas` y `ui` para las guardas
  de publicación, el estado hecho y el enlace por
  idioma.

## 2. Estado hecho

- [x] 2.1 README EN/ES y `AGENTS.md` con las fases 0 a 6
  cerradas en `development` al fusionar este PR,
  despliegue completo y bilingüismo como hechos con
  guías enlazadas y puerta de release abierta como lo
  único que falta.
- [x] 2.2 Barrido de restos y promesas torcidas en
  escaparate vigente, guías vivas, specs vigentes y
  código; resto sin consumidor fuera entero o hueco
  escrito.
- [x] 2.3 Enlace del panel a la guía de publicación por
  idioma del panel, con aserción en español y en
  inglés.

## 3. Guardas y plan

- [x] 3.1 Guardas de la fase 6 en
  `scripts/check-publication.sh` con prueba negativa
  doble, retirando las que prohibían vender el cierre
  como hecho.
- [x] 3.2 Plan archivado como `PLAN-038-ARCHIVED.md` con
  criterios comprobados uno a uno y puerta abierta
  como único criterio sin marcar.
- [x] 3.3 Specs fundidas y change archivado.
- [ ] 3.4 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

## 4. Verificación

- [x] 4.1 `git diff --check`, comprobación de
  publicación en verde con prueba negativa hecha y
  revertida, enlaces internos y paridad de guías en
  verde; backend y frontend completos en CI.

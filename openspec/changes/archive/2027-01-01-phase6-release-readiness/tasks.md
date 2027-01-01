# Tasks

## 1. Change

- [x] 1.1 Change de OpenSpec antes que el código, con
  deltas de `deploy`, `actualizaciones`, `api-shell`,
  `ui` y `registros`.

## 2. Botón de versión en backend

- [x] 2.1 Cliente de registro: listar etiquetas
  paginado con tope, token una vez, redirecciones
  seguras y errores clasificados como el manifiesto.
- [x] 2.2 Vista de versión de podpot resolviendo la
  propia contra la foto: sin ninguna o con varias no
  comprobable sin llamar; digest de `latest` y última
  semántica; digest que corre o desconocido dicho.
- [x] 2.3 Ruta cerrada tras gate y CSRF, sin
  reautenticación, y registro resumido sin digest.
- [x] 2.4 Tests con doble y registro de mentira: hay
  versión, al día, fijada por digest, registro caído,
  límite de ritmo, propia no resuelta y cuerpo con
  destino rechazado.

## 3. Panel

- [x] 3.1 Tipos y cliente de la casa; sección de
  versión de podpot en actualizaciones distinguida,
  sin preguntar hasta pulsar y sin botón de actualizar
  podpot, con tests de texto exacto, rol y `within`.
- [x] 3.2 Etiqueta en llano en últimas acciones.

## 4. Publicación documentada

- [x] 4.1 Guía de publicación: GHCR, versionado,
  etiquetas, fijar versión o digest, actualizar y
  volver atrás a mano, workflow auditado con cambios
  para la interfaz web y ligereza por versión.
- [x] 4.2 Guía de despliegue con resumen y enlace;
  ejemplo comentado sin fingir release; ligereza con
  condiciones por versión sin cifras inventadas.
- [x] 4.3 README EN/ES y `AGENTS.md` en estado hecho de
  este PR sin vender release ni bilingüismo; plan del
  repo con el PR 3 hecho en local y el resto pendiente.

## 5. Guardas y cierre del PR

- [x] 5.1 Guardas de publicación del estado hecho con
  prueba negativa: release vendida como hecha falla.
- [x] 5.2 Specs fundidas y change archivado.
- [ ] 5.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

## 6. Verificación

- [x] 6.1 Formato, clippy y tests de librería sin el
  bloque lento; `git diff --check`; publicación en
  verde con prueba negativa hecha y revertida; frontend
  y resto en CI.

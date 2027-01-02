# Tasks

## 1. Change

- [x] 1.1 Change de OpenSpec antes que el código, con la
  lista cerrada aprobada y deltas de `limpieza` y
  `descubrimiento`.

## 2. Juicio de PodmanArgs

- [x] 2.1 Tokenización conservadora y lista cerrada con
  forma del valor comprobada en `.container`; fuera de
  `.container` y el resto de claves de riesgo bloquean
  como hoy.
- [x] 2.2 Riesgo estructurado con argumento y clase de
  motivo; bloqueo traducible por código en ambos idiomas
  con el mensaje del servidor como respaldo.
- [x] 2.3 Aviso de `--cap-add=SYS_ADMIN` en el plan, sin
  bloquear y traducido en ambos idiomas.
- [x] 2.4 Tests por familia: permitidos que limpian
  —incluidos `--init` y `--init --cpus=2` tal cual—,
  peligrosos y desconocidos que bloquean nombrados,
  valor inválido y tokenización dudosa que bloquean.

## 3. Guías

- [x] 3.1 Guía de limpieza en español e inglés con la
  lista, el criterio y el aviso, con paridad de secciones.

## 4. Cierre

- [x] 4.1 Specs fundidas y change archivado.
- [x] 4.2 Verificación local: formato, clippy, tests de
  librería sin el bloque lento, publicación, paridad de
  diccionarios y `git diff --check`.
- [ ] 4.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

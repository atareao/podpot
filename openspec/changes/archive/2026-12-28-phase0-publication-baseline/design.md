# Design

## Decisiones

- La versión de partida es `0.3.1`, el tag publicado más alto observado y la
  primera entrada del CHANGELOG. No se reescribe el CHANGELOG histórico ni se
  reetiqueta nada publicado.
- La comprobación de publicación es un script de shell sin dependencias
  (`scripts/check-publication.sh`) para que corra igual en local, en CI y en
  la guarda previa del workflow de release.
- El workflow de release reutiliza ese script antes de bumpear y comprueba que
  el tag destino no existe ni en local ni en el remoto antes de etiquetar.
- Mientras la versión mayor sea 0, un cambio rompiente sube minor. La fase 0
  contiene rupturas de despliegue y configuración; no se decide una 1.0 por la
  puerta de atrás ni se esconde la ruptura en notas menores.
- CI construye la imagen desde `Containerfile` sin push, para cazar roturas
  antes de release, y fija Rust a 1.97, la línea del `Containerfile`, en vez
  de flotar en stable.
- Los documentos históricos se marcan, no se reescriben: la historia del repo
  se conserva y el lector sabe qué está superado.

## Fuera de alcance

- Retirada de SQLite, cerradura de exposición, lista permitida OIDC, sesión de
  7 días, endurecimiento HTTP, reautenticación y ejemplo Quadlet: PR 2 a 7.
- Modelo de tarjetas por `podpot.stack`, recursos sin dueña, editor seguro,
  Down, Build, Update, auto-update, consumo, terminal y limpieza: fases
  posteriores.

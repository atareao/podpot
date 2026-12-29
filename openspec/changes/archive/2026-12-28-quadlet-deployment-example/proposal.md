# Proposal

## Why

La fase 0 cerró la cerradura en los PR 1 a 6, pero desde que el PR 1
retiró el ejemplo compose inseguro no hay vía de despliegue documentada:
el README dice que no la hay y el desarrollo local en loopback es la única
vía segura. Sin ejemplo Quadlet no se puede cerrar la fase ni publicar una
release posterior con una receta que respete la cerradura. Tampoco hay
guía de migración desde compose, SQLite y OIDC opcional, ni método
publicado para medir la ligereza que la especificación manda medir y
publicar sin presupuesto previo. Este es el PR 7, el último de la fase 0
del plan `plans/PLAN-032.md`.

## What Changes

- Ejemplo Quadlet mínimo y seguro en `examples/podpot.container`, única
  vía documentada de despliegue: imagen de GHCR, `ContainerName=podpot`,
  `UserNS=keep-id`, puerto publicado solo en `127.0.0.1` por defecto,
  escucha en `0.0.0.0:8080` dentro del contenedor y, por eso, OIDC
  completo obligatorio aunque la publicación sea loopback. Directorio de
  Quadlets y directorio de ejecución del usuario montados en la misma ruta
  dentro y fuera, con `HOME`, `XDG_RUNTIME_DIR` y
  `DBUS_SESSION_BUS_ADDRESS` coherentes. Secretos de Podman montados como
  archivos; ningún secreto en claro. Identidad propia declarada. Sin modo
  privilegiado, sin red del anfitrión, sin HOME completo, sin journal y
  sin generador del anfitrión: eso es fase 6 y el ejemplo no finge
  tenerlo.
- Guía de migración en `docs/migracion-fase-0.md`: parar el despliegue
  viejo, retirar `DATABASE_URL` y el volumen de SQLite sin borrarlo en
  automático, crear los secretos de Podman sin escribirlos en el Quadlet
  ni en el historial del shell, registrar el redirect HTTPS exacto,
  rellenar lista permitida y hosts, proxy inverso con Host preservado,
  nuevo login por cambio de claims, cabecera CSRF en clientes API y
  compose viejo tratado como no soportado e inseguro si publica sin OIDC.
- Método de ligereza en `docs/ligereza.md` y medición repetible en
  `scripts/measure-lightness.sh` sobre un contenedor ya desplegado, sin
  imprimir secretos ni variables de entorno. La línea base se mide en la
  máquina de Lorenzo antes de la primera release posterior a la fase 0;
  sin medición no se inventa cifra y la release espera. Sin presupuesto:
  medir y publicar.
- README en inglés y español con despliegue solo por Quadlet propio,
  configuración obligatoria, secretos de Podman, proxy inverso,
  limitaciones y desarrollo local. Fuera el aviso de que no hay vía
  soportada y de que la fase 0 no está cerrada.
- `AGENTS.md` con el estado tras la fase 0 y la siguiente fase sin
  mezclar; comentarios del `Containerfile` alineados con Quadlet.
- `.justfile`: la receta `run` deja de levantar un contenedor de prueba
  sin cerradura completa y pasa a explicar la vía Quadlet; `dev` sigue en
  loopback sin base.
- `scripts/check-publication.sh` exige el ejemplo Quadlet con OIDC, lista
  permitida, hosts, secretos por archivo, `keep-id` e identidad propia, y
  sigue fallando si reaparecen compose o el directorio literal `$HOME`.
- Documento de feature entregada y cierre del plan: `plans/PLAN-032.md`
  con la checklist completa, renombrado a archivado al cerrar.
- Sin tocar workflows: CI ya corre publicación, imagen sin push y suites
  completas, y release ya guarda versión, tag inexistente y sincronización
  visible. La puerta de release sigue siendo decisión expresa de Lorenzo,
  con línea base medida y ejemplo probado en su entorno.

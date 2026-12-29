# Tasks

## 1. Especificación

- [x] 1.1 Change `quadlet-deployment-example` con proposal, design, tasks y delta de `deploy` escritos antes que el código

## 2. Ejemplo Quadlet y comprobación de publicación

- [x] 2.1 `examples/podpot.container`: imagen GHCR, `ContainerName=podpot`, `UserNS=keep-id`, publicación solo en `127.0.0.1`, escucha `0.0.0.0:8080`, Quadlets y directorio de ejecución en la misma ruta, OIDC completo con lista y hosts de ejemplo, secretos de Podman como archivos, identidad propia, sin privilegiado ni red del anfitrión ni HOME completo
- [x] 2.2 `scripts/check-publication.sh` exige el ejemplo con OIDC, lista permitida, hosts, secretos por archivo, `keep-id` e identidad propia, y falla si reaparecen compose, el directorio literal `$HOME` o un secreto en claro en el ejemplo
- [x] 2.3 Pruebas negativas de la comprobación en copia temporal: sin ejemplo, sin lista, sin `keep-id` y con secreto en claro falla

## 3. Migración y ligereza

- [x] 3.1 `docs/migracion-fase-0.md`: parar el despliegue viejo, fuera `DATABASE_URL` y volumen sin borrado automático, secretos de Podman sin historial, redirect HTTPS exacto, lista por `sub` o grupo, hosts, proxy con Host preservado, nuevo login, cabecera CSRF y compose no soportado
- [x] 3.2 `docs/ligereza.md`: método con condiciones completas y tabla de línea base pendiente de medir en la máquina de Lorenzo, sin cifras inventadas
- [x] 3.3 `scripts/measure-lightness.sh`: muestras repetidas de estadísticas de Podman y tamaño de imagen por nombre de contenedor, sin imprimir secretos ni entorno

## 4. Documentación y recetas

- [x] 4.1 README y README.es.md: despliegue solo con Quadlet propio, configuración obligatoria, secretos, proxy inverso, limitaciones y desarrollo local; fuera el aviso de fase sin cerrar
- [x] 4.2 `AGENTS.md` con estado tras fase 0 y siguiente fase; comentarios del `Containerfile` alineados con Quadlet
- [x] 4.3 `.justfile`: `run` convertido en ayuda que no levanta un contenedor inseguro; `dev` en loopback sin base

## 5. Cierre

- [x] 5.1 Documento de feature entregada de la fase 0
- [x] 5.2 `plans/PLAN-032.md` con checklist cerrado y renombrado a archivado
- [x] 5.3 rustfmt 1.97, clippy `--locked --all-targets -- -D warnings`, tests por bloques, `bash scripts/check-publication.sh`, `bash -n` de los scripts y `git diff --check` en verde
- [ ] 5.4 `openspec validate quadlet-deployment-example --strict` si la herramienta existe
- [ ] 5.5 Ejemplo probado en la máquina de Lorenzo y línea base de ligereza medida: puerta de release, fuera de este PR
- [x] 5.6 Archivar el change fundiendo el delta en `openspec/specs/`

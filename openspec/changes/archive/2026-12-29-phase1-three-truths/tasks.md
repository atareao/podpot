# Tasks

## 1. Especificación

- [x] 1.1 Change `phase1-three-truths` con proposal, design, tasks y deltas de `modelo`, `systemd-dbus`, `api-shell` y `unidades-en-vivo` escritos antes que el código

## 2. Inventario de Podman

- [x] 2.1 `backend/src/podman/`: tipos de inventario, puerto y cliente por socket con plazo y cuerpo acotado (contenedores, volúmenes, redes, imágenes)
- [x] 2.2 Doble de inventario para pruebas, con inventario dado y capa caída

## 3. Lectura systemd para el modelo

- [x] 3.1 Trait con lectura de unidades cargadas relevantes (esperadas y Quadlets generadas) con `LoadState`, estado y procedencia
- [x] 3.2 Cliente D-Bus y doble contestando por la misma puerta, sin cambiar el listado viejo

## 4. Modelo de tres verdades

- [x] 4.1 `backend/src/modelo/`: tarjetas por etiqueta y propia, servicios, recursos con quién los usa y compartido, externos, no gobernados y salud por capa
- [x] 4.2 Resolución de unidad y objeto real con nombres personalizados y `ServiceName=`
- [x] 4.3 Referencias por archivo, por nombre, externas, rotas, no soportadas, a archivo del sistema y ambiguas
- [x] 4.4 Discrepancias de la fase con explicación y acción posible; conflicto de nombre real bloqueante; tarjeta propia marcada
- [x] 4.5 Capas degradadas sin bus, sin socket y sin directorio, sin inventar estados

## 5. API del modelo

- [x] 5.1 `GET /api/v1/model` tras el gate, con la envoltura de la casa
- [x] 5.2 `GET /api/v1/model/stream` con guardas SSE, instantánea al conectar y reconstrucción tras avisos y acciones conocidas
- [x] 5.3 Estado compartido con inventario y avisos del modelo; fan-out y mutaciones conocidas avisando

## 6. Tests y cierre

- [x] 6.1 Tests del modelo con dobles: tarjetas, recurso compartido y sin uso, externos, nombres personalizados, referencias, discrepancias, conflicto y capas caídas
- [x] 6.2 Tests HTTP: gate, envoltura, SSE con instantánea y reconexión sin datos viejos como actuales
- [x] 6.3 rustfmt 1.97 `--check`, clippy `--locked --all-targets -- -D warnings`, tests por bloques evitando el bloque lento `auth::oidc::` y `git diff --check` en verde
- [x] 6.4 `plans/PLAN-033.md` actualizado con el estado del PR
- [ ] 6.5 `openspec validate phase1-three-truths --strict` si la herramienta existe
- [x] 6.6 Archivar el change fundiendo los deltas en `openspec/specs/`

# PLAN-033 — Fase 1: modelo nuevo, descubrimiento, tarjetas y recursos

Plan de la fase 1 de podpot: sustituir el modelo anterior a la
especificación por tarjetas por `podpot.stack`, recursos sin dueña,
externos en solo lectura y tres verdades con discrepancias visibles,
sin adelantar el editor seguro ni las acciones completas. Se ejecuta
en PR secuenciales a `development`, cada uno con su change de OpenSpec
aprobado antes que el código y el panel habitable tras cada fusión. No
se fusiona nada a `main` ni se publica release durante la fase: la
puerta de la fase 0 sigue abierta (ejemplo probado en el entorno de
Lorenzo, línea base de ligereza medida y aprobación expresa).

## PR de la fase

| Orden | PR | Rama | Estado |
|---:|---|---|---|
| 1 | Descubrimiento y parseo en solo lectura | `feature/discovery-and-parsing` | hecho en este PR: raíz escaneada, cinco tipos, inválidos visibles, sin tocar API ni panel |
| 2 | Tres verdades: systemd, Podman, referencias y discrepancias | `feature/three-truths-model` | hecho en este PR: modelo completo en backend con `/api/v1/model` y su SSE conviviendo con la API vieja, capas degradables y sin tocar el panel |
| 3 | Panel de tarjetas, recursos y externos | `feature/cards-panel` | hecho en este PR: panel sobre `/api/v1/model` con tarjetas por etiqueta y propia, recursos con ficha y compartido, externos sin acciones, discrepancias y capas degradadas visibles, filtros en una línea y lote de tarjeta desactivado con motivo hasta el PR 4 |
| 4 | Acciones adaptadas al modelo | `feature/model-actions` | hecho en este PR: tarjeta solo sobre `.container` con resultado por servicio y parcial dicho parcial, entidad desde su ficha con confirmación de compartido, bloqueos con motivo sin ejecutar, guarda de raíz en acciones y logs, registro por elemento |
| 5 | Página de creación con tres caminos (issue #74) | `feature/creation-page` | hecho en este PR: página propia con tarjeta nueva, servicio en tarjeta descubierta y recurso, etiqueta ya puesta, `.pod` fuera y `.image`/`.build` creables y editables en campos mínimos; formulario tipado provisional dicho, editor en fase 2 |
| 6 | Retirada del modelo anterior y cierre | `chore/phase1-closeout` | hecho en este PR: fuera prefijo, `groups.toml`, API vieja y documentación torcida, guía de migración a etiquetas y fase cerrada con la puerta de release anotada como abierta |

## Decisiones que aplica la fase

- Solo rootless, solo la raíz de `~/.config/containers/systemd`, sin
  recursión ni drop-ins. La raíz es el directorio que ya resuelve
  `PODPOT_QUADLET_DIR`; sin variable y sin directorio, arranque con
  descubrimiento vacío y error visible.
- Tipos gobernados: `.container`, `.volume`, `.network`, `.image` y
  `.build`. Fuera `.pod`, `.kube`, `.artifact`, plantillas e
  instancias, enseñados como no soportados o excluidos.
- Agrupación solo por `Label=podpot.stack=<nombre>`, clave fija. Sin
  etiqueta, tarjeta propia. Sin migración asistida y sin conservar
  `groups.toml` como vía secundaria.
- Recursos sin dueña, ficha propia, referencias desde tarjetas y marca
  de compartido. Externos en solo lectura hasta la limpieza de la
  fase 4.
- Parseo conservador, sin segunda verdad frente al generador: clave
  desconocida tolerada, inválido solo por lectura, UTF-8, gramática,
  sección principal ausente, etiqueta repetida distinta o nombre
  inválido.
- API del modelo sin subir a `/api/v2`; la vieja convivió hasta el
  PR 6 y murió ahí, con ruptura documentada en
  `docs/migracion-fase-1.md` y minor mientras la mayor sea 0.
- La creación de esta fase termina en el formulario tipado extendido,
  no en el editor: excepción justificada por el issue #74 y dicha en
  la interfaz y en la guía. El editor seguro es la fase 2.

## Criterios de salida

- El panel enseña tarjetas por etiqueta, tarjeta propia sin etiqueta,
  recursos con quién los usa y marca de compartido, externos sin
  acciones y discrepancias explicadas.
- Ninguna acción de tarjeta toca un recurso; lo bloqueado enseña
  motivo y no ejecuta.
- El issue #74 queda cerrado con página de creación de tres caminos y
  filtros en una línea.
- Sin agrupación por prefijo, sin `groups.toml` leído y sin API vieja
  de unidades en código ni OpenSpec vigente.
- CI en verde en cada PR: suites, publicación e imagen sin push.
- Cerrar la fase no autoriza release: la puerta de la fase 0 sigue
  pendiente.

## Cierre

Fase 1 cerrada en `development` al fusionar el PR 6. Criterios de
salida comprobados en el árbol: descubrimiento solo en la raíz con
inválidos visibles; cinco tipos gobernados y el resto no soportado o
excluido sin acciones; tarjetas solo por `podpot.stack` fijo y
propia sin etiqueta, sin prefijo ni `groups.toml` leído en código,
API, frontend ni OpenSpec vigente; recursos una sola vez con ficha,
quién los usa y marca de compartido; externos *sin Quadlet* sin
acciones; tres capas con salud propia y discrepancias explicadas;
acciones de tarjeta solo sobre contenedores con resultado por
servicio; creación con tres caminos e issue #74 cerrado; filtros en
una línea; cerradura de la fase 0 intacta sobre el modelo nuevo;
README y `AGENTS.md` describiendo el modelo como estado real.

**Puerta de salida, sigue abierta:** cerrar la fase no autoriza
fusionar a `main` ni publicar release. Sigue haciendo falta
aprobación expresa de Lorenzo, ejemplo Quadlet probado en su
entorno —incluido que `%h` y `%t` expanden—, línea base de ligereza
medida allí con condiciones, notas con la migración y la ruptura, y
versión destino sin tag ni imagen previos.

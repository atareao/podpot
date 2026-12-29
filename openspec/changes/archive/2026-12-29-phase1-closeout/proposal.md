# Proposal

## Why

La fase 1 ya enseña y acciona la casa con el modelo nuevo
—descubrimiento en la raíz, tres verdades, tarjetas por etiqueta,
recursos sin dueña, externos y creación con tres caminos—, pero el
modelo anterior sigue vivo como peso muerto: la API vieja de
unidades con su canal, la agrupación por prefijo, la lectura de
`groups.toml` y componentes del panel que ya nadie monta. Este es
el PR 6 de la fase 1 del plan `plans/PLAN-033.md`: retirar esa vía
entera para que no quede una segunda verdad ni una puerta trasera,
y cerrar la fase con su guía de migración a etiquetas.

## What Changes

- Fuera la API vieja de unidades: `GET /api/v1/units`,
  `GET /api/v1/units/stream` y
  `POST /api/v1/units/{name}/{action}` dejan de existir, con el
  campo `stack` que publicaban. La ruptura se documenta en la guía
  de migración; mientras la mayor sea 0, sube minor.
- Los logs quedan sobre la identidad del modelo:
  `GET /api/v1/model/entities/{file}/logs/stream`, por nombre de
  archivo del servicio descubierto. El canal de trabajos sigue en
  `GET /api/v1/jobs/stream` con el nombre de unidad en cada evento,
  porque un job de systemd se identifica por su unidad.
- Fuera la agrupación por prefijo y `groups.toml` en backend,
  frontend, OpenSpec vigente y documentación de escaparate. Un
  `groups.toml` presente en la raíz se ignora y no se borra: la
  guía explica que el gobierno pasa a `Label=podpot.stack`.
- Fuera los componentes y hooks del panel viejo que ya no tienen
  consumidor, y el canal interno de instantáneas de unidades: el
  vigilante de systemd avisa y el modelo se reconstruye.
- La identidad del panel es siempre el nombre de archivo del
  modelo: fuera los escenarios de *fallback* ante identidad vacía
  que quedaron de la API vieja.
- README en inglés y español describen el modelo nuevo como estado
  real y las limitaciones de la fase como estado, no como objetivo
  cumplido. Guía de migración de stacks a etiquetas con el ejemplo
  de etiquetado manual y qué se ve antes de etiquetar.
- `plans/PLAN-033.md` se archiva con checklist cerrado y la puerta
  de release anotada como sigue: abierta.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `api-shell`: fuera las rutas viejas de unidades, logs sobre la
  identidad del modelo, envoltura y guardas sobre las rutas vivas.
- `unidades-en-vivo`: fuera el canal viejo y el resumen con
  `stack`; queda el canal del modelo alimentado por systemd.
- `systemd-dbus`: la lectura para el modelo es la única lectura de
  conjunto; fuera el descubrimiento por unidades generadas como
  vía de gobierno.
- `ui`: panel solo sobre el modelo, identidad sin *fallback*,
  nombres de requisito de tarjeta sin el vocabulario de stack.
- `registros`: canal de logs por archivo del modelo.
- `autenticacion`: el stream protegido es el del modelo.

## Impact

- Backend: `api/units.rs`, `api/stream.rs`,
  `quadlet/groups.rs` y `quadlet/stack.rs` borrados; router,
  fan-out, estado y puerto de systemd simplificados; logs por
  archivo.
- Frontend: componentes, hooks y cliente de la API vieja borrados;
  tipos sin campo `stack` de unidad; fixtures por tarjeta.
- Documentación: README bilingüe, guía de migración a etiquetas,
  nota histórica en lo superado, `AGENTS.md` en estado hecho y
  comprobación de publicación ampliada.
- Sin cambios de workflows ni de despliegue. Cerrar la fase no
  autoriza fusionar a `main` ni publicar: la puerta de release
  sigue abierta.

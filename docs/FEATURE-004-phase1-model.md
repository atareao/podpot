# FEATURE-004 — phase1-model

*Nota de archivo: documento histórico o interno conservado solo en español. Las guías vivas están en español e inglés; esta no se finge bilingüe.*

> Implementación de la fase 1 del plan `plans/PLAN-033-ARCHIVED.md`, en
> seis PR secuenciales a `development` (#85 a #89 y el PR 6 de
> retirada). Estado: **entregada en `development`** al fusionar el
> PR 6; la release posterior espera a la puerta de release de la
> fase 0, que sigue abierta.

## Qué entrega

- **Descubrimiento y parseo en solo lectura** (PR 1): escaneo del
  primer nivel de la raíz resuelta por la configuración, cinco tipos
  gobernados, no soportados visibles con motivo e inválidos con su
  error. Parseo conservador, sin segunda verdad frente al generador.
- **Tres verdades** (PR 2): archivo, systemd y Podman unidos en el
  modelo de `GET /api/v1/model` y su canal SSE, con tarjetas por
  `Label=podpot.stack`, tarjeta propia sin etiqueta, recursos sin
  dueña con quién los usa y marca de compartido, externos sin
  Quadlet, referencias resueltas —por nombre marcada como tal— y
  discrepancias explicadas. Capas degradables: una capa caída se
  declara, no se finge ni da un 500.
- **Panel de tarjetas** (PR 3): tarjetas, recursos y externos sobre
  el modelo, ficha con tres verdades, filtros de búsqueda, tipo y
  estado en una línea.
- **Acciones adaptadas al grafo** (PR 4): la tarjeta actúa solo
  sobre sus `.container`, con preflight entero, resultado por
  servicio y parcial dicho parcial; lo bloqueado enseña motivo y no
  ejecuta; guarda de raíz en acciones y logs.
- **Página de creación con tres caminos** (PR 5, cierra el issue
  #74): tarjeta nueva, servicio en tarjeta descubierta y recurso,
  con la etiqueta ya puesta cuando toca y nada arrancado al crear.
  Termina en el formulario tipado provisional, dicho en la interfaz:
  el editor seguro es la fase 2.
- **Retirada del modelo anterior** (PR 6): fuera agrupación por
  prefijo, `groups.toml`, API vieja de unidades con su campo
  `stack` y su canal, y componentes del panel sin consumidor. Los
  logs quedan sobre la identidad del modelo, por nombre de archivo.
  Guía de migración en `docs/migracion-fase-1.md`.

## Qué no entrega

Editor seguro y ciclo de vida por capas (fase 2), acciones
completas —Down, Build, Update— y logs de journald (fase 3),
consumo, terminal y limpieza protegida por referencias (fase 4),
actualizaciones gobernadas y ajustes (fase 5), despliegue
especificado completo y bilingüismo (fase 6). La política
`AutoUpdate=` se enseña en la ficha, no se gobierna todavía.

## Puerta de release

Cerrar la fase 1 no la cierra. Sigue haciendo falta, antes de
`main` o release: aprobación expresa, ejemplo Quadlet probado en
la máquina de Lorenzo —incluido que `%h` y `%t` expanden como dice
la documentación de Podman—, línea base de ligereza medida allí
con el método de `docs/ligereza.md`, notas con la migración y la
ruptura de API, y versión destino sin tag ni imagen previos.

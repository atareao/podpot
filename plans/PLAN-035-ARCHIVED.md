# PLAN-035 — Fase 3: acciones completas y logs de journald

Plan de la fase 3 de podpot: convertir el panel que ya enseña
la casa y la toca sin romperla en el panel que la opera
entera. Logs de journald por tarjeta mezclados con la salida
de acciones, trabajos de acción en segundo plano con progreso
y resultado por elemento, Down con lista exacta, Build
separado, Update manual por digest, registro de acciones
completo con últimas acciones en el panel y webhook de
fallida y recuperación. Se ejecuta en PR secuenciales a
`development`, cada uno con su change de OpenSpec aprobado
antes que el código y el panel habitable tras cada fusión.
No se fusiona nada a `main` ni se publica release durante la
fase: la puerta sigue abierta (ejemplo probado en el entorno
de Lorenzo —ahora también con el journal montado y leído de
verdad—, ligereza medida allí y aprobación expresa). El plan
completo con decisiones marcadas y riesgos vive en el plan de
fase 3 entregado a Lorenzo el 2026-12-29.

## PR de la fase

| Orden | PR | Rama | Estado |
|---:|---|---|---|
| 1 | Logs de journald por tarjeta | `feature/journald-card-logs` | hecho y fusionado en el PR #97: puerto por CLI canónica, hub con anillo y reanudación, visor con filtro, búsqueda y descarga; fuera la fuente Podman |
| 2 | Trabajos de acción | `feature/action-jobs` | hecho y fusionado en el PR #98: trabajos en segundo plano con preflight entero —bloqueado `200` sin trabajo—, `202` con el trabajo, serialización por claves, cancelación de lo encolado, progreso por SSE con instantánea, salida mezclada en los logs y ventana acotada en memoria; Start, Stop y Restart como trabajos |
| 3 | Down con lista exacta | `feature/down-exact-plan` | hecho y fusionado en el PR #99: plan y confirmación en dos llamadas con listas que vuelven y bloqueo si la membresía cambió, reautenticación siempre también en el plan, ejecución como trabajo en orden fijo —parar con resultado por servicio y retirar solo la red no compartida sin forzado—, redes compartidas, externas y de sistema respetadas con motivo, parcial por capas y propia protegida con motivo en el botón |
| 4 | Build separado | `feature/build-separado` | hecho y fusionado en el PR #100: plan ligero confirmado en dos llamadas, `.build` referenciados deduplicados con aviso de compartido y tarjetas afectadas, ejecución como trabajo reiniciando cada unidad con plazo largo y fallo que no detiene los demás, ningún contenedor reiniciado, botón desactivado con motivo sin `.build`, ficha del `.build` por la misma vía y unidad del build en el hub de logs |
| 5 | Update manual por tarjeta | `feature/update-manual` | hecho y fusionado en el PR #101: plan exacto confirmado en dos llamadas, pull de registro por API con `AuthFile=` bloqueado por servicio, `.image` y `.build` deduplicados por D-Bus con plazo largo, digest como identificador resuelto antes y después, reinicio solo de lo que corría y cambió, parada que se queda parada, no comprobable dicho, propia en marcha con aviso de corte y reauth, ficha del `.image` que descarga sin reiniciar y hub ampliado a `.image` |
| 6 | Últimas acciones | `feature/ultimas-acciones` | hecho y fusionado en el PR #102: registro con marca y payload estructurado en el journal propio —incluidos inicio/cierre de sesión y denegaciones por lista, nunca contenido ni secretos—, ventana en memoria de 100, lectura de la cola del journal propio con escaneo acotado y fusión sin duplicar, y vista en el panel con fuente y degradado dichos |
| 7 | Webhook y cierre de la fase 3 | `feature/webhook-cierre-fase3` | hecho en local, sin subir: webhook genérico opcional por `PODPOT_WEBHOOK_URL` —sin URL cero llamadas y sin comparar, foto inicial sembrada sin avisar, una vez por transición a fallida y de recuperación en servicios gobernados, estado desconocido que no fabrica transiciones, payload de claves exactas, plazo y un reintento con desenlace en últimas acciones—, vigilante interno de jobs retirado entero, documentación en estado hecho y este plan archivado |

## Decisiones que aplica la fase

- Logs de journald por unidad más salida de acciones en el
  mismo flujo por tarjeta; `LogDriver=` no journald como
  discrepancia visible, sin mezclar fuentes duplicando
  líneas. Vivo con cola inicial, filtro por servicio,
  búsqueda sobre lo cargado, descarga de lo visible, anillo
  acotado y lectores apagados cuando nadie mira.
- Híbrido cerrado: D-Bus para unidades, API de Podman para
  contenedores y CLI solo donde es canónica —generador en
  `--dryrun` y `journalctl` para logs—.
- Down para los contenedores, retira la red solo si ninguna
  otra tarjeta la usa y nunca borra volúmenes, imágenes ni
  archivos, con confirmación de lista exacta.
- Build separado sin reiniciar contenedores, con aviso de
  compartido y botón desactivado con motivo sin `.build`.
- Update manual descarga y construye lo referenciado y
  reinicia solo lo que corría y cambió de digest; parada se
  queda parada y el fallo se nombra sin reiniciar a medias.
  El gobierno del auto-update, la comprobación, la vuelta
  atrás y Ajustes son fase 5.
- Registro de acciones en el journal de podpot con usuario
  OIDC, tarjeta, acción y resultado, últimas acciones en el
  panel, sin base de datos y nunca contenido ni secretos.
- Webhook genérico opcional de fallida y recuperación; sin
  URL configurada, cero llamadas. Cero telemetría.
- Tarjeta propia protegida: Stop, Down y borrar bloqueados
  con motivo; Restart y Update con aviso de corte.
- Fuera con su fase: consumo, terminal y limpieza fase 4;
  actualizaciones gobernadas y ajustes fase 5; despliegue
  especificado completo con HOME completo y bilingüismo
  fase 6.

## Criterios de salida de la fase

Comprobados al cerrar, PR a PR contra `development` con CI en
verde en cada fusión —el PR 7, en local con la verificación
de la casa y CI pendiente de su subida—:

- Logs de tarjeta desde journald mezclados con acciones,
  con cola, vivo, reanudación sin duplicar, filtro,
  búsqueda, descarga, anillo acotado y lectores que
  duermen; sin fuente Podman ni visor por servicio separado.
- Start, Stop, Restart, Down, Build y Update como trabajos
  con progreso, salida en el flujo, serialización por
  tarjeta y resultado por elemento; ningún parcial resumido
  como éxito.
- Down con lista exacta, Build sin reiniciar y Update por
  digest con sus fallos dichos por servicio.
- Registro completo y últimas acciones visibles sin base de
  datos ni secretos; webhook una vez por transición y sin
  URL cero llamadas.
- README y `AGENTS.md` en estado hecho con limitaciones y
  fases nombradas; CI en verde en cada PR.
- Puerta de release abierta al cerrar —y sigue abierta—:
  ejemplo probado en la máquina de Lorenzo con el generador
  montado contra su Podman real y el journal montado y leído
  de verdad con sus permisos, expansión de `%h`/`%t`
  comprobada, ligereza medida allí y tabla de
  `docs/ligereza.md` rellenada, notas con la ruptura de la
  API de accionar —`202` con trabajo— y aprobación expresa
  antes de `main` o release. La fase rompe esa API y pedirá
  subida de minor al publicar mientras la mayor sea 0; la
  versión sigue 0.3.1 hasta la release que Lorenzo apruebe.
  El cierre de esta fase no cierra la puerta.

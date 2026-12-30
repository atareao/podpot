# PLAN-036 — Fase 4: consumo, terminal y limpieza

Plan de la fase 4 de podpot: completar la paridad visible
con dockrs que las fases anteriores dejaron nombrada y
sin construir. Consumo muestreado solo si se mira, con
gráfica de 2 minutos y agregación por tarjeta; terminal
solo dentro del contenedor, con su shell y su usuario,
tras reautenticación y muerta al cerrar la pestaña;
limpieza protegida por referencias, con lista exacta por
categoría, espacio estimado o desconocido y volúmenes
reforzados. Se ejecuta en PR secuenciales a
`development`, cada uno con su change de OpenSpec
aprobado antes que el código y el panel habitable tras
cada fusión. No se fusiona nada a `main` ni se publica
release durante la fase: la puerta sigue abierta
(ejemplo probado en el entorno de Lorenzo —generador y
journal montados leídos de verdad—, ligereza medida allí
también mirando con el colector despierto, consumo y
terminal contra su Podman real, limpieza sin tocar lo
referenciado en su casa y aprobación expresa). El plan
completo con decisiones marcadas y riesgos vive en el
plan de fase 4 entregado a Lorenzo el 2026-12-30.

## PR de la fase

| Orden | PR | Rama | Estado |
|---:|---|---|---|
| 1 | Colector de consumo | `feature/usage-collector` | fusionado en el PR #104: puerto de medición sobre la API compat, colector que duerme con ventana de 60 y gracia de 15 segundos, agregación por tarjeta honesta y canal SSE con degradado dicho |
| 2 | Consumo en el panel | `feature/usage-panel` | fusionado en el PR #105: suscripción de la pantalla que despierta y suelta el colector, cifras por tarjeta, servicio y externo, gráfica SVG propia de 2 minutos en tarjeta y ficha con huecos y resumen, parciales y ausencias enseñados y recuentos titulados como recuentos |
| 3 | Terminal en backend | `feature/terminal-backend` | fusionado en el PR #106: puerto de exec con shell probada en orden fijo antes de abrir, WebSocket tras la cerradura con reautenticación antes de aceptar, protocolo binario/control con topes, una sesión por servicio y cuatro en total con reserva, muerte al cerrar con retirada forzada, cierre dicho si el contenedor se para a mitad y registro de apertura y rechazos sin tecleo |
| 4 | Terminal en el panel | `feature/terminal-panel` | fusionado en el PR #107: botón por servicio en tarjeta y ficha con motivos escritos, xterm.js diferido en chunk propio con presupuesto guardado y medido en CI, diagnóstico legible de rechazos sin abrir sesión, redimensionado y cierre que mata la sesión |
| 5 | Limpieza protegida | `feature/protected-cleanup` | hecho en local, sin subir: elegibilidad contra referencias con bloqueo entero ante foto incompleta, espacio estimado o desconocido bajo demanda sin recorrer volúmenes, caché sin etiqueta una a una sin prune, página diferida con lista exacta y selección por elemento, volúmenes con nombre escrito, reauth en plan y ejecución, trabajo sin tarjeta dueña con re-resolución y parcial sin forzar, registro sin contenido |
| 6 | Cierre de la fase 4 | por fijar | pendiente: guías, estado hecho, guardas de publicación con prueba negativa y este plan archivado con la puerta abierta |

## Decisiones que aplica la fase

- Consumo como dockrs, muestrear solo si se mira: cada
  2 segundos con el panel abierto, ventana de 2 minutos,
  colector dormido sin suscriptores y primera lectura
  inmediata sin datos viejos como actuales. La tarjeta
  suma solo sus servicios; parado o fallido no inventa
  consumo. Los externos enseñan su cifra en su zona.
- Terminal solo dentro del contenedor en marcha, con su
  shell y su usuario, sin elevar a root por defecto, nada
  en el anfitrión y sesión muerta al cerrar la pestaña.
  Reautenticación delicada y apertura registrada sin lo
  tecleado. Terminal en la tarjeta propia bloqueada con
  motivo y en externos no ofrecida, según la decisión
  marcada del plan.
- Limpieza protegida por referencias: lo referenciado
  por un Quadlet queda fuera corra o no corra; solo
  huérfanos reales por categoría con lista exacta y
  espacio estimado o desconocido, sin botón genérico ni
  prune, volúmenes con nombre escrito y reautenticación.
  Los externos solo salen por esta página.
- Híbrido cerrado: API de Podman por el socket de usuario
  para consumo y terminal, D-Bus para unidades y CLI solo
  donde es canónica. El socket no se expone jamás fuera
  de la máquina y ninguna pieza añade CLI de Podman a la
  imagen.
- Tarjeta propia protegida: consumo y logs visibles,
  Stop, Down y borrar bloqueados con motivo, Restart y
  Update con aviso de corte y su imagen fuera de la
  limpieza.
- Fuera con su fase: gobierno del auto-update,
  comprobación, vuelta atrás y Ajustes fase 5 —la imagen
  anterior protegida por vuelta atrás se añade sobre este
  cálculo allí—; despliegue especificado completo con
  HOME completo y bilingüismo fase 6. Sin histórico de
  consumo más allá de 2 minutos ni limpieza programada.

## Criterios de salida de la fase

- El consumo se muestrea cada 2 segundos solo si se mira,
  con gráfica de 2 minutos, agregación honesta con
  parciales dichos, externos con su cifra y colector
  dormido sin suscriptores; ningún dato viejo como actual
  y ningún parado con consumo inventado.
- La terminal abre solo dentro de contenedores en marcha
  gobernados, con su shell y su usuario, tras
  reautenticación reciente, muere con la pestaña, respeta
  sus límites y su apertura queda registrada sin lo
  tecleado; nada en el anfitrión, en externos ni en la
  propia.
- La limpieza ofrece solo huérfanos reales por categoría
  con lista exacta y espacio estimado o desconocido,
  nunca lo referenciado, sin botón genérico ni prune, con
  volúmenes reforzados y parcial dicho por elemento.
- La cerradura sigue intacta sobre las superficies
  nuevas y ningún secreto, tecleo ni salida de terminal
  aparece en journal, errores, webhook ni últimas
  acciones.
- La primera carga no paga xterm.js ni librería de
  gráficas, y los chunks diferidos nuevos tienen
  presupuesto guardado con la cifra de CI.
- README y `AGENTS.md` en estado hecho con lo que falta
  nombrado por fase; CI en verde en cada PR.
- Puerta de release abierta al cerrar: ejemplo probado en
  la máquina de Lorenzo, ligereza medida allí en reposo y
  mirando, consumo y terminal contra su Podman real,
  limpieza sin tocar lo referenciado en su casa y
  aprobación expresa antes de `main` o release. Cerrar la
  fase no cierra la puerta.

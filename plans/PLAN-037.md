# PLAN-037 — Fase 5: actualizaciones y ajustes

Plan de la fase 5 de podpot: gobernar el auto-update
nativo de Podman sin reinventarlo, con Ajustes
persistentes en HOME, comprobación sin descargar,
actualizar seleccionados o todo y vuelta atrás manual y
automática. Se ejecuta en PR secuenciales a
`development`, cada uno con su change de OpenSpec antes
que el código y el panel habitable tras cada fusión. No
se fusiona nada a `main` ni se publica release durante
la fase: la puerta sigue abierta —ejemplo probado en la
máquina de Lorenzo con generador y journal montados,
ajustes persistidos con los montajes del ejemplo,
temporizador contra su systemd real, comprobación contra
sus registros, vuelta atrás contra su Podman real,
limpieza sin ofrecer la imagen anterior protegida,
ligereza medida allí también con comprobación periódica
armada y aprobación expresa—.

## PR de la fase

1. **Ajustes y estado persistente en HOME, con mudanza
   del webhook.** Hecho en local en
   `feature/settings-home`: ajustes TOML con guardado
   atómico, origen enseñado, claves desconocidas
   conservadas, corrupto con copia previa, estado de
   actualizaciones separado vacío y versionado, API tras
   la cerradura con reautenticación solo al cambiar la
   URL, webhook gobernado desde Ajustes con la variable
   como semilla heredada y aplicación en caliente,
   página diferida `/ajustes`, montajes mínimos en el
   ejemplo y guía `docs/ajustes.md`. La política por
   defecto se guardaba y se enseñaba sin aplicarse aún
   a ningún servicio. Fusionado en el #111.
2. **Política `AutoUpdate=` gobernada, defecto al crear
   y aplicar a existentes.** Hecho en local en
   `feature/autoupdate-policy`: declarada contra
   efectiva con mezclada dicha y pendiente hasta
   recrear, interruptor por servicio y tarjeta con
   plan exacto, reescritura de una sola línea validada
   con el generador, copias previas, una recarga y
   ningún reinicio, bloqueos de referencia con salida,
   defecto de Ajustes en la plantilla de creación
   enseñado antes de guardar, botón de aplicar a
   existentes con exclusiones, reautenticación y
   parcial por elemento, propia sin activarse desde el
   panel y guía
   `docs/politica-autoactualizacion.md`. Fusionado en
   el #112.
3. **Temporizador nativo gobernado y página de
   actualizaciones.** Hecho en local en
   `feature/autoupdate-timer`: puerto systemd acotado a
   los dos nombres fijos con su doble, degradados con
   remedio, hora diaria con drop-in propio con reset,
   copia, huella, recarga y verificación, inmediata
   como trabajo esperando el job nativo con poda leída
   o desconocida, página diferida con políticas activas
   sin temporizador avisadas y en seco dicha pendiente
   del PR 4, aviso real en el modelo, montaje mínimo de
   drop-ins en el ejemplo y guía
   `docs/temporizador-autoactualizacion.md`. Fusionado
   en el #113.
4. **Comprobación manual sin descargar.** Hecho en
   local en `feature/update-check`: cliente directo de
   registro v2 con token, credencial solo del
   `AuthFile=` alcanzable o del archivo del usuario
   montado, redirecciones seguras y errores
   clasificados; comparación local para `local`,
   `.image` y `.build` sin ejecutar nada; fuentes
   deduplicadas sin resolver nombres cortos; trabajo
   sin reautenticación con lista agrupada, marca que
   caduca, estado anotado y en seco sobre políticas
   efectivas; guía
   `docs/comprobacion-actualizaciones.md`. Fusionado en
   el #114.
5. **Actualizar seleccionados o todo y comprobación
   periódica.** Hecho en local en
   `feature/update-global-periodic`: motor de Update
   generalizado a selección de varias tarjetas con plan
   exacto, fuentes deduplicadas, propia solo expresa,
   parada sin levantar y resumen por servicio; imagen
   anterior y candidata anotadas antes de descargar y
   protegidas en limpieza adelantando esa pieza del
   PR 6; planificador que duerme según Ajustes con
   recuperación sin ráfaga, coordinación con el
   temporizador nativo la misma noche, webhook de
   disponible una vez por digest y página con selección,
   todo, resumen y estado de la periódica; guía
   `docs/actualizacion-global-periodica.md`. Fusionado
   en el #116.
6. **Vuelta atrás manual y protección en limpieza.**
   Hecho en local en `feature/manual-rollback`: puerto
   de reetiquetado separado por la API compat, plan
   exacto con todos los que comparten la referencia y
   bloqueo si alguno no entra, reetiquetado de la
   anterior con la referencia efectiva sin editar el
   Quadlet, reinicio solo de lo que corría y parado
   pendiente de arranque, marca revertida en tarjeta y
   ficha con aviso del temporizador nativo, candidata
   bloqueada en comprobación y global y confirmación
   expresa en Update manual, descarte que reetiqueta la
   candidata sin reiniciar y libera la protección,
   caducidad por plazo y limpieza sin ofrecer la
   protegida; guía `docs/vuelta-atras-manual.md`.
   Fusionado en el #117.
7. **Vuelta atrás automática y vigilancia acotada.**
   Hecho en local en `feature/rollback-auto`: observación
   persistida armada al reiniciar con imagen cambiada o
   al observar el cambio del temporizador nativo con
   anterior conocida, ventana de Ajustes, señales de
   unidad fallida, bucle por contador y healthcheck
   *unhealthy* tras su periodo declarado, cancelación a
   mano dicha, vigilancia que duerme fuera de ventana con
   lecturas acotadas solo de lo observado, vuelta por el
   mismo mecanismo del PR 6 con actor `podpot`, webhook
   de vuelta una vez y marca en tarjeta y ficha; guía
   `docs/vuelta-atras-automatica.md`. Pendiente de subida,
   CI y fusión por orden expresa.
8. Cierre de la fase 5. Pendiente.

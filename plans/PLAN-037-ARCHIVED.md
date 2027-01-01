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
   `docs/vuelta-atras-automatica.md`. Fusionado en el
   #118.
8. **Cierre de la fase 5.** Este PR, en
   `chore/phase5-closeout`: README EN/ES y `AGENTS.md` en
   estado hecho con las fases 0 a 5 cerradas al fusionar
   el cierre y lo que falta nombrado —despliegue
   especificado completo y bilingüismo, fase 6—, barrido
   de restos y promesas torcidas, guardas de publicación
   de la fase con prueba negativa y este plan archivado
   con la puerta abierta; sin subida de versión, sigue
   0.3.1.

## Criterios de salida comprobados al cerrar

- [x] Ajustes guardados en HOME, aplicados sin reiniciar
  y registrados, con arranque y cerradura fuera del
  panel y webhook mudado sin romper la variable
  heredada: ajustes y estado TOML atómicos con origen
  enseñado, desconocidas conservadas y corrupto con
  copia en el #111, guía `docs/ajustes.md`; la variable
  queda como semilla heredada y Ajustes manda.
- [x] Política visible y cambiable por servicio y
  tarjeta, defecto aplicado a nuevos y a existentes con
  lista exacta, y marca pendiente hasta recrear el
  contenedor: declarada contra efectiva con mezclada
  dicha, interruptor con plan exacto validado con el
  generador y ningún reinicio en el #112, guía
  `docs/politica-autoactualizacion.md`.
- [x] Temporizador nativo visible, activable, parable,
  con hora cambiable, comprobación en seco y
  actualización inmediata, o degradado dicho con
  remedio: puerto acotado a los dos nombres fijos,
  drop-in propio con reset y verificación, inmediata
  como trabajo y página de actualizaciones en el #113,
  en seco sobre políticas efectivas en el #114, guía
  `docs/temporizador-autoactualizacion.md`.
- [x] Comprobación manual y periódica sin descargar, con
  marca en tarjeta y página, coordinación con el
  temporizador y errores clasificados: cliente directo
  de registro v2 y comparación local en el #114,
  periódica que duerme según Ajustes con recuperación
  sin ráfaga y coordinación la misma noche en el #116,
  guías `docs/comprobacion-actualizaciones.md` y
  `docs/actualizacion-global-periodica.md`.
- [x] Actualizar seleccionados o todo lo disponible con
  lista exacta y resumen de cambios, fallos y vueltas
  atrás u observaciones: motor generalizado a varias
  tarjetas con plan exacto confirmado, propia solo
  expresa, parada sin levantar y resumen por servicio
  en el #116; la observación abierta se dice abierta.
- [x] Vuelta atrás manual y automática sin editar el
  Quadlet, con marca de revertida, bloqueo respetado por
  podpot y aviso de que el nativo no lo obedece:
  reetiquetado con plan exacto y compartidos, descarte
  y caducidad en el #117; observación persistida con
  señales exactas, lento sin señal que no vuelve,
  cancelación a mano dicha y vigilancia acotada en el
  #118, guías `docs/vuelta-atras-manual.md` y
  `docs/vuelta-atras-automatica.md`.
- [x] Limpieza sin ofrecer la imagen anterior protegida
  ni la candidata bloqueada hasta descarte o plazo:
  protección adelantada en el #116 y completada con
  plazo, descarte y estado ilegible bloqueando imágenes
  en el #117, sobre el cálculo de la fase 4.
- [x] Documentación en estado hecho con lo que falta
  nombrado por fase y guardas de publicación con prueba
  negativa: este cierre, con fase 6 —despliegue
  especificado completo y bilingüismo— nombrada como lo
  que falta.
- [x] CI en verde en cada PR de la fase: #111, #112,
  #116 y #117 tras arreglos dichos, #113, #114 y #118 a
  la primera; el CI de este cierre queda para su pasada.
- [ ] Puerta de release: **abierta, sin excepción**. No
  `main`, no release, hasta probar el ejemplo en la
  máquina de Lorenzo —`%h`/`%t`, generador montado contra
  su Podman real, journal montado leído de verdad,
  consumo y terminal contra su Podman real, limpieza sin
  tocar lo referenciado en su casa, ajustes y estado
  persistidos en su HOME con los montajes mínimos,
  webhook mudado y de disponible y de vuelta contra su
  receptor real, política cambiada con la etiqueta
  efectiva tras recrear, temporizador contra su systemd
  real con su hora y su inmediata, comprobación contra
  sus registros con sus credenciales, actualización
  global y vuelta atrás manual y automática contra su
  Podman real con referencia compartida y servicio lento
  sin healthcheck, y limpieza sin ofrecer la anterior
  protegida en su casa—, medir ligereza allí en reposo,
  mirando con el colector despierto, con la periódica
  armada, durante una comprobación y con vigilancia de
  vuelta atrás en ventana, rellenar `docs/ligereza.md` y
  su aprobación expresa. Sin subida de versión en la
  fase: sigue 0.3.1 y la minor por las rupturas va con
  la release aprobada.

# podpot — Instrucciones para agentes

> Las directivas globales del entorno (OpenSpec SDD + TDD, tags de estado,
> gitflow + gitmoji, planes/documentación, subagentes, ahorro de contexto) se
> inyectan en cada sesión desde la configuración global del agente. Aquí solo
> lo **específico de este repositorio**; no se repiten.

**Qué es podpot:** panel web para gestionar **Quadlets de Podman** de la
instancia **rootless** de systemd de usuario. La especificación de producto
nueva manda sobre el estado anterior: paridad funcional con dockrs sobre
Quadlets, tarjetas por etiqueta `podpot.stack`, recursos sin dueña, tres
verdades con discrepancias visibles, OIDC obligatorio fuera de loopback y
despliegue como contenedor con su propio Quadlet.

**Estado: fases 0, 1, 2, 3, 4, 5 y 6 cerradas en
`development` al fusionar el cierre de la fase 6; la
fase 5 cerró con su
PR 1 —Ajustes y estado en HOME con mudanza del webhook—
fusionado en el #111, su PR 2 —política `AutoUpdate=`
gobernada, defecto al crear y aplicar a existentes—
fusionado en el #112, su PR 3 —temporizador nativo
gobernado y página de actualizaciones— fusionado en el
#113, su PR 4 —comprobación manual sin descargar—
fusionado en el #114, su PR 5 —actualizar seleccionados
o todo y comprobación periódica— fusionado en el #116,
su PR 6 —vuelta atrás manual y protección en limpieza—
fusionado en el #117 y su PR 7 —vuelta atrás automática
y vigilancia acotada— fusionado en el #118; sin
release. La fase 6 cerró con su PR 1 —despliegue completo
en el ejemplo, HOME entero y sockets con degradados
dichos y guía `docs/despliegue.md`— fusionado en el
#120, su PR 2 —generador gobernado, SELinux fino e
identidad propia automática— fusionado en el #121 y su
PR 3 —publicación preparada y botón de versión, GHCR y
versionado escritos, workflow de release auditado sin
tocarlo con los cambios para la interfaz web listados
en `docs/publicacion.md` y vuelta atrás de podpot
documentada— fusionado en el #122 y su PR 4 —cimientos
de traducción: diccionarios por idioma y zona con claves
tipadas, preferencia en Ajustes y selector en cabecera
al instante, shell, principal sin tarjetas y Ajustes
bilingües, resto del panel en español hasta el PR 5—
fusionado en el #123 y su PR 5 —panel entero bilingüe:
tarjetas y ficha, editor, crear, diálogos, limpieza,
actualizaciones, terminal y registros por zonas con
paridad tipada, errores por código en todo el panel y
fechas, números y plurales por idioma— fusionado en
el #124 y su PR 6 —documentación bilingüe: README en
inglés puerta principal con español enlazado, guías
vivas con gemela en el otro idioma y paridad guardada
e históricos solo en español con nota de archivo—
fusionado en el #125 y su PR 7 —cierre de la fase:
estado hecho, barrido de restos, guardas con prueba
negativa y plan archivado con la puerta abierta— hecho
en local en `chore/phase6-closeout`, cerrado al
fusionarlo. Lo que falta no es una fase: es la puerta
de release, probar el ejemplo completo en la máquina
de Lorenzo y medir la ligereza allí antes de `main` o
release. Hay código, tests y CI. La fase 0 (seguridad y publicación inmediata) quedó
archivada en `plans/PLAN-032-ARCHIVED.md` y la fase 1 (modelo nuevo:
descubrimiento, tres verdades, tarjetas y recursos, acciones adaptadas
al grafo, creación con tres caminos y retirada del modelo anterior) en
`plans/PLAN-033-ARCHIVED.md` y la fase 2 (editor seguro y ciclo de
vida por capas: guardado validado con el generador, referenciados
editables, mover y renombrar por etiqueta, borrado por capas y
retirada de la vía tipada) en `plans/PLAN-034-ARCHIVED.md` y la
fase 3 (acciones completas y logs de journald: hub por tarjeta,
trabajos de acción, Down, Build, Update, últimas acciones y
webhook de fallida y recuperación, con el vigilante interno de
jobs retirado) en `plans/PLAN-035-ARCHIVED.md` y la
fase 4 (consumo que solo muestrea si se mira, terminal solo
dentro del contenedor y limpieza protegida por referencias)
en `plans/PLAN-036-ARCHIVED.md` y la fase 5
(actualizaciones gobernadas y ajustes: Ajustes y estado
en HOME, política y temporizador nativos gobernados,
comprobación sin descargar, actualización global y
periódica y vuelta atrás manual y automática) en
`plans/PLAN-037-ARCHIVED.md` y la fase 6 (despliegue
especificado completo y bilingüismo: HOME entero y
sockets, generador gobernado, SELinux e identidad
automática, publicación preparada con botón de versión,
panel entero y guías vivas bilingües) en
`plans/PLAN-038-ARCHIVED.md`. La puerta de release sigue abierta, sin excepción: ejemplo
Quadlet probado en la máquina de Lorenzo —incluido que `%h`
y `%t` expanden, que el generador montado valida contra su
Podman real, que el journal montado se lee de verdad con sus
permisos, consumo y terminal contra su Podman real y
limpieza sin tocar lo referenciado en su casa, HOME entero montado con los referenciados repartidos editables, ajustes persistidos en su HOME, webhook mudado contra su receptor real y política cambiada contra su Podman real con la etiqueta efectiva comprobada tras recrear, temporizador contra su systemd real, comprobación contra sus registros, actualización global y vuelta atrás manual y automática contra su Podman real, webhook de disponible y de vuelta contra su receptor real y limpieza sin ofrecer la anterior protegida, identidad automática en su despliegue y botón de versión contra GHCR real—, ligereza
medida allí en reposo, mirando con el colector despierto, con la periódica armada, durante una comprobación y con vigilancia de vuelta atrás en ventana,
tabla de `docs/ligereza.md` rellenada y aprobación expresa
antes de `main` o release. No presentes el objetivo como si ya existiera, ni el
estado actual como si fuera el objetivo.

## Estado actual frente a objetivo

| Tema | Estado actual | Objetivo | Cambia en |
|---|---|---|---|
| Agrupación | Tarjetas por `Label=podpot.stack=<nombre>`, clave fija, y propia sin etiqueta; sin prefijo, sin `groups.toml` leído y sin API vieja de unidades | Igual | Hecho en fase 1 |
| Descubrimiento | Raíz de `~/.config/containers/systemd`, sin recursión ni drop-ins; accionar y logs solo sobre lo descubierto en la raíz, por nombre de archivo | Igual | Hecho en fase 1 |
| Tipos | Cinco tipos gobernados creables y editables como texto en el editor; `.pod`, `.kube` y `.artifact` no soportados | Igual | Hecho en fase 2 PR 2 |
| Recursos | Ficha propia sin dueña, referencias desde tarjetas, compartido con quién; la tarjeta solo acciona sus `.container` | Igual | Hecho en fase 1 |
| Editor | Editor de texto en ruta diferida con resaltado propio y guardado seguro: generador `--dryrun` en contexto, conflicto por huella con diferencia, copia previa restaurable desde la ficha y marca de cambio pendiente con botón; creación que termina en editor; sin generador alcanzable no se guarda ningún Quadlet y su editor es de solo lectura; sin formulario tipado ni guarda canónica; archivos referenciados editables resueltos contra el modelo —secretos incluidos, reauth al abrir, copia/conflicto/atómico sin generador ni recarga, enlace editado en su destino y montaje que falta enseñado—; mover servicio y renombrar tarjeta reescribiendo solo la etiqueta con plan exacto por huellas, validación del conjunto, una recarga sin reiniciar y parcial restaurado y dicho; borrado por capas con plan exacto, preflight entero, copias previas de bytes, casilla de objeto real sin marcar, nombre de volumen escrito y puerto de borrado de Podman separado sin forzado | Igual | Hecho en fase 2 |
| Logs | journald por tarjeta con hub compartido, anillo, reanudación y visor con filtro, búsqueda y descarga; sin journal montado, degradado dicho sin vuelta a Podman; la salida de los trabajos de acción entra mezclada con origen distinguible sin escribirse en el journal | Igual | Hecho en fase 3 PR 1 y 2 |
| Consumo | Colector que duerme si nadie mira y panel que lo enseña: puerto de medición separado sobre la API compat —una petición acotada por contenedor en marcha, concurrencia máxima de cuatro—, muestreo cada 2 segundos solo con suscriptores del canal `GET /api/v1/usage/stream`, ventana de 60 muestras por contenedor y tarjeta, gracia de 15 segundos tras la que duerme y suelta la ventana, primera lectura inmediata al volver, agregación por tarjeta solo de sus servicios con parcial y conteo dichos, parado o fallido ausencia sin cero, primera CPU pendiente y degradado dicho sin cifras; la pantalla principal suscribe el canal al montar —eso despierta el colector— y lo suelta al salir, cifras por tarjeta, servicio y externo contenedor, gráfica SVG propia de 2 minutos en tarjeta y ficha de servicio con huecos y resumen en texto, sin librería de gráficas, y recuentos de la cabecera titulados como recuentos | Igual | Hecho en fase 4 PR 1 y 2 |
| Terminal | Backend y panel hechos: botón por servicio en tarjeta y ficha, desactivado con el motivo escrito junto a él en parado, fallido, bloqueado, archivo inválido o propia, sin botón en recursos ni externos; diálogo con xterm.js y addon de ajuste en carga diferida en chunk `vendor-terminal` con presupuesto guardado y fuera de la primera carga, tamaño inicial en la query, redimensionado por observador, estados enseñados sin fingir, rechazo diagnosticado por `POST …/terminal/check` —repite las comprobaciones sin reservar, abrir ni registrar— con reautenticación guiada sin abrir sola, y cierre del diálogo que desmonta la vista y mata la sesión; WebSocket `GET /api/v1/model/entities/{file}/terminal/stream` en su mitad del router tras gate, Host, Origin y reautenticación reciente antes de aceptar y de crear exec, identidad por archivo resuelta contra el modelo sin fallback al nombre crudo, propia bloqueada con motivo y externos sin ruta; puerto de exec separado sobre la API compat por el socket con flujo secuestrado en conexión propia, shell probada en orden fijo `/bin/bash`, `/bin/sh`, `/bin/ash` con exec corto sin tty antes de abrir —sin shell `422 terminal_no_shell` sin inventar una—, sin usuario declarado ni privilegios y entorno mínimo de solo `TERM`; binario es la tty y texto JSON control de redimensionado y eventos `ready`/`closed`, topes de mensaje en ambas direcciones; una sesión por servicio y cuatro en total con reserva antes del exec, muerte al cerrar el WebSocket con retirada libpod forzada y cierre dicho si el contenedor se para a mitad sin reconectar solo; apertura y rechazos en el registro de acciones sin tecleo ni salida, con etiqueta en últimas acciones | Igual | Hecho en fase 4 PR 3 y 4 |
| Limpieza | Página diferida `/limpieza` enlazada desde la principal y desde externos como su única salida: elegibilidad pura contra foto de una sola lectura —instantánea, inventario detallado y bloqueos del descubrimiento—, conjunto protegido por referencias de archivo y nombre crudo, recursos declarados, imagen de servicio parado y de inicialización de volumen, uso de cualquier contenedor existente, propia, infra, padre de imagen y redes de sistema; bloqueo entero dicho ante capa degradada, archivo no soportado o inválido, clave no modelada, referencia rota o ambigua, duplicados o uso desconocido; categorías contenedores parados, imágenes sin referencia, caché sin etiqueta una a una sin prune, redes y volúmenes, con espacio estimado etiquetado, desconocido fuera del total y sin recorrer volúmenes ni foto de disco; plan y ejecución `POST /api/v1/cleanup/plan` y `POST /api/v1/cleanup` en mutaciones con reauth en las dos, selección exacta, nombre de volumen comprobado en servidor, trabajo `cleanup` sin tarjeta dueña serializado global y por tarjeta, re-resolución al ejecutar y al arrancar, parcial por elemento sin forzar y registro sin contenido; imagen anterior y candidata anotadas protegidas mientras el plazo o el bloqueo de revertida vigan —descartar o caducar libera— y estado ilegible bloqueando imágenes y caché dicho | Igual | Hecho en fase 4 PR 5 y fase 5 PR 5 y 6 |
| Trabajos | Start, Stop, Restart, Down, Build y Update como trabajos en segundo plano: preflight entero antes de nacer —bloqueado contesta `200` sin trabajo—, `202` con el trabajo, serialización por claves de tarjeta/recurso, máximo 4 en curso, solo se cancela lo encolado, progreso por SSE con instantánea y trabajo entero, salida retenida 500 líneas y ventana de 100 trabajos en memoria perdida al reiniciar y dicha; Down con plan exacto confirmado en dos llamadas, reauth siempre, orden fijo parar y retirar solo la red no compartida sin forzado y parcial por capas; Build con plan ligero confirmado en dos llamadas, `.build` referenciados deduplicados con aviso de compartido, reinicio de su unidad con plazo largo y ningún contenedor reiniciado, botón desactivado con motivo sin `.build` y unidad del build en el hub de logs de la tarjeta; Update con plan exacto confirmado en dos llamadas, fuentes deduplicadas en secuencia —pull de registro por API con `AuthFile=` bloqueado por servicio, `.image` y `.build` por D-Bus con plazo largo—, digest como identificador resuelto antes y después, reinicio solo de lo que corría y cambió, parada que se queda parada, no comprobable dicho sin reiniciar, propia en marcha con aviso de corte y reauth, ficha del `.image` que descarga sin reiniciar y unidades de `.image` y `.build` en el hub; registro de acciones con marca y payload estructurado en el journal propio —incluidos inicio/cierre de sesión y denegaciones por lista, nunca contenido ni secretos—, ventana en memoria de 100 y vista de últimas acciones desde el journal propio con degradado dicho y montaje que falta; webhook genérico opcional por `PODPOT_WEBHOOK_URL` —sin URL cero llamadas y sin comparar, foto inicial sembrada sin avisar, una vez por transición a fallida y de recuperación solo en servicios gobernados, estado desconocido que no fabrica transiciones, payload de claves exactas sin logs ni secretos ni la URL, plazo 5 s y un reintento como mucho con desenlace en últimas acciones, mudado a Ajustes en el PR 1 de la fase 5 con la variable como semilla heredada y reconstrucción en caliente— y vigilante interno de jobs de systemd retirado entero | Igual | Hecho en fase 3 |
| Acceso a systemd/Podman | Híbrido: D-Bus directo, API de Podman para inventario detallado, borrado de huérfanos, pull de registro, medición de consumo y terminal por exec, generador Quadlet por CLI canónica en `--dryrun` y `journalctl` para logs | Igual | Hecho en fase 3 PR 1 y 5 y fase 4 PR 1 y 3 |
| Autenticación | Cerradura de exposición desde el PR 3, lista permitida aplicada desde el PR 4, superficie HTTP endurecida desde el PR 5 y reautenticación delicada con guardas provisionales desde el PR 6: sin OIDC solo loopback; fuera de loopback, hosts, redirect HTTPS y secretos por archivo; autenticarse no basta —`sub`, email verificado o grupo—, revalidación por petición y sesión de 7 días; `Host` permitido, CSRF `x-podpot-request` en mutaciones, Origin en mutaciones/SSE, CSP y cabeceras, cuerpo de API ≤ 1 MiB y salud mínima; guardar, crear y restaurar en el editor, abrir/guardar/restaurar referenciados, mover y renombrar por etiqueta, borrar, Down, limpiar, abrir terminal y reiniciar la unidad propia exigen `auth_time` ≤ 15 min (`reauth_required`), la identidad propia —declarada (`PODPOT_SELF_UNIT`/`PODPOT_SELF_QUADLET`, que manda si está) o detectada por contenedor propio cruzado con el inventario, con unión protegida y conflicto enseñado en contradicción o ambigüedad— no se para, no se baja con Down, no se borra, no se mueve ni se renombra ni recibe uniones (`protected_unit`) y su Quadlet se edita validada sin aplicar hasta el reinicio, acciones y logs solo sobre Quadlets reconocidas (`unit_not_found`) y el fake no existe en release | Igual | Hecho en fase 6 PR 2 |
| Persistencia | Sin base de datos: `DATABASE_URL` presente es error de arranque; Ajustes en `~/.config/podpot/settings.toml` con guardado atómico, origen enseñado, desconocidas conservadas y corrupto con copia, estado de actualizaciones separado en `~/.local/state/podpot/update-state.toml`, página diferida `/ajustes` y HOME completo montado con degradado dicho sin él | Igual | Hecho en fase 5 PR 1 y fase 6 PR 1 |
| Política | `AutoUpdate=` gobernada sin reinventar el auto-update nativo: declarada normalizada contra efectiva desde la etiqueta con alias histórico, pendiente hasta recrear, tarjeta mezclada dicha y aviso real según el estado del temporizador; interruptor por servicio y tarjeta con plan exacto en dos llamadas, reescritura de una sola línea byte a byte, validación del conjunto con el generador, copias previas, una recarga y ningún reinicio, bloqueos de referencia para `registry` con salida y estricto ante plan cambiado; defecto de Ajustes en la plantilla de creación enseñado antes de guardar y botón de aplicar a existentes con lista exacta, exclusiones, reautenticación y parcial por elemento; propia sin activarse desde el panel, con aviso de corte si lleva política a mano y quitarla permitido con reautenticación; registro en llano | Igual | Hecho en fase 5 |
| Temporizador | Nativo gobernado sin reinventarlo: puerto systemd acotado a `podman-auto-update.timer` y `podman-auto-update.service` con nombres fijos, sin unidades del cliente ni guarda de Quadlets; estado, calendario, próxima y último disparo, fragmento y drop-ins enseñados, degradado con remedio para ausente, enmascarado, estático, generado o enlazado sin crear unidades ni desenmascarar; activar habilita y arranca, parar para y deshabilita, con reauth y confirmación; hora diaria con drop-in propio `50-podpot.conf` con reset, copia, huella, recarga, reinicio si estaba activo y verificación de calendario y próximo disparo, ajenos o propio tocado bloquean dicho, quitar vuelve al horario de paquete y sin montaje hora en solo lectura con montaje exacto; inmediata como trabajo esperando el job nativo con poda leída del comando o desconocida; página diferida `/actualizaciones` con políticas activas sin temporizador avisadas y en seco sobre políticas efectivas con el motor del PR 4; registro en llano | Igual | Hecho en fase 5 |
| Comprobación | Sin descargar: cliente directo de registro v2 con HEAD y caída a GET acotado, digest de cabecera o SHA-256 del cuerpo, token Bearer una vez, credencial solo del `AuthFile=` alcanzable o del archivo del usuario montado en memoria y nunca en registro ni estado, redirecciones solo HTTPS salvo loopback sin credencial a otro host, plazo por fuente, concurrencia acotada con serialización por registro y `Retry-After` respetado sin reintentar; nombre corto y digest fijado dichos sin inventar, comparación local para `local`, `.image` —descargada sin aplicar contra en el registro sin descargar— y `.build` sin construir dicho; fuentes deduplicadas sin resolver nombres cortos, trabajo sin reautenticación, lista agrupada con motivo y salida con selección y todo lo disponible de plan exacto, marca en tarjeta y servicio que caduca al comprobar al día, actualizar o cambiar la imagen, última comprobación anotada en el estado persistente con degradado dicho, en seco sobre políticas efectivas, periódica que duerme según Ajustes con recuperación sin ráfaga y coordinación con el nativo la misma noche, webhook de disponible una vez por digest, imagen anterior y candidata anotadas antes de descargar y protegidas en limpieza; registro con resumen y periódica firmada podpot | Igual | Hecho en fase 5 |
| Vuelta atrás | Manual y automática sin editar el Quadlet: imagen anterior y candidata anotadas antes de descargar, reetiquetado de la anterior con la referencia efectiva y plan exacto con compartidos, reinicio solo de lo que corría y parado pendiente de arranque, marca de revertida con candidata bloqueada en comprobación y global durante el plazo de Ajustes y confirmación expresa en Update manual, descarte que reetiqueta la candidata sin reiniciar y libera la protección en limpieza; observación persistida con ventana de Ajustes y señales exactas —unidad fallida, bucle por contador y healthcheck *unhealthy* tras su periodo declarado—, servicio lento sin señal que no vuelve, cancelación a mano dicha, vigilancia acotada solo de lo observado que duerme fuera de ventana, cobertura del temporizador nativo solo con anterior conocida, webhook de vuelta una vez y registro con actor `podpot`; el temporizador nativo no obedece el bloqueo y la ficha lo dice con sus salidas | Igual | Hecho en fase 5 PR 6 y 7 |
| Despliegue | Quadlet propio de ejemplo (`examples/podpot.container`) de despliegue completo: HOME entero en escritura y directorio de ejecución en la misma ruta dentro y fuera, generador del anfitrión montado y nunca empaquetado —rutas conocidas probadas sin declarar, declarada mandando sin caída silenciosa, sonda de versión al arrancar enseñada en volcado, editor y zona de despliegue con aviso si difiere de la del servidor y solo lectura con montaje exacto si no corre dentro—, journal y zona horaria comentados en solo lectura, sin reetiquetado SELinux por defecto con modo leído y diagnóstico en la zona, identidad propia automática que falla hacia proteger, secretos de Podman como archivos, OIDC obligatorio aunque publique en loopback, guía `docs/despliegue.md` como puerta y degradado dicho por pieza ausente; compose retirado | Igual | Hecho en fase 6 PR 1 y 2 |
| Frontend | React + TypeScript + Ant Design; panel entero bilingüe español/inglés por zonas con paridad tipada, compilado e incrustado | Igual | Hecho en fase 6 PR 5 |
| Documentación | README en inglés puerta principal con español enlazado; guías vivas bilingües con gemela enlazada y paridad guardada por publicación; históricos e internos solo en español con nota de archivo | Igual | Hecho en fase 6 PR 6 |
| Publicación | Preparada sin ejecutar: GHCR con etiquetas por versión exacta y `latest`, solo amd64, semántico con minor por ruptura mientras la mayor sea 0, actualización manual y botón de versión de podpot solo al pulsar —digest de `latest` y etiquetas del repositorio declarado, sin descargar ni aviso automático—, vuelta atrás de podpot documentada por versión o digest fijado en `docs/publicacion.md`, workflow de release auditado en seco sin tocarlo con sus cambios listados para la interfaz web —el job de imagen construye hoy el commit anterior al bump— y ligereza por versión con método y condiciones en `docs/ligereza.md` sin cifras inventadas; versión 0.3.1 y sin release | Igual, con la primera release tras la puerta | Hecho en fase 6 PR 3; release, puerta |

## Arquitectura que no cambia

| Tema | Decisión |
|---|---|
| Backend | Rust + **Axum** |
| Frontend | React + TypeScript + **Ant Design** (Vite, pnpm, Vitest) |
| Alcance | **Solo rootless** (systemd de usuario); nunca unidades de sistema |
| Despliegue | **Contenedor** rootless con su propio Quadlet |
| Licencia | **MIT**, Lorenzo Carbonell, 2026, también en el frontend |
| Telemetría | Cero; sin llamadas a casa |

### Por qué D-Bus para las unidades

Una Quadlet **es** una unidad systemd: el estado autoritativo de la unidad vive
en **systemd**, no en Podman, y solo systemd puede accionarla. D-Bus da estado
tipado sin parsear texto y empuje con `PropertiesChanged` para el panel en
vivo por SSE. La API de Podman y la CLI canónica entran donde D-Bus no llega:
consumo, terminal, validación con el generador y logs de journald.

## Spike validado (2026-11-21) — receta que funciona

Probado con podman 6.1.4, systemd 262.1-1-arch, uid 1000 y `Linger=yes` sobre
una unidad desechable y sobre Quadlets reales: `GetVersion`,
`Get(ActiveState)`, `StartUnit`/`StopUnit` y `Get(UnitFileState)` responden
desde el contenedor.

**Receta obligatoria** (ninguna pieza es opcional):

```sh
podman run --rm --userns=keep-id \
  -v /run/user/$UID:/run/user/$UID \
  -e DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$UID/bus \
  -e XDG_RUNTIME_DIR=/run/user/$UID \
  podpot ...
```

- **`--userns=keep-id` es imprescindible.** Sin él, el bus montado existe pero
  **no responde**: el uid del contenedor debe coincidir con el del host. Es el
  fallo más fácil de no diagnosticar.
- No uses `--userns=keep-id` con instalación de paquetes en runtime: con
  keep-id el proceso corre como el usuario del host, no como root, y la
  instalación falla. **Hornea todas las dependencias en la imagen.**
- El bus de usuario se puede montar como socket o como directorio
  `/run/user/<uid>` completo.
- En el host hace falta linger activo para que el usuario y su systemd existan
  sin sesión.

## Trampas que un agente rompería por defecto

- **Nombres de unidad escapados en D-Bus**: el basename crudo no va en las
  rutas de unidad; `-` y `.` se escapan. No pases el nombre sin escapar.
- **`StartUnit`/`StopUnit`/`RestartUnit` son asíncronos**: devuelven un job.
  Confirma por `PropertiesChanged` o consultando el job; no asumas éxito
  inmediato.
- **El nombre de unidad sale del basename del archivo**, no de
  `ContainerName=`: `<stem>.service` para `.container`, `<stem>-volume.service`
  para `.volume`, `<stem>-network.service` para `.network`. `ServiceName=`
  cambia el nombre de la unidad; `ContainerName=` solo el del contenedor.
- Las Quadlets aparecen como unidades **`UnitFileState=generated`**: no las
  trates como unidades normales al filtrar.
- El descubrimiento **solo mira el primer nivel** de la raíz de
  `~/.config/containers/systemd` —o el directorio que resuelva
  `PODPOT_QUADLET_DIR`—, sin recursión y sin drop-ins. Un `groups.toml`
  presente se ignora y no se borra.
- **Parseo conservador**: podpot lee lo necesario para el modelo y las
  referencias; clave desconocida tolerada e inválido solo por gramática,
  UTF-8, sección principal ausente, etiqueta repetida distinta o nombre
  inválido. No te conviertas en segunda verdad frente al generador: la
  validación de verdad es su `--dryrun`, que llega con el editor.
- **Sufijos de unidad por tipo**: `.container` da `<stem>.service`,
  `.volume` da `<stem>-volume.service`, y así con network, image y
  build; `ServiceName=` en `[Install]` cambia el nombre de la unidad y
  `ContainerName=` solo el del contenedor. Archivo, unidad y objeto
  real pueden llevar tres nombres distintos: enlázalos, no los igualas.
- **Referencias por nombre marcadas**: una referencia por nombre crudo
  que casa con el recurso de un Quadlet se enseña como referencia a su
  ficha marcada *por nombre*, porque no crea dependencia en systemd.
  Conflicto de nombre y referencia ambigua bloquean actuar; nunca se
  elige en silencio.
- **Capas degradables**: sin bus, sin socket o sin directorio, la
  instantánea se sirve con la capa marcada degradada y estados en
  `null`/`unknown`, nunca con un 500 ni con estados inventados.
- **Identidad por archivo**: servicio y recurso se identifican por su
  nombre de archivo del modelo, sin *fallback* al nombre de unidad.
- **Generador por puerto, falla cerrado sin él**: guardar, crear,
  restaurar, mover, renombrar y borrar archivos Quadlet validan con
  el generador del anfitrión en `--dryrun` y en contexto —la raíz
  entera en un temporal con el candidato sustituido, exigiendo el
  bloque de la unidad esperada porque el generador sale con cero
  también cuando no parsea nada, drenando la salida entera en
  flujo: con la raíz entera en contexto el bloque puede caer
  mucho más allá de cualquier prefijo acotado—. Sin generador alcanzable no se
  guarda ningún Quadlet y el editor es de solo lectura con el
  motivo; los referenciados sí se guardan, con copia, huella y
  atomicidad pero sin generador ni recarga. Nunca una segunda
  verdad de validación propia.
- **Conflicto por huella y copias previas**: guardar comprueba la
  huella de contenido contra el disco justo antes de escribir; si
  cambió, bloquea enseñando la diferencia y ninguna salida pisa el
  cambio ajeno sin decisión explícita. Antes de guardar, mover,
  renombrar o borrar se copia la versión anterior fuera de la raíz
  —permisos cerrados, manifiesto sin contenido, retención de 20 por
  archivo y 90 días— y restaurar pasa por el mismo pipeline
  copiando lo sustituido. Sin copia posible no hay guardado.
- **Referenciado resuelto contra el modelo**: cualquier ruta
  referenciada accesible se edita, secretos incluidos, pero la
  identidad es entidad más clave y valor declarados, nunca una ruta
  libre del cliente; lo no declarado no se abre, lo no accesible
  dice el montaje exacto que falta y un enlace se edita en su
  destino diciéndolo. Abrir también pide reautenticación reciente.
- **PodmanArgs y limpieza, lista cerrada**: en
  `.container`, `PodmanArgs=` solo deja limpiar si cada
  argumento está en la lista cerrada de permitidos sin
  referencia a objetos ni rutas, con la forma del valor
  comprobada; desconocido, inválido o tokenización dudosa
  bloquea nombrando el argumento, y `--cap-add=SYS_ADMIN`
  avisa sin bloquear. Nunca una lista de peligrosos: el
  que se escape referenciaría a ciegas. Fuera de
  `.container`, y `GlobalArgs=`, `Rootfs=` y
  `VolumesFrom=`, bloquean enteros como siempre.
- **Borrado por capas con preflight**: plan exacto con huellas
  antes de confirmar y preflight entero; servicio y tarjeta paran
  y borran solo sus `.container` conservando recursos, el recurso
  referenciado bloquea diciendo quién lo usa, el objeto real exige
  casilla aparte sin marcar y el volumen real su nombre escrito, y
  el parcial se dice por capas. El puerto de borrado de Podman va
  separado del inventario de solo lectura y nunca fuerza.
- Sin base de datos: no reintroduzcas SQLite ni otra persistencia sin
  justificarla; el estado sale de archivos, systemd y Podman, y el registro
  de acciones va al journal con actor `sub`, nunca con contenido ni secretos.

## Layout

```text
backend/     Rust + Axum (D-Bus, API REST + SSE)
frontend/    React + TS + Antd (Vite, pnpm, Vitest)
docs/        un documento por feature; los superados llevan nota histórica
plans/       planes de implementación, uno por trabajo
openspec/    especificaciones y changes del protocolo SDD
scripts/     comprobaciones sin dependencias, como la de publicación
```

## Proceso

- **OpenSpec antes que código**: ningún cambio de comportamiento sin change
  aprobado en `openspec/changes/`, validación estricta y archivo del change al
  cerrar.
- **Gitflow**: nada directo en `main` ni en `development`; ramas `feature/*` o
  `chore/*` hacia `development`, commits con gitmoji y conventional commits.
  Detalle en [GIT_FLOW.md](GIT_FLOW.md).
- **Calidad**: todo pasa por el `.justfile` — `just check-all` replica el CI,
  `just publication-check` guarda el escaparate y `just justfile-check` el
  formato del propio justfile. Frontend con **pnpm**.
- **Planes**: un plan por trabajo en `plans/PLAN-NNN.md`; al cerrarlo se
  renombra a `-ARCHIVED`, nunca se borra.
- **Versionado**: mientras la mayor sea 0, un cambio rompiente sube minor. La
  1.0 se decide expresamente, no por la puerta de atrás.

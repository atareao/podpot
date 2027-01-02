# podpot

[English](README.md)

Panel web para gestionar **Quadlets de Podman** de la instancia rootless de
systemd de usuario.

Backend en **Rust + Axum** (`backend/`), frontend en **React + Ant Design**
(`frontend/`). Habla con systemd por **D-Bus** (`org.freedesktop.systemd1`).

## Estado actual, sin humo

Lo que podpot es hoy:

- Un panel rootless que descubre los archivos Quadlet en la raíz de
  `~/.config/containers/systemd` —sin recursión ni drop-ins— y enseña
  la casa como tres verdades —archivo, systemd y Podman— con las
  discrepancias explicadas en vez de escondidas. Una capa que no
  contesta se declara degradada; los estados no se inventan.
- Tarjetas agrupadas solo por la etiqueta fija
  `Label=podpot.stack=<nombre>` en los `.container`; un contenedor sin
  etiqueta tiene tarjeta propia. Los recursos —`.volume`, `.network`,
  `.image`, `.build`— no tienen dueña: cada uno existe una vez con su
  ficha, se referencia desde las tarjetas que lo usan y se marca
  compartido, con quién, cuando lo usan varias. Los objetos de Podman
  sin archivo Quadlet se ven en una zona de externos en solo lectura, y
  los archivos no soportados —`.pod`, `.kube`, `.artifact`— con su
  motivo y sin acciones.
- Arrancar, parar y reiniciar una tarjeta actúa solo sobre sus
  contenedores, con resultado por servicio; un parcial nunca se resume
  como éxito, y lo bloqueado dice por qué y no ejecuta. Los recursos
  compartidos se respetan y se gestionan desde su ficha.
- Página de creación con tres caminos —tarjeta nueva, servicio en una
  tarjeta existente y recurso— que terminan en el editor con la
  plantilla mínima precargada y la etiqueta ya puesta cuando toca, sin
  arrancar nada al crear. Búsqueda, tipo y estado comparten una línea
  de filtros.
- Editor de texto en ruta diferida con guardado seguro: valida con el
  generador Quadlet en contexto antes de tocar el archivo, bloquea el
  conflicto en disco enseñando la diferencia, copia la versión anterior
  fuera de la raíz con restauración desde la ficha, guarda atómicamente,
  recarga sin reiniciar y marca el cambio pendiente de aplicar con
  botón para reiniciar solo lo afectado que ya corría. Sin generador
  alcanzable el editor de Quadlets es de solo lectura y dice el
  montaje que falta. Los archivos referenciados se resuelven contra el
  modelo —nunca ruta libre del cliente— y cualquiera accesible se
  edita con la misma red, secretos incluidos: reautenticación también
  al abrir, copia, conflicto por huella y guardado atómico, pero sin
  generador ni recarga; un enlace edita su destino y lo dice, y una
  referencia inalcanzable nombra el montaje exacto que falta. Mover
  un servicio de tarjeta, sacarlo a tarjeta propia quitando la
  etiqueta y renombrar una tarjeta entera reescriben solo la línea
  `Label=podpot.stack=...` de cada archivo afectado, byte a byte en
  el resto: plan exacto con huellas y unión sabida antes de
  confirmar, validación del conjunto en un contexto, copias de
  todos, una recarga y nada se reinicia. Borrar es por capas con
  confirmación exacta: servicio y tarjeta paran sus contenedores,
  borran solo sus `.container` con copia previa y una recarga, y
  conservan volúmenes, redes e imágenes; un recurso referenciado
  no se borra y dice quién lo usa; un recurso libre borra por
  defecto solo su archivo, y el objeto real exige una casilla
  aparte sin marcar —el volumen real, además, su nombre escrito
  entero—. La Quadlet propia se edita validada sin aplicar hasta
  el siguiente reinicio; pararla y borrarla siguen bloqueados. La cerradura de la fase 0 sigue intacta: lista permitida,
  sesión de 7 días, cabecera CSRF, hosts permitidos y reautenticación
  delicada. Los logs vienen de journald por tarjeta —un lector
  compartido, anillo acotado, reanudación sin duplicar, filtro,
  búsqueda y descarga en el visor; sin el journal montado nacen
  degradados y dicen el montaje exacto que falta, sin vuelta a la
  API de Podman—, y el estado en vivo por SSE. Ver
  [`docs/logs-journald.md`](docs/logs-journald.md). Las acciones
  corren como trabajos en segundo plano: `202` con el trabajo si
  el preflight pasa, `200` con el bloqueo si no, serializados por
  tarjeta, cancelables en cola, con progreso por SSE y salida
  mezclada en los logs de la tarjeta. Ver
  [`docs/trabajos-de-accion.md`](docs/trabajos-de-accion.md).
  Down de tarjeta para sus contenedores y retira solo la red
  que ninguna otra usa, con confirmación de lista exacta que
  nombra lo conservado —volúmenes, imágenes y archivos
  siempre— y reautenticación reciente; la red retirada vuelve
  sola al arrancar porque su archivo no se toca. Ver
  [`docs/down-con-lista-exacta.md`](docs/down-con-lista-exacta.md).
  Build de tarjeta construye las imágenes de los `.build` que
  referencia —deduplicados, con aviso de compartido y tarjetas
  afectadas— y no reinicia ningún contenedor; la imagen nueva
  se aplica en el próximo reinicio, y una tarjeta sin `.build`
  enseña el botón desactivado con el motivo. La ficha del
  `.build` construye por la misma vía. Ver
  [`docs/build-separado.md`](docs/build-separado.md). Update de
  tarjeta descarga las imágenes de registro, los `.image`
  referenciados y construye los `.build` referenciados
  —deduplicados, con aviso de compartido y tarjetas
  afectadas— y reinicia solo lo que corría y cambió de
  digest; una tarjeta parada se queda parada, un pull fallido
  nombra su servicio sin reiniciarlo a medias y la imagen
  vieja queda en disco como huérfana para la limpieza. Un
  servicio de registro con `AuthFile=` entra bloqueado con la
  salida dicha, porque el pull por API no hereda esa
  credencial. La ficha del `.image` descarga por la misma vía
  sin reiniciar nada. Ver
  [`docs/update-manual.md`](docs/update-manual.md). Cada
  acción —arrancar, parar, reiniciar, Down, Build, Update,
  crear, editar, restaurar, mover, renombrar, borrar,
  cancelar, iniciar y cerrar sesión y las denegaciones por
  lista permitida— queda registrada en el journal de la
  propia unidad de podpot con actor, acción, objetivo y
  resultado, nunca contenido editado ni secretos, y el panel
  enseña las últimas 100 leídas de ese journal; sin journal
  alcanzable enseña solo desde el arranque y lo dice con el
  montaje que falta. Ver
  [`docs/ultimas-acciones.md`](docs/ultimas-acciones.md). Un
  webhook genérico opcional manda un POST JSON cuando un
  servicio gobernado pasa a fallida y cuando se recupera
  —una vez por transición, nunca del estado inicial ni de
  reinicios rutinarios, con un reintento como mucho y el
  desenlace en últimas acciones—; sin URL, podpot no llama a
  nadie. La URL vive en Ajustes y manda al guardar sin
  reiniciar, con `PODPOT_WEBHOOK_URL` solo como semilla
  heredada. Ver [`docs/webhook.md`](docs/webhook.md).

El consumo se muestrea solo si se mira: abrir el panel
despierta el colector, CPU y memoria se enseñan por tarjeta,
servicio y externo cada 2 segundos con gráfica de 2 minutos
dibujada en casa en la tarjeta y en la ficha de servicio, los
parciales y las ausencias se dicen con su conteo y su motivo, y
salir del panel deja dormir el colector. Ver
[`docs/consumo-colector.md`](docs/consumo-colector.md).

La terminal ya está: un WebSocket tras la cerradura con
reautenticación reciente abre una shell dentro del
contenedor en marcha de un servicio —probada en orden fijo,
nunca inventada, nunca en el anfitrión, nunca en externos ni
en la tarjeta propia—, una sesión por servicio y cuatro en
total, muerta al cerrar la pestaña y registrada sin nada de
lo tecleado. El panel la ofrece por servicio, en la tarjeta
y en su ficha, desactivada con el motivo escrito junto al
botón cuando está parado, fallido o es la propia, con
xterm.js cargado solo al abrir el diálogo y diagnóstico
legible cuando una apertura se rechaza. Ver
[`docs/terminal-backend.md`](docs/terminal-backend.md).

La limpieza protegida ya está: solo huérfanos reales por
categoría con lista exacta, espacio estimado o
desconocido, volúmenes con nombre escrito, reautenticación
y parcial por elemento sin forzar; lo referenciado por un
Quadlet queda fuera corra o no corra y los externos salen
solo por esta página. Ver
[`docs/limpieza-protegida.md`](docs/limpieza-protegida.md).

Ajustes ya está: las preferencias persisten en HOME
(`~/.config/podpot/settings.toml`), se aplican sin reiniciar
y enseñan de dónde sale cada valor, con el estado de
actualizaciones separado y sin base de datos; sin HOME
montado la página es de solo lectura y nombra el montaje
exacto. La política por defecto manda en los
servicios nuevos y se puede aplicar a los existentes con
lista exacta; la comprobación periódica, el plazo de
vuelta atrás y la ventana automática ya mandan. Ver
[`docs/ajustes.md`](docs/ajustes.md).

La política de autoactualización gobernada ya está: cada
servicio y tarjeta enseña declarada contra efectiva
—mezclada dicha mezclada, pendiente hasta recrear el
contenedor— y un interruptor escribe o quita
`AutoUpdate=` con plan exacto, validación con el
generador, copias previas y una recarga, sin reiniciar
ni descargar nada. Quien actualiza sigue siendo Podman,
y su temporizador nativo ya se gobierna también desde
el panel: la página de actualizaciones enseña su estado
y calendario, lo activa o lo para, cambia su hora diaria
con drop-in propio y lanza la inmediata como trabajo,
con degradados dichos con remedio manual y poda de
imágenes leída del comando o dicha desconocida. podpot
no se activa la política a sí mismo desde el panel. Ver
[`docs/politica-autoactualizacion.md`](docs/politica-autoactualizacion.md)
y
[`docs/temporizador-autoactualizacion.md`](docs/temporizador-autoactualizacion.md).
La comprobación sin descargar ya está también: lista
disponible, al día y no comprobable con motivo y salida
—registro por la API v2 directa con token y credencial
solo del `AuthFile=` alcanzable o del archivo del
usuario montado, comparación local para `local`,
`.image` y `.build` sin ejecutar nada—, marca en
tarjeta y servicio que caduca sola, última
comprobación anotada en el estado persistente y en
seco del temporizador sobre políticas efectivas y sin
reautenticación. Actualizar seleccionados o todo lo
disponible desde esa lista también está, con plan exacto
confirmado, la propia solo expresa, lo parado sin
levantarse y la imagen anterior anotada y protegida en
limpieza; la comprobación periódica se repite según
Ajustes, se coordina con el temporizador nativo y puede
avisar una vez por digest nuevo. La vuelta atrás manual
también está: la ficha del servicio reetiqueta la imagen
anterior anotada con la referencia declarada sin editar
el Quadlet, reinicia solo lo que corría, marca la
actualización revertida y bloquea la candidata en
comprobación y actualización global hasta que caduque el
plazo de Ajustes o se descarte, con la limpieza sin
ofrecer la anterior protegida. La vuelta atrás automática
también está: tras actualizar, el servicio queda en
observación durante la ventana de Ajustes y, ante unidad
fallida, bucle de reinicios o healthcheck *unhealthy*
tras su periodo de arranque declarado, podpot vuelve
atrás solo y avisa por el webhook, con vigilancia acotada
que duerme fuera de ventana. Ver
[`docs/comprobacion-actualizaciones.md`](docs/comprobacion-actualizaciones.md),
[`docs/actualizacion-global-periodica.md`](docs/actualizacion-global-periodica.md),
[`docs/vuelta-atras-manual.md`](docs/vuelta-atras-manual.md)
y [`docs/vuelta-atras-automatica.md`](docs/vuelta-atras-automatica.md).

El despliegue especificado completo ya está: el Quadlet
de ejemplo monta HOME entero en escritura en la misma
ruta dentro y fuera más el directorio de ejecución del
usuario —bus y socket de Podman—, con journal, generador
del anfitrión y zona horaria comentados en solo lectura,
sin reetiquetado SELinux por defecto y cada pieza ausente
degradada y dicha con su remedio exacto. El generador es
el del anfitrión montado y nunca uno empaquetado: sin
declararlo se prueban las rutas conocidas y la zona de
despliegue de la pantalla principal dice cuál responde,
con qué versión y si difiere de la del servidor; la
identidad propia se reconoce también sin declararla
—contenedor propio cruzado con el inventario—, con lo
declarado mandando y la unión protegida en conflicto; y
el modo SELinux se lee y se enseña con su diagnóstico y
salidas sin desactivarlo. Ver
[`docs/despliegue.md`](docs/despliegue.md). La publicación
preparada también está, sin publicar nada: la imagen
vive en GHCR con etiquetas por versión exacta y
`latest`, solo amd64, versionado semántico con minor
por ruptura mientras la mayor sea 0 y actualización
manual; la página de actualizaciones comprueba la
versión de podpot solo al pulsar su botón —digest de
`latest` y etiquetas del repositorio de su imagen
declarada, sin descargar nada y sin aviso automático— y
el procedimiento manual de actualización y vuelta atrás
está escrito, con el workflow de release auditado en
seco y los cambios que pide listados para la interfaz
web. Ver [`docs/publicacion.md`](docs/publicacion.md).
El panel entero ya es bilingüe: diccionarios por idioma
y por zona con claves tipadas —tarjetas y ficha, editor,
crear, diálogos, limpieza, actualizaciones, terminal,
registros y errores de usuario por código, con la salida
cruda de las herramientas tal cual—, preferencia de
idioma en Ajustes y selector en la cabecera aplicados al
instante sin reiniciar. Las guías vivas también son
bilingües: el README en inglés es la puerta principal,
esta versión en español va enlazada arriba y cada guía
viva tiene su gemela en el otro idioma, enlazada al
principio de ambas y con paridad guardada. Los
documentos históricos e internos se quedan en español
con nota de archivo, sin fingirse bilingües. Lo que
podpot **todavía no es**: una release.
Las fases 0
(seguridad y publicación), 1 (el modelo nuevo), 2 (editor
seguro y ciclo de vida por capas), 3 (acciones completas y
logs de journald), 4 (consumo, terminal y limpieza
protegida), 5 (actualizaciones gobernadas y ajustes) y 6
(despliegue especificado completo y panel y guías
bilingües) están cerradas en `development` al fusionar
este cierre; ver
`plans/PLAN-033-ARCHIVED.md`,
`plans/PLAN-034-ARCHIVED.md`, `plans/PLAN-035-ARCHIVED.md`,
`plans/PLAN-036-ARCHIVED.md`, `plans/PLAN-037-ARCHIVED.md`,
`plans/PLAN-038-ARCHIVED.md`
y la guía del editor
[`docs/editor-seguro.md`](docs/editor-seguro.md).
Lo que falta es la puerta de release: probar el ejemplo
completo en una máquina real, medir la ligereza allí con
todas sus condiciones, rellenar la tabla y aprobar una
release expresamente.
Nada de esto autoriza release: el ejemplo Quadlet aún tiene
que probarse en una máquina real —generador montado y
journal montado y leído de verdad, consumo y terminal
contra Podman real, limpieza sin tocar lo referenciado en
casa, HOME entero montado con los referenciados
repartidos editables, ajustes persistidos en HOME y
política cambiada contra Podman real con la etiqueta
efectiva comprobada tras recrear, temporizador contra
systemd real, comprobación contra registros reales,
actualización global y vuelta atrás manual y automática
contra Podman real y limpieza sin ofrecer la anterior
protegida y botón de versión contra GHCR real
incluidos—, la ligereza medirse allí en
reposo, mirando, con la periódica armada, durante una
comprobación y con vigilancia en ventana, la tabla de
ligereza rellenarse y la release aprobarse expresamente.

¿Vienes de la agrupación por prefijo o de `groups.toml`? La guía de
migración es [`docs/migracion-fase-1.md`](docs/migracion-fase-1.md):
etiqueta cada `.container` a mano, espera tarjetas propias hasta
hacerlo y ten en cuenta que la API vieja de unidades ya no existe.

## Avisos antes de ejecutarlo

- **La cerradura de exposición se exige al arrancar.** Sin OIDC podpot solo
  arranca en loopback (`127.0.0.0/8`, `::1`). Escuchar en cualquier otro
  sitio —incluido el `0.0.0.0` de dentro de un contenedor, aunque el puerto
  se publique solo en el loopback del anfitrión— exige OIDC completo, lista
  permitida no vacía (`PODPOT_ALLOWED_USERS` o `PODPOT_ALLOWED_GROUPS`),
  hosts permitidos (`PODPOT_ALLOWED_HOSTS`), redirect HTTPS y los dos
  secretos montados como archivos (`PODPOT_OIDC_CLIENT_SECRET_FILE`,
  `PODPOT_SECRET_FILE`); los secretos por entorno se rechazan fuera de
  loopback.
- **Autenticarse no basta.** La lista permitida se aplica al entrar y se
  revalida en cada petición: se coincide por `sub` exacto, por email
  verificado o por grupo (scopes `openid email groups`). Si tu proveedor
  deja desmarcar el scope `groups` y tu lista es solo de grupos,
  desmarcarlo significa no entrar: concede el scope o usa lista por
  usuario. La sesión dura 7 días, con renovación deslizante en las últimas
  24 horas; cerrar sesión la invalida en el servidor mientras el proceso
  vive. No hay roles: todos los permitidos pueden todo.
- **La superficie HTTP está endurecida.** Toda petición exige un `Host`
  permitido (`PODPOT_ALLOWED_HOSTS` o loopback); las mutaciones exigen
  la cabecera `x-podpot-request: 1`, así que los clientes API que
  mutaban solo con cookie tienen que añadirla; un `Origin` ajeno en
  mutaciones y SSE se rechaza; las respuestas llevan CSP restrictiva y
  cabeceras de seguridad (HSTS solo con redirect HTTPS); el cuerpo de
  la API se acota a 1 MiB; y la salud pública solo dice estado y modo
  de autenticación. Un proxy inverso tiene que preservar el `Host`
  público, declarado en `PODPOT_ALLOWED_HOSTS`.
- **Las acciones delicadas vuelven a preguntar.** Guardar, crear o
  restaurar en el editor, borrar una Quadlet y reiniciar la unidad
  propia declarada exigen una autenticación de 15 minutos o menos; si
  no, la API contesta `403 reauth_required` y el panel te lleva a
  reautenticarte (`prompt=login`, `max_age=0`) con retorno local
  validado y el borrador del editor conservado en la pestaña. La acción
  nunca se reejecuta sola: la confirmas de nuevo. Arrancar, parar y
  reiniciar unidades ordinarias no piden.
- **Sin generador alcanzable no se guarda.** Guardar valida con el
  generador Quadlet del anfitrión en `--dryrun` en contexto; si el
  contenedor no lo alcanza, el editor abre en solo lectura diciendo el
  montaje que falta (`PODPOT_QUADLET_GENERATOR`, ver el Quadlet de
  ejemplo). Abrir y leer sí funciona.
- **Declara la identidad propia** con `PODPOT_SELF_UNIT` y
  `PODPOT_SELF_QUADLET` a la vez (declarar solo una es error de arranque).
  Su unidad no se puede parar y su Quadlet no se borra desde el panel
  (`403 protected_unit`); editarla se permite validada sin aplicar
  hasta el siguiente reinicio y reiniciarla pide reautenticación. Sin
  declaración, podpot no adivina por nombre.
- Acciones y logs solo sobre lo descubierto en la raíz: un archivo que
  el modelo no conoce, o una unidad generada desde otra ruta, es
  `404 unit_not_found`, aunque systemd conozca la unidad. El backend fake
  (`PODPOT_SYSTEMD=fake`) solo existe en debug y tests; un binario release
  se niega a arrancar con él.

## Despliegue

La única vía documentada de despliegue es el Quadlet propio de podpot:
[`examples/podpot.container`](examples/podpot.container). Cópialo a
`~/.config/containers/systemd/podpot.container`, sustituye todos los
valores de ejemplo (issuer, client ID, redirect, lista permitida, hosts),
crea los dos secretos de Podman que monta como archivos y recarga el
gestor de usuario:

```sh
podman secret create podpot-oidc-client-secret -
podman secret create podpot-session-secret -
systemctl --user daemon-reload
systemctl --user start podpot.service
```

Dentro del contenedor podpot escucha en `0.0.0.0:8080`, así que OIDC
completo es obligatorio aunque el ejemplo publique el puerto solo en
`127.0.0.1` para tu proxy inverso. El proxy debe preservar el `Host`
público declarado en `PODPOT_ALLOWED_HOSTS`; publicar en una IP de VPN es
decisión tuya y no apaga OIDC. Fija una versión o un digest de imagen en
producción y actualiza a mano; podpot no se autoactualiza a sí mismo.
La imagen vive en GHCR (`ghcr.io/atareao/podpot`,
etiquetas por versión exacta y `latest`, solo amd64) y
hasta la primera release tras la puerta puede que aún no
exista ahí; registro, versionado y vuelta atrás están en
[`docs/publicacion.md`](docs/publicacion.md). El
ejemplo monta HOME entero en escritura en la misma ruta dentro y
fuera más el directorio de ejecución del usuario; la guía de
despliegue es [`docs/despliegue.md`](docs/despliegue.md), con qué
monta cada línea, qué degrada sin ella y SELinux sin reetiquetado
por defecto. El socket de Podman montado más HOME en escritura
equivale en la práctica a actuar como tu usuario rootless, y por
eso la lista permitida no es opcional.

¿Vienes de compose, SQLite u OIDC opcional? La guía de migración es
[`docs/migracion-fase-0.md`](docs/migracion-fase-0.md): parar el
despliegue viejo, fuera `DATABASE_URL`, crear los secretos, registrar el
redirect HTTPS exacto y esperar nuevo login y cabecera CSRF en clientes
API. Si vienes de la agrupación por prefijo, la guía de la fase 1 está
enlazada arriba. La ligereza se mide y se publica, no se promete:
[`docs/ligereza.md`](docs/ligereza.md) guarda el método y la tabla de
línea base.

## Desarrollo

El desarrollo local en loopback no necesita OIDC: `just dev` para el
backend y `just ui-dev` para el panel. Todo lo que escuche fuera de
loopback exige la cerradura completa descrita arriba.

El `.justfile` es el punto de entrada: `just --list`. Las puertas de calidad
replican el CI: `just check-all` para backend y frontend,
`just publication-check` para la línea base de publicación. Las convenciones
viven en [AGENTS.md](AGENTS.md) y [GIT_FLOW.md](GIT_FLOW.md).

## Licencia

[MIT](LICENSE), Lorenzo Carbonell, 2026.

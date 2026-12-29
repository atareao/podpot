# Design

## Contexto

Hoy los logs salen de la API de Podman por contenedor
(`backend/src/registros/` con demultiplexado de marcos) y se
sirven por servicio en
`GET /api/v1/model/entities/{file}/logs/stream`, con visor
modal por servicio. El modelo ya publica por servicio su
unidad esperada, su tarjeta y su `LogDriver=` declarado, con
la discrepancia `log_driver_not_journald` calculada. El
generador de la fase 2 dejó el patrón de proceso hijo de la
casa: argumentos separados, sin shell, plazo y salida
acotada, nunca al journal. La imagen de runtime es Debian
slim con `curl` y certificados: no hay `journalctl` dentro
ni journal montado en el ejemplo.

Decisiones del plan de fase 3 que este PR aplica: la 1
—`journalctl` dentro de la imagen y journal montado en solo
lectura comentado en el ejemplo, sin HOME completo—, la 2
—sin journal alcanzable, degradado y dicho con el montaje
que falta, sin vuelta a Podman—, la 3 —un lector por
tarjeta compartido, cola de 200, anillo de 2.000 líneas y
8 MiB, línea recortada a 8 KiB enseñando el recorte, gracia
de 30 segundos sin suscriptores— y la 4 en su mitad de hub
—líneas de acción con origen propio, sin fingir que son del
journal; quien las produce llega en el PR 2—.

## Contrato

### Puerto de journald

`FuenteJournal` entrega, para un conjunto de unidades, un
canal de eventos del lector: línea de journal —cursor,
hora, unidad, prioridad y texto— o estado degradado con
motivo y montaje que falta. La implementación real lanza
`journalctl` sin shell con `--output=json`, `--follow`,
`--lines=200`, un `--user-unit=` por unidad,
`--directory=` por directorio configurado que exista y
`--after-cursor=` cuando el hub reanuda tras una caída del
lector. La salida estándar se lee línea a línea con tope
por línea; la salida de error se acota y no se publica tal
cual al cliente. El doble entrega líneas fabricadas, puede
declararse degradado y cuenta lectores abiertos y cerrados,
para probar el apagado sin suscriptores sin reloj de pared.

Configuración: `PODPOT_JOURNALCTL` con la ruta del binario
—declarada, absoluta; sin declarar, `journalctl` del
`PATH`, que en la imagen es el de la distribución— y
`PODPOT_JOURNAL_DIRS` con directorios absolutos separados
por dos puntos; sin declarar, `/run/log/journal` y
`/var/log/journal` si existen. Declarada vacía, relativa o
con entrada vacía es error de arranque que nombra la
variable sin publicar su valor, como el resto de la casa.
Sin directorio existente o sin binario, el proceso arranca
igual y el flujo nace degradado y dicho: los logs no son la
cerradura.

### Hub por tarjeta

`HubDeRegistros` guarda un hub por identidad de tarjeta.
Cada hub tiene sus unidades —archivo y unidad esperada de
cada servicio, resueltas contra el modelo al suscribir—,
su anillo, su estado —al día o degradado con motivo y
montaje—, su cursor de journal y sus suscriptores. El
primer suscriptor arranca el lector con la cola inicial;
los demás comparten lector y reciben el anillo. Cada línea
que entra en el anillo gana una secuencia creciente del hub,
que viaja como `id` del evento SSE: reconectar con
`Last-Event-ID` repite solo lo posterior a esa secuencia si
sigue en el anillo, y si ya no está —o la secuencia es de
otro hub— el flujo manda primero un evento de reinicio y
después el anillo entero, dicho como tal en vez de un hueco
disimulado. La deduplicación al reanudar el lector es por
cursor de journal: una línea con cursor ya visto no entra
dos veces.

Sin suscriptores durante la gracia, el lector se apaga y el
hub se suelta con su anillo: al volver, cola inicial fresca
y reinicio dicho, sin enseñar datos viejos como actuales.
Un suscriptor lento no bloquea el hub: su canal acotado, si
se llena, se cierra y el cliente reconecta reanudando por
secuencia. Las líneas de acción entran por el mismo anillo
con origen de acción y sin cursor; publicar en una tarjeta
sin hub lo crea sin lector, para que la salida de un
trabajo que nadie mira se conserve en el anillo mientras el
hub viva. Quien produce esas líneas es el PR 2; aquí el
método existe y se prueba.

Si la membresía de la tarjeta cambia entre suscripciones,
el hub nuevo sustituye al viejo para los suscriptores
nuevos y el viejo muere tras su gracia: ningún lector lee
unidades que ya no son de la tarjeta para quien acaba de
abrir.

### API

`GET /api/v1/model/cards/{id}/logs/stream`, tras el gate y
con las guardas SSE de la casa. La tarjeta se resuelve
contra el modelo reconstruido: identidad desconocida
contesta `404` con código `unit_not_found` sin abrir el
flujo, y un servicio cuya unidad cargada viene de otra ruta
queda fuera del lector con el mismo criterio que la guarda
de raíz de acciones. Eventos: `log` por línea con su
secuencia como `id`, `log-state` con el estado del journal
—al día o degradado con motivo y montaje— al conectar y
cuando cambia, `log-reset` cuando lo que sigue es la cola
fresca entera, y latido y `retry` como hasta hoy. El flujo
no termina porque un contenedor se pare: journald sobrevive
al contenedor, y el visor se cierra cuando el usuario lo
cierra o el servidor se apaga. La ruta por entidad se
retira y contesta como ruta desconocida.

Cada línea publica: secuencia, hora en milisegundos desde
la época si el journal la da, archivo del servicio si la
unidad casa con uno de la tarjeta, unidad, origen
—`journal` o `action`—, prioridad si viene, texto y marca
de recorte si la línea pasó de 8 KiB. Nada de eso va al
registro de acciones ni a errores genéricos.

### Panel

Un solo visor, el de tarjeta: se abre desde la tarjeta o
desde un servicio —filtrado a ese servicio al abrir— y
enseña líneas con hora, servicio y origen, filtro por
servicio con opción de todos, búsqueda sobre lo cargado y
descarga de lo visible generada en el cliente. El estado
degradado se enseña con motivo y montaje exacto; cada
servicio con `LogDriver=` no journald enseña su marca en el
visor sin fingir su salida. Al reconectar, el visor
conserva lo cargado y el `Last-Event-ID` evita duplicados;
un evento de reinicio vacía lo cargado antes de pintar la
cola fresca. El tope del visor sigue en 2.000 líneas.

### Imagen y ejemplo

La imagen de runtime gana el paquete que trae `journalctl`
en Debian slim —`systemd-journal-remote` no; el binario
vive en el paquete `systemd`—, medido: el PR dice la cifra
de lo que engorda según el tamaño instalado del paquete y
sus dependencias que no estuvieran ya. El ejemplo gana
comentados los montajes en solo lectura de
`/run/log/journal` y `/var/log/journal` en la misma ruta y
las dos variables comentadas, con el comentario de
identidad propia corregido. Sin HOME completo: eso es
fase 6.

## Huecos resueltos con criterio

- El filtro de unidades va por `--user-unit=` repetido, que
  casa con `_SYSTEMD_USER_UNIT` y con `USER_UNIT`: así
  entran la salida del contenedor —en el cgroup de su
  unidad— y los mensajes de ciclo de vida del gestor de
  usuario. No se pasa `--user`: con `--directory` mandan
  los directorios montados, y sin montaje el defecto lee
  los dos conocidos si existen.
- La hora sale de `__REALTIME_TIMESTAMP` en microsegundos y
  viaja en milisegundos; sin hora legible viaja nula y el
  visor no inventa una.
- El texto sale de `MESSAGE`; si viene como array de bytes
  —journald lo hace con mensajes no UTF-8— se decodifica
  con pérdida y se dice recortado solo si pasó el tope.
- Un `journalctl` que sale con error o sin poder lanzarse
  deja el hub degradado con motivo llano y montaje, y el
  lector no se relanza en bucle: se reintenta al llegar un
  suscriptor nuevo tras la gracia o al cambiar la
  membresía. La salida de acciones sigue llegando.
- La secuencia del hub no sobrevive a su apagado: tras la
  gracia, un `Last-Event-ID` viejo recibe reinicio y cola
  fresca. Es el precio dicho de que los lectores duerman.

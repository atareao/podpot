# Design

## Contexto

El descubrimiento del PR 1 da la intención: archivos gobernados con
parseo conservador, no gobernados visibles y error de raíz si lo hay.
Faltan las otras dos verdades y el grafo que las une. El cliente D-Bus
actual lista Quadlets generadas y el cliente de Podman actual solo lee
logs de un contenedor localizado por etiqueta. Este PR añade lecturas,
no sustituye ninguna de las dos piezas.

## Decisiones

- **Identidad estable por nombre de archivo.** Cada servicio y recurso
  se identifica por su `file_name`; cada tarjeta por su etiqueta o,
  sin etiqueta, por el archivo de su único servicio con marca de
  tarjeta propia. Las identidades de tarjeta distinguen etiqueta y
  tarjeta propia para que una tarjeta propia llamada como una
  etiquetada no se funda con ella.
- **Unidad esperada por sufijo o `ServiceName=`.** Sin clave:
  `foo.container` da `foo.service`, `foo.volume` da
  `foo-volume.service`, `foo.network` da `foo-network.service`,
  `foo.image` da `foo-image.service` y `foo.build` da
  `foo-build.service`. La unidad solo se da por suya si está cargada y
  su procedencia casa con el archivo descubierto; si no está, o la
  procedencia es otra, o una unidad con esa procedencia lleva otro
  nombre, la marca es pendiente de daemon-reload.
- **Lectura systemd para el modelo.** El trait gana una lectura que
  devuelve las unidades cargadas relevantes: las esperadas por el
  modelo aunque no sean Quadlets reconocidas —para ver el choque de
  nombre— y las Quadlets generadas —para ver la unidad vieja tras un
  cambio de `ServiceName=` sin recargar—, con `LoadState`, estado
  activo y procedencia. El doble y los dobles de prueba contestan por
  la misma puerta.
- **Inventario Podman degradable.** Contenedores, volúmenes, redes e
  imágenes se listan por la API compat ya usada para logs, con plazo y
  cuerpo acotado. Si el socket no responde o la respuesta no se puede
  usar, la capa Podman se marca no disponible y el modelo se sirve
  igual: ni externos inventados ni recursos dados por no creados.
  Lo mismo con systemd: sin bus, archivos y Podman se enseñan con la
  capa marcada.
- **Objeto real por nombre, con la etiqueta como contraste.** El
  contenedor se resuelve por `ContainerName=` o `systemd-<stem>` y
  también por la etiqueta `PODMAN_SYSTEMD_UNIT` cuando el nombre aún
  no casa, enseñando el choque. Volumen y red por `VolumeName=` /
  `NetworkName=` o `systemd-<stem>`. Imagen y build por su imagen
  resultante declarada contra etiquetas y digests del inventario.
- **Referencias resueltas sin fingir.** Por archivo cuando el valor
  nombra un `.volume`, `.network`, `.image` o `.build` descubierto;
  por nombre crudo cuando coincide con el nombre real de un recurso
  declarado, marcada *por nombre* y con discrepancia por la
  dependencia systemd que no crea; externa cuando solo coincide con
  un objeto sin Quadlet; rota cuando el archivo nombrado no está o la
  red cruda no existe; no soportada para `Pod=`; a archivo del sistema
  para rutas referenciadas, con marca de no accesible cuando la ruta
  absoluta queda fuera del directorio montado conocido, que hoy es la
  raíz de Quadlets. Una referencia ambigua —varios candidatos con el
  mismo nombre— se marca en conflicto y no se elige en silencio.
- **Grafo de recursos.** Quién usa cada recurso sale de las
  referencias de los servicios y de las dependencias de unidad que
  implican uso (`Requires`, `Wants`, `BindsTo`, `PartOf`). Compartido
  es usado desde más de una tarjeta, y se dice con cuáles. Un recurso
  sin uso sigue en la lista de recursos.
- **Externos sin acciones.** Todo objeto del inventario que ningún
  archivo reclama y ninguna declaración de servicio reclama como su
  imagen es externo, marcado sin Quadlet, con quién lo referencia si
  alguien lo hace por nombre. Sin acciones de ciclo de vida; su
  salida es la limpieza de la fase 4.
- **Conflicto de nombre real bloquea en el modelo.** Dos archivos que
  reclaman la misma unidad esperada o el mismo nombre real del mismo
  tipo quedan marcados en conflicto y bloqueados; actuar sobre ellos
  es el PR 4, pero el modelo ya lo dice.
- **Sin vigilante de archivos nuevo.** La instantánea se reconstruye
  al pedirla. El canal SSE la reconstruye al conectar, tras acciones
  y escrituras conocidas de podpot y cuando el vigilante de systemd
  avisa; al reconectar se pide instantánea nueva, nunca se enseña una
  vieja como actual. Sin caché por huella hasta que una medición la
  pida.
- **Dos APIs conviviendo, dicho.** La vieja sigue para el panel actual
  y muere en el PR 6. Ningún cliente nuevo debe nacer sobre ella.

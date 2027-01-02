# Últimas acciones

[English](ultimas-acciones.en.md)

Estado: hecho en el PR 6 de la fase 3. El desenlace de cada
aviso del webhook de fallida y recuperación —PR 7— también
queda registrado aquí, con actor `podpot` y acción `webhook`;
ver `docs/webhook.md`.

Cada acción de podpot queda registrada en el journal de su
propia unidad, y el panel enseña las últimas 100 en su zona de
la pantalla principal: hora, actor, acción, objetivo y
resultado. Sin base de datos nueva: la historia vive donde ya
vivía el registro.

## Qué se registra

- Arrancar, parar y reiniciar, por elemento, con su tarjeta.
- Down, Build y Update, por elemento, incluidos sus planes.
- Crear, editar y restaurar contenido, y abrir, editar y
  restaurar archivos referenciados.
- Mover un servicio y renombrar una tarjeta, con sus planes.
- Borrar por capas, con sus planes y el desenlace conjunto.
- Cancelar un trabajo en cola.
- Inicio de sesión, reautenticación delicada y cierre de
  sesión con cookie válida.
- Denegaciones por lista permitida: en el callback, en una
  petición con sesión fuera de la lista actual y en el
  refresco que ya no permite. Un cliente que insista deja
  constancia en cada intento.

El cierre de sesión sin cookie o con cookie inválida no se
registra: no hubo sesión que cerrar y la ruta es pública.
Los rechazos de reautenticación con otro usuario o sin
autenticación fresca tampoco: son rechazos del intento, no
denegaciones por lista.

Nunca se registra el contenido editado ni secretos: qué
archivo, no qué llevaba dentro. El actor es el `sub` de
quien actúa, o `sin-sesion` en loopback sin sesión.

## La marca

Cada entrada se emite con una marca y un payload estructurado
en el mensaje, además de los campos legibles de siempre:

```text
podpot-accion {"v":1,"id":"...","ts":...,"actor":"...","action":"restart","target":"label:web/web.container","result":"ok"}
```

La marca es inequívoca y el payload lleva exactamente esos
campos: versión, identificador único, hora, actor, acción,
objetivo y resultado. La vista solo parsea entradas con
marca válida; las anteriores a la marca no se enseñan,
porque parsear el formato viejo sería adivinanza.

## De dónde se lee

La vista lee la cola del journal de la unidad propia
declarada con `PODPOT_SELF_UNIT`, por el mismo puerto de
journald que los logs de tarjeta, con los directorios de
`PODPOT_JOURNAL_DIRS`. Escanea como máximo las últimas 2.000
entradas de la unidad y enseña hasta 100 acciones, de más
reciente a más antigua. Si la unidad escribe mucho, acciones
viejas pueden quedar fuera de la vista aunque sigan en el
journal: no es un buscador de auditoría.

La lectura se fusiona con una ventana en memoria del proceso
—las últimas 100 desde el arranque, alimentada por el mismo
punto que emite al journal— deduplicando por identificador,
para que lo recién registrado aparezca aunque el archivo
todavía no lo tenga.

Sin journal alcanzable, o sin identidad propia declarada, la
vista enseña solo esa ventana y lo dice: fuente en memoria,
motivo en lenguaje llano y, cuando falta un montaje, el
montaje exacto que falta, como en los logs. Una lista vacía
en memoria no finge que nunca pasó nada: antes del arranque
puede haber historia que ahí no se ve.

La API es `GET /api/v1/actions`, tras el gate en modo OIDC y
atendida en loopback sin sesión. La respuesta lleva la
fuente (`journal` o `memory`), el estado del journal y la
lista. Sin parámetros: ni filtros ni paginación. El panel
refresca a mano y al terminar acciones de la sesión, sin
sondeo, porque cada lectura lee el journal en el servidor.

## Lo que falta

- Limpiar huérfanos ya se registra por el mismo mecanismo
  desde el PR 5 de la fase 4: plan y cada elemento con
  categoría, identidad y resultado, sin contenido. Abrir
  terminal se registra desde el PR 3 de la fase 4, con su
  etiqueta en la vista y sin nada de lo tecleado.
- La lectura real del journal propio montado en la máquina
  de Lorenzo forma parte de la puerta de release.

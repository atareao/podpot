# Proposal

## Why

La fase 2 cerró el editor seguro y el ciclo de vida por capas.
Queda el PR 1 del plan de la fase 3
(`plans/PLAN-035.md`): los logs siguen saliendo de la API de
Podman por contenedor, con visor por servicio, sin flujo por
tarjeta, sin filtro por servicio, sin descarga y sin
reanudación sin duplicar. Un contenedor borrado se lleva sus
logs con él. La especificación manda journald por unidad
mezclado con la salida de acciones en el mismo flujo por
tarjeta, y el híbrido cerrado pone `journalctl` como CLI
canónica para leerlo sin enlazar `libsystemd`.

## What Changes

- Puerto de journald por CLI canónica: `journalctl
  --output=json --follow` con argumentos separados y sin
  shell, cola inicial y cursor, doble para pruebas y
  configuración de binario y directorios
  (`PODPOT_JOURNALCTL`, `PODPOT_JOURNAL_DIRS`).
- Hub de logs por tarjeta: un lector compartido por tarjeta
  con suscriptores, anillo acotado en líneas y bytes, cola
  inicial de 200, reanudación por cursor y por
  `Last-Event-ID` sin duplicar de forma visible, y lector
  apagado tras 30 segundos sin suscriptores. El hub nace
  sabiendo recibir líneas de acción, distinguibles de las
  del journal; mezclar la salida de los trabajos es el PR 2.
- API de flujo por tarjeta
  `GET /api/v1/model/cards/{id}/logs/stream` tras el gate y
  con las guardas SSE de la casa. La ruta por entidad se
  retira: el flujo de servicio es el de su tarjeta filtrado
  en el visor, sin segundo lector ni segunda fuente.
- Journal inalcanzable como estado del flujo, con motivo y
  montaje exacto que falta, sin vuelta a la fuente Podman.
  `LogDriver=` no journald enseñado como discrepancia en el
  visor, sin fingir salida de aplicación.
- Visor por tarjeta en el panel: líneas con hora, servicio
  y origen, filtro por servicio, búsqueda sobre lo cargado
  y descarga de lo visible generada en el cliente. Abrir
  desde la tarjeta o desde un servicio abre el mismo visor,
  filtrado en el segundo caso. Sin dos visores.
- Imagen de runtime con la herramienta de journal de la
  distribución base, medida en tamaño, y ejemplo con el
  montaje en solo lectura de los directorios de journal
  comentado y sus variables, sin adelantar HOME completo.
  El comentario de identidad propia del ejemplo se corrige
  de paso: su Quadlet sí se edita validada desde la fase 2.
- Retirada de la fuente Podman: cliente de logs por socket,
  demultiplexado y sus tests salen; la guía de registros por
  Podman gana nota de histórico y nace la guía de logs de
  journald.

## Impact

Ruptura de API: la ruta de logs por entidad desaparece y la
forma de cada línea cambia —hora, servicio, unidad, origen
y prioridad en vez de salida estándar o error—. Mientras la
mayor sea 0, sube minor en la release que lo lleve, y las
notas lo explican. Con el ejemplo sin descomentar el
montaje de journal, los logs nacen degradados y dichos
hasta añadirlo. Cerradura, sesiones y puerta de release
intactos: ejemplo probado en la máquina de Lorenzo —ahora
también con el journal montado y leído de verdad—,
ligereza medida y aprobación expresa antes de `main` o
release.

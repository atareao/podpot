# Proposal

## Why

La fase 0 cerró la cerradura, pero podpot sigue descubriendo por las
unidades generadas que systemd ya cargó: entran archivos de cualquier
ruta si el generador los cargó, un Quadlet inválido que systemd no
generó es invisible sin error y no hay ni una aparición de
`podpot.stack` en el backend. La especificación manda lo contrario: el
archivo es la intención, se descubre escaneando solo la raíz de
`~/.config/containers/systemd`, sin recursión ni drop-ins, y lo que no
se puede leer aparece con su error en vez de desaparecer.

Este es el PR 1 de la fase 1 del plan `plans/PLAN-033.md`: cimientos en
solo lectura. El backend aprende a escanear la raíz y a parsear los
cinco tipos gobernados con errores visibles, sin tocar la API pública
ni el panel, que siguen enseñando el modelo anterior hasta que el PR 2
una las tres verdades y el PR 3 cambie la superficie.

## What Changes

- Descubrimiento por archivos en la raíz resuelta por la configuración
  (`PODPOT_QUADLET_DIR` si está definida, o
  `$HOME/.config/containers/systemd`), solo primer nivel, sin seguir
  enlaces a directorios ni recursión. Archivos regulares y enlaces a
  archivo regular se leen; cualquier otra cosa con nombre de Quadlet se
  anota como error de descubrimiento.
- Clasificación por extensión: soportadas `.container`, `.volume`,
  `.network`, `.image` y `.build`; no soportadas visibles `.pod`,
  `.kube` y `.artifact`; plantillas e instancias (nombre con `@`)
  excluidas del gobierno y anotadas como excluidas; el resto de
  archivos se ignora, incluido `groups.toml`, que en este PR todavía
  manda para el panel viejo.
- Parseo conservador: secciones, claves repetidas, comentarios,
  etiqueta `podpot.stack` solo en `[Container]` y solo con la clave
  exacta, imagen, nombres personalizados (`ContainerName=`,
  `VolumeName=`, `NetworkName=`, `ServiceName=`), referencias
  declaradas, `AutoUpdate=`, `LogDriver=` y dependencias de `[Unit]`.
  Una clave desconocida no es error: la juzgará el generador en la
  fase 2. El contenido no modelado se conserva intacto en disco y no se
  interpreta ni se reescribe.
- Errores por archivo como dato del modelo: ilegible, no UTF-8,
  gramática INI rota, sección principal ausente, etiqueta repetida con
  valores distintos y nombre de archivo inválido. Un archivo con error
  aparece con su error y sin datos inventados.
- Huella por archivo (ruta, tamaño y `mtime`) para detectar cambios
  entre instantáneas y preparar la caché si la medición la pidiera.
- Semántica de directorio: definida expresamente con
  `PODPOT_QUADLET_DIR` y ausente, error de arranque nombrando la
  variable, como hoy; por defecto y ausente, el proceso arranca con
  descubrimiento vacío y error visible de directorio ausente, porque un
  usuario sin Quadlets todavía no es un error de despliegue.
- Sin cambios de API pública ni de frontend: el modelo de intención
  vive en backend con tests. Es trabajo de cimientos y se dice así: si
  la fase se detuviera aquí, habría código sin consumidor y habría que
  retirarlo o seguir.

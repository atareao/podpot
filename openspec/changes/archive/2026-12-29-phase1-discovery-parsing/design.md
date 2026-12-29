# Design

## Contexto

El descubrimiento actual vive en systemd: se listan unidades generadas
y se reconoce la Quadlet por `UnitFileState=generated` más la extensión
del archivo de origen. Eso invierte la especificación: la intención es
el archivo, y un archivo que el generador saltó por inválido no existe
para el panel. Este PR construye la capa de intención en backend sin
consumidor todavía, para que el PR 2 la una con systemd y Podman sin
dejar el panel inservible entre medias.

## Decisiones

- **Raíz igual al directorio que ya resuelve la configuración.** La
  raíz descubierta es `PODPOT_QUADLET_DIR` si está definida, o
  `$HOME/.config/containers/systemd`. No se añade variable nueva ni se
  leen otras rutas oficiales. Quien apunte la variable a otro
  directorio descubre ese directorio; el despliegue soportado sigue
  siendo la raíz especificada montada en la misma ruta. Definida
  expresamente y ausente, el arranque falla nombrando la variable como
  hoy; por defecto y ausente, descubrimiento vacío con error visible:
  un usuario sin Quadlets todavía no es un error de despliegue.
- **Parseo conservador, sin segunda verdad.** Se parsean las claves
  que el modelo necesita y el resto se conserva sin interpretarlo. Una
  clave desconocida no es error: la juzgará el generador del servidor
  en la fase 2. Un archivo es inválido para el modelo solo si no se
  puede leer, no es UTF-8, una línea no encaja en la gramática INI
  básica, falta la sección principal de su tipo, la etiqueta se repite
  con valores distintos o el nombre de archivo es inválido. Las claves
  repetidas se acumulan donde Quadlet las admite repetidas y donde no,
  gana la última, como hace systemd; un valor vacío reinicia la lista
  acumulada, también como systemd.
- **La etiqueta solo agrupa contenedores y solo con la clave exacta.**
  `podpot.stack` se lee únicamente de `Label=` dentro de
  `[Container]`. Una etiqueta con otra clave, en otra sección o en un
  recurso no agrupa nada. Repetida con el mismo valor vale; repetida
  con valores distintos es error visible y no se inventa tarjeta.
- **Errores como dato, no como excepción.** El descubrimiento devuelve
  una instantánea con archivos, no soportados, excluidos y error de
  raíz si lo hay. Nada de esto tumba el proceso ni se esconde: cada
  archivo con error lleva su motivo y ningún dato derivado de lo que no
  se pudo leer.
- **Sin vigilante de archivos nuevo.** La instantánea se reconstruye al
  pedirla; el refresco con acciones y avisos de systemd llega con el
  modelo del PR 2. La huella por archivo (ruta, tamaño y `mtime`)
  queda registrada desde ya para detectar cambios y para la caché por
  huella si la medición la pidiera, no antes.
- **Referencias declaradas en crudo.** Este PR captura las referencias
  tal como el archivo las declara (clave y valor), incluidos `Pod=` y
  las rutas de archivos referenciados. Resolverlas contra recursos,
  nombres reales y externos es el PR 2; aquí no se finge resolución
  alguna.

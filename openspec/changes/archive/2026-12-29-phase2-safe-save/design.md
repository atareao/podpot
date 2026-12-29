# Design

## Contexto

El plan de fase 2 fija el contrato del editor en sus decisiones 1,
2, 4, 5, 7, 8, 9 y 14. Este PR construye la mitad de backend: que
guardar un Quadlet valide con el generador real, copie antes,
detecte el conflicto y recargue sin reiniciar, antes de que exista
superficie en el panel. La API tipada y el formulario conviven un PR
más; es deuda deliberada y dicha.

## Decisiones

- **Generador por puerto.** Trait de validación con implementación
  real por CLI y doble solo en tests, como systemd y Podman. La
  variable `PODPOT_QUADLET_GENERATOR` declara la ruta; sin variable,
  la implementación real busca las rutas conocidas del generador de
  usuario al construirse y, si ninguna existe, se declara no
  alcanzable como estado, sin impedir arrancar. La búsqueda no vive
  en la lectura de configuración: esa solo lee el entorno y no debe
  depender del disco de la máquina que compila. Ruta declarada
  relativa o variable vacía es error de arranque que nombra la
  variable; ruta declarada ausente es generador no alcanzable, no
  error de arranque, porque abrir y leer debe seguir funcionando.
- **Invocación contrastada.** La documentación de Podman del
  generador fija el modo de depuración: binario generador con
  `--user --dryrun` y `QUADLET_UNIT_DIRS` apuntando al directorio
  que se quiere juzgar en vez de los comunes. Se invoca con
  argumentos separados, sin shell, entorno acotado —`HOME` y
  `XDG_RUNTIME_DIR` del despliegue si se conocen, `PATH` heredado y
  `QUADLET_UNIT_DIRS` al temporal—, plazo de 10 segundos y captura
  acotada por flujo. La salida enseñable es la cola recortada a
  8 KiB, marcada como salida de la herramienta, solo para la sesión
  que ya puede abrir el archivo y nunca al journal. El código de
  salida no basta —el generador sale con cero también cuando no
  parsea ningún archivo—: se exige además el bloque de la unidad
  esperada en su salida, con `ServiceName=` si el candidato lo
  declara.
- **Validación en contexto.** Temporal propio con permisos cerrados,
  copia de los archivos regulares con extensión Quadlet de la raíz
  —los cinco tipos gobernados y también `.pod`, `.kube` y
  `.artifact`, porque el generador los juzga juntos— y el candidato
  sustituido o añadido. Un vecino que es enlace a archivo regular se
  copia por su contenido, como lo lee el descubrimiento; el
  candidato que es enlace no se gobierna y se bloquea antes. El
  contexto se acota en total; si no cabe o no se puede copiar, la
  validación se declara no alcanzable con motivo en vez de validar a
  medias. El temporal se borra siempre, también con plazo vencido.
- **Sin generador, no se guarda.** Guardar, crear por el pipeline y
  restaurar un Quadlet se bloquean con código
  `generator_unavailable`, el motivo y la ruta declarada o las rutas
  buscadas, sin tocar el disco. No hay vía degradada de guardar sin
  validar. Abrir, listar copias y el resto del panel siguen igual.
- **Huella por contenido.** Abrir devuelve tamaño, fecha de
  modificación y resumen del contenido. El resumen es FNV-1a de
  128 bits: determinista entre arranques y suficiente para detectar
  el cambio ajeno accidental, que es el conflicto que se caza; no es
  una firma y no se presenta como tal. Guardar exige la huella base
  y el servidor compara tamaño y resumen contra el disco justo antes
  de escribir: el mismo contenido reescrito no es conflicto y un
  cambio con la misma fecha sí lo es. En conflicto contesta el
  contenido actual y su huella nueva en el detalle del error, sin
  tocar nada.
- **Copias previas.** Directorio por `PODPOT_BACKUP_DIR` o estado
  del usuario —`$XDG_STATE_HOME/podpot/backups` o
  `~/.local/state/podpot/backups`—, siempre fuera de la raíz
  descubierta: una ruta declarada dentro de la raíz es error de
  arranque y el pipeline lo vuelve a comprobar antes de copiar. Sin
  `HOME` ni `XDG_STATE_HOME` ni variable, el directorio queda sin
  resolver y guardar se bloquea con motivo, sin impedir arrancar un
  despliegue que hoy arranca sin `HOME`. Cada copia es un archivo
  `0600` en directorio `0700` con manifiesto hermano —ruta original,
  fecha, huella y quién guardó— y un identificador opaco sin rutas
  del cliente. Retención de 20 por archivo y 90 días, podada al
  guardar y sin borrar nunca la recién hecha. Sin copia posible no
  hay guardado.
- **Pipeline y orden.** Identidad gobernada y contenido de hasta
  1 MiB; lectura del actual con huella; conflicto; validación en
  contexto; relectura y conflicto otra vez; copia previa; relectura
  y conflicto antes del rename; guardado atómico reutilizando la
  escritura de la casa, con permisos conservados; `daemon-reload`
  sin reiniciar; poda de copias. Guardar el mismo contenido es un
  sin-cambios dicho como tal: ni copia, ni escritura, ni recarga, y
  no exige generador porque nada se escribe. Crear por el pipeline
  valida y escribe sin pisar; no hay versión anterior que copiar, así
  que no exige directorio de copias, y en este PR no tiene ruta HTTP:
  llega con la creación que termina en editor en el PR 2.
- **Recarga fallida.** Si `daemon-reload` falla con el archivo ya
  guardado, el archivo se queda, el error viaja como
  `reload_failed_after_save` con el identificador de la copia y la
  huella nueva en el detalle, el modelo se avisa igual porque el
  disco cambió y la restauración queda a un clic en el PR 2. No se
  deshace en silencio una escritura que sí ocurrió.
- **Restaurar es guardar.** La copia se lee por su identificador, el
  manifiesto tiene que casar con el archivo pedido y el contenido
  pasa por el mismo pipeline con la huella base que la ficha enseñó:
  conflicto, validación, copia de lo sustituido, atómico y recarga.
  Restaurar pide reautenticación delicada, como guardar.
- **Rutas y guardas.** `GET /api/v1/editor/quadlets/{file}/content`,
  `PUT` sobre la misma ruta, `GET
  /api/v1/editor/quadlets/{file}/backups` y `POST
  /api/v1/editor/quadlets/{file}/restore`, tras el gate de negocio,
  con CSRF y Origin en las mutaciones por nacer en el router de
  mutaciones. Abrir un Quadlet no pide reautenticación reciente, como
  hoy leer su definición; guardar y restaurar sí. La Quadlet propia
  declarada sigue bloqueada para guardar y restaurar en este PR,
  como en la vía tipada: permitir editarla validada llega con el
  editor en el panel en el PR 2. Un archivo con contenido inválido
  para el modelo sí se abre y se guarda validando igual, que es el
  que más lo necesita; un nombre de archivo inadmisible como
  identidad no se abre por esta API y el modelo lo sigue enseñando.
  Enlace simbólico en la raíz, directorio o no UTF-8 se contestan
  con su código y sin contenido inventado; más de 1 MiB se contesta
  con su tamaño y el límite.
- **Detalle en el error.** La envoltura de error gana un campo
  `details` opcional que solo aparece cuando el desenlace lo
  necesita: contenido y huella actuales en conflicto, salida del
  generador cuando no valida, ruta buscada cuando no hay generador,
  copia y huella cuando la recarga falla tras guardar, tamaño y
  límite cuando el contenido no cabe. Sin detalle, la envoltura es
  exactamente la de hoy.
- **Límite de cuerpo del editor.** Las rutas del editor llevan
  límite propio de 6 MiB más 64 KiB: es el sobre exacto de un
  contenido de 1 MiB en JSON en el peor caso de escape, para que
  ningún archivo dentro del límite de edición se quede fuera por la
  codificación. El límite de contenido de 1 MiB se comprueba tras
  deserializar y se rechaza sin tocar el disco. El resto de la API
  sigue en 1 MiB.
- **Marca pendiente derivada.** La lectura systemd del modelo gana
  la fecha de arranque del proceso —`ExecMainStartTimestamp` de
  D-Bus, en segundos— y la instantánea marca servicio, recurso y
  tarjeta con `pending_change`: `pending` si el archivo es más nuevo
  que el arranque de lo que corre, `unknown` si corre y la fecha no
  se conoce, `none` en el resto, con tarjetas y servicios afectados.
  En un recurso mandan los servicios que lo usan y corren; sin uso
  en marcha no hay pendiente. La comparación es en segundos, como la
  fecha que ya publica el modelo: guardar en el mismo segundo del
  arranque puede no marcar hasta el siguiente cambio, y se dice. La
  discrepancia `pending_apply` acompaña solo al `pending`.

## Riesgos

- El generador montado puede ser de otra versión que el del
  servidor: valida lo que la recarga rechazará o al revés. La
  contención es el montaje del generador del anfitrión en el ejemplo
  y la prueba con generador real en la máquina de Lorenzo dentro de
  la puerta de release.
- La validación en contexto copia la raíz, pero no todo lo que el
  generador mira fuera de ella —referenciados, secretos, imágenes—:
  la recarga fallida tras validar tiene salida diseñada y no se
  finge imposible.
- Dos vías de escritura conviven un PR: la tipada con guarda y la
  segura sin panel. Ningún cliente nuevo nace sobre la tipada y muere
  en el PR 2.

# Design

## Contexto

La fase 3 deja Update manual como PR 5: pull de registro,
`.image` y `.build` deduplicados, digest antes y después y
reinicio solo de lo que corría y cambió. El molde es el de
Down y Build: plan y ejecución en dos llamadas, listas
confirmadas que vuelven y trabajo de acción con resultado
por elemento. La ficha del `.image` sigue la misma vía con
una sola fuente y sin reiniciar servicios.

## Decisiones

### Plan en dos llamadas, con vía por servicio

- El plan lista por servicio su imagen declarada, su vía
  —`registry`, `image`, `build` o `local`—, si corre, el
  identificador resuelto actual si se conoce y su bloqueo
  por servicio si lo hay. Las fuentes se deduplican: un
  `.image` o `.build` compartido aparece una vez con las
  tarjetas afectadas, y dos servicios con la misma imagen de
  registro descargan una sola vez.
- Ejecutar devuelve las listas confirmadas de servicios y
  fuentes; el servidor re-resuelve y compara enteras. Si
  cambió la membresía, `409 update_plan_changed` diciendo
  qué entró o salió, sin descargar nada. Un plan bloqueado
  contesta `409 update_blocked`, en el molde de la casa.
- Una referencia rota, ambigua o no soportada, un archivo
  inválido o un servicio sin imagen declarada bloquean el
  plan entero: la lista no sería fiable. El resto de
  bloqueos son por servicio y no detienen a los demás: el
  `AuthFile=` de un registro, una fuente `.image` o `.build`
  inválida o sin cargar, y una imagen local ausente se
  atribuyen a los servicios que dependían de ellos, como su
  fallo al ejecutar. Si ningún servicio puede actualizarse,
  el plan no es ejecutable y lo dice.
- La vía sale de la resolución del modelo: referencia a
  recurso `.image` o `.build` —por archivo o por nombre de
  imagen que casa con su resultante— es esa fuente; el
  resto es registro, salvo imagen local sin registro:
  `localhost/<nombre>` sin puerto e identificador fijado
  `sha256:<hex>`. Una imagen local no se descarga: se
  compara su identificador resuelto y se aplica reiniciando
  si cambió y corría; si no está en disco, el servicio se
  dice fallido sin inventar un pull imposible. Un registro
  local con puerto, `localhost:5000/...`, sí es registro.

### AuthFile bloquea ese servicio, con la salida dicha

- El pull de registro va por la API de Podman y no hereda
  el `AuthFile=` del Quadlet. Un servicio de registro que
  lo declara entra en el plan bloqueado con el motivo y la
  salida —declarar un `.image`, que sí sabe de credenciales
  por su unidad— en vez de fallar con un error de registro
  críptico. No se lee el archivo de credenciales ni viaja
  su ruta en el plan más allá de la clave declarada.
- Con vía `.image` o `.build`, un `AuthFile=` en el servicio
  no bloquea: la credencial la usa la unidad de la fuente.

### Puerto de pull separado, con progreso acotado

- Puerto nuevo de descarga sobre la API de Podman, separado
  del inventario de solo lectura y del borrador, con su
  doble para pruebas: la foto no muta nada y descargar no
  borra nada. Sin CLI de Podman en la imagen.
- La descarga pide la imagen por la API compat
  (`POST /images/create`) separando nombre y etiqueta o
  digest, y lee el flujo de progreso línea a línea JSON:
  cada estado nuevo se publica como línea de acción del
  trabajo y del flujo, acotado en líneas y en tamaño; un
  error dentro del flujo o un estado no de éxito es el
  fallo del pull, con el mensaje de Podman recortado y sin
  credenciales. Plazo largo propio de 60 minutos por
  descarga, como Build; si vence, el servicio se dice
  fallido sin reiniciar.
- `.image` y `.build` se ejecutan reiniciando su unidad por
  D-Bus con el plazo largo del PR 4: arrancar una unidad ya
  activa no descargaría ni reconstruiría nada.

### Digest: identificador resuelto contra el contenedor

- Antes de descargar o construir, el trabajo anota por
  servicio el identificador de la imagen que su contenedor
  usa y el que resuelve su imagen declarada en el
  inventario; después de las fuentes, vuelve a resolver.
  El identificador es el id de imagen del inventario, no el
  digest de repositorio: una imagen construida en casa no
  siempre tiene digest de registro y el id sí cambia al
  reconstruir.
- Reinicia solo si el servicio corría y el identificador
  resuelto tras las fuentes difiere del que usa su
  contenedor. Así, una imagen construida antes con Build
  separado se aplica con Update aunque la fuente no cambie
  en este trabajo, y si nada cambió nada se reinicia.
- Parado: si el resuelto cambió durante el trabajo, el
  resultado es descargado sin reiniciar por estar parado y
  la tarjeta se queda parada; si no cambió, sin cambio.
- No comprobable —capa Podman caída, contenedor sin
  identificador, imagen declarada sin resolver tras la
  fuente o resolución ambigua con varias imágenes— no
  reinicia y se dice como tal. En un servicio en marcha es
  elemento en error, porque lo que corría no se actualizó
  ni se puede afirmar que estuviera al día; parado, la
  descarga hecha se dice descargada sin poder comprobar el
  cambio.
- La imagen vieja queda en disco: ningún paso borra la
  anterior. La línea final del trabajo lo dice como
  huérfana para la limpieza de la fase 4 cuando algo se
  reinició con imagen nueva.

### Orden fijo y parcial dicho por servicio

- Primero todas las fuentes en secuencia, deduplicadas y
  sin detenerse en el fallo de una; después los reinicios
  de lo cambiado que corría, en secuencia. Un fallo de
  fuente se atribuye a cada servicio que dependía de ella
  sin reiniciar ninguno de esos, y no detiene el resto.
- Los elementos del trabajo son los servicios —la ficha del
  `.image`, su único elemento—: el resultado por servicio
  lleva código estable, `unchanged`, `updated_restarted`,
  `downloaded_not_restarted`, `digest_not_checkable` o el
  fallo que toque, y mensaje en lenguaje llano.
- Claves de exclusión: la tarjeta accionada, cada tarjeta
  afectada por una fuente compartida y cada entidad fuente.
  La salida se publica en el hub de cada tarjeta afectada
  y cada servicio se registra en el journal con actor,
  tarjeta, acción y resultado, sin contenido ni secretos.

### La propia: aviso de corte y reautenticación si corre

- Update sobre la tarjeta propia se permite con el aviso
  expreso de que el panel se cortará unos segundos si la
  imagen cambió. Como el cambio solo se sabe tras
  descargar, la reautenticación se pide antes de nacer el
  trabajo cuando el servicio propio corre y podría
  reiniciarse; parada, no hay corte que proteger y no se
  pide. Plan y ejecución la exigen igual, y tras
  reautenticarse se confirma de nuevo con el plan a la
  vista: nada se reejecuta solo.
- La ficha de un `.image` que usa la propia avisa de que la
  imagen nueva afectará a podpot en su próximo reinicio,
  sin reautenticación: descargar no lo reinicia.

### Salida en el flujo: el .image entra en el hub

- La membresía de una tarjeta pasa a ser sus servicios más
  los `.build` y `.image` que referencia, con el mismo
  criterio de procedencia, compartida por suscripción y
  publicación. La cola inicial incluye las líneas recientes
  de la descarga; con filtro por un servicio, las líneas de
  la fuente quedan fuera salvo las de acción.

## Fuera de este PR

- Gobierno del auto-update, temporizador, comprobación,
  actualizar seleccionados o todo, vuelta atrás y Ajustes:
  fase 5. Update no anota digest para volver atrás ni
  marca actualización disponible o revertida.
- Limpieza de la imagen vieja huérfana: fase 4.
- Últimas acciones y webhook: PR 6 y 7 de la fase.

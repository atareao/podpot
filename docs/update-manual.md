# Update manual por tarjeta

[English](update-manual.en.md)

Update descarga y construye las imágenes de una tarjeta y
reinicia solo lo que corría y cambió, como en dockrs. Es
manual y por tarjeta; actualizar seleccionados o todo lo
disponible desde la lista y la comprobación periódica
viven en su guía —ver
`docs/actualizacion-global-periodica.md`— y la vuelta
atrás, manual y automática, en las suyas. Antes de descargar se
anota la imagen anterior guardada, protegida en limpieza.
La ficha de un
`.image` descarga por la misma vía sin reiniciar ningún
servicio: aplicar la imagen nueva es Update de la tarjeta o
Restart.

## Plan y confirmación

- El botón **Update** vive en la tarjeta y en su ficha. Al
  abrirlo se pide el plan al servidor y se enseña tal cual
  antes de actuar: por servicio su imagen declarada, su vía
  —descarga de registro, descarga por su `.image`,
  construcción por su `.build` o imagen local ya en disco—,
  si corre y el identificador resuelto actual si se conoce;
  y las fuentes deduplicadas, con si son compartidas, con
  qué otras tarjetas y a qué servicios afectan.
- Ejecutar devuelve las listas confirmadas de servicios y
  fuentes y el servidor vuelve a resolver contra el modelo:
  si la membresía cambió desde el plan, bloquea con
  `409 update_plan_changed` sin descargar nada y dice qué
  cambió. Se pide el plan de nuevo y se confirma la lista
  nueva. Ejecutar un plan bloqueado contesta
  `409 update_blocked`.
- Bloquean el plan entero una referencia rota, ambigua o no
  soportada, un archivo inválido o un servicio sin imagen
  declarada: la lista no sería fiable.
- Bloquean solo a su servicio, sin detener al resto: un
  servicio de registro que declara `AuthFile=` —el pull por
  la API de Podman no hereda esa credencial; la salida es
  declarar un `.image` para su imagen y referenciarlo—, una
  fuente `.image` o `.build` inválida o sin cargar, y una
  imagen local que no está en disco. Si ningún servicio
  puede actualizarse, el plan lo dice y no se ejecuta.
- La tarjeta propia de podpot en marcha pide
  reautenticación reciente ya en el plan, con el aviso de
  que si la imagen cambió el panel se cortará unos segundos
  al reiniciarla. Al volver de reautenticarse se abre el
  diálogo y se confirma de nuevo: nada se reejecuta solo.
  Parada, descarga sin levantarse y sin reautenticación.

## Qué vía entra

La vía sale de la resolución del modelo, sin segunda verdad:
referencia a un `.image` o un `.build`, por archivo o por
nombre que casa con su resultante, es esa fuente; el resto
es registro, salvo imagen local sin registro
—`localhost/<nombre>` sin puerto o identificador fijado—,
que no se descarga: se compara lo que ya hay en disco y se
aplica reiniciando si cambió. Un registro local con puerto,
como `localhost:5000/app`, sí se descarga. La misma imagen
de registro en dos servicios se descarga una sola vez,
también escrita de dos formas que resuelven igual.

## Ejecución como trabajo

Update nace como trabajo de acción con resultado por
servicio. Orden fijo: primero todas las fuentes en
secuencia —pull de registro por la API de Podman, `.image`
y `.build` reiniciando su unidad por D-Bus—, sin detenerse
en el fallo de una; después los reinicios. El plazo de cada
descarga o construcción es de 60 minutos; si vence, el
servicio se dice fallido sin reiniciar, avisando de que la
unidad puede seguir en systemd.

El digest es el identificador de imagen resuelto antes y
después, no el digest de repositorio: una imagen construida
en casa puede no tener digest de registro y su identificador
sí cambia al reconstruir. Se reinicia solo si el servicio
corría y el identificador resuelto tras las fuentes difiere
del que usa su contenedor, así una imagen construida antes
con Build separado se aplica con Update. Si nada cambió,
nada se reinicia. Una tarjeta parada descarga y se queda
parada. Un pull o build fallido nombra el servicio y no lo
reinicia con una imagen a medias; el fallo de una fuente
compartida se atribuye a cada servicio dependiente. Si el
digest no se puede comprobar —capa de Podman caída,
contenedor sin identificador o resolución ambigua— no se
reinicia a ciegas y se dice como tal. La imagen vieja queda
en disco como huérfana recuperable por la
[limpieza protegida](limpieza-protegida.md), y la línea
final del trabajo lo dice.

Las unidades de los `.image` y `.build` referenciados entran
en el lector del hub de logs de la tarjeta, así que la
salida de la descarga o la construcción se lee en el mismo
flujo, mezclada con el progreso del pull y la salida de la
acción. Si una fuente es compartida, la salida se publica en
el flujo de cada tarjeta afectada y el trabajo se sigue
desde todas ellas, con serialización por claves de tarjeta
y fuente. Cada servicio se registra en el journal con
usuario, tarjeta, acción y resultado, sin contenido ni
secretos.

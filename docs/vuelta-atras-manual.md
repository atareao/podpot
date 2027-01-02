# Vuelta atrás manual

[English](vuelta-atras-manual.en.md)

Estado: hecho en el PR 6 de la fase 5, fusionado en el
#117, con la vuelta atrás automática en el PR 7
—ver `docs/vuelta-atras-automatica.md`— y la fase 5
cerrada en `development` al fusionar su cierre. La
puerta de release sigue abierta sin excepción:
nada de esto autoriza fusionar a `main` ni publicar
release hasta probar el ejemplo en la máquina de Lorenzo
—vuelta atrás y descarte contra su Podman real, limpieza
sin ofrecer la anterior protegida y ligereza medida allí—
y obtener su aprobación expresa.

Cuando podpot actualiza un servicio —Update de tarjeta,
actualización global o descarga desde la ficha de un
`.image`— anota antes de descargar la imagen anterior y
la candidata en el estado persistente. La ficha del
servicio enseña el estado de vuelta atrás y ofrece el
botón *Volver atrás* mientras la anterior siga en disco y
dentro del plazo de Ajustes —7 días por defecto—. Si la
anterior ya no está, el plazo caducó o el estado no se
pudo leer, el botón se desactiva con el motivo escrito.

## Volver atrás

- Plan exacto antes de tocar nada: todos los servicios
  que comparten la referencia efectiva, avisos y
  bloqueos. Plan y ejecución piden reautenticación
  reciente.
- Ejecutar reetiqueta la imagen anterior anotada con la
  referencia efectiva declarada por la API de Podman, sin
  editar el Quadlet. La referencia efectiva es la de la
  fuente —registro o local, o la resultante de un
  `.image` o un `.build`—, no el nombre del archivo del
  recurso. Una referencia fijada por digest bloquea
  dicho: reetiquetar no cambiaría lo que el Quadlet
  resuelve.
- Después se anota la actualización como revertida y se
  reinicia solo lo que corría, en secuencia, con
  resultado por servicio. Si reetiquetar falla, nada se
  anota revertido y nada se reinicia. Si un reinicio
  falla, la marca queda y el parcial se dice.
- Un servicio parado se reetiqueta y queda marcado
  pendiente de arranque, sin levantarlo.
- La propia de podpot puede volver atrás desde su ficha,
  con aviso de corte; si entra solo por compartir la
  referencia con otro servicio, el plan bloquea dicho.

## Imagen compartida

Reetiquetar toca el almacén común de imágenes: el plan
lista todos los servicios que comparten la referencia
efectiva y bloquea si alguno no entra —sin anotación,
con anterior o candidata distintas, con la imagen
declarada cambiada desde la anotación, bloqueado en el
modelo o ya revertido en otro estado—. No se elige una
anotación a ciegas.

## Candidata bloqueada y marca revertida

Al volver atrás, la candidata queda anotada por
identificador y digest y bloqueada durante el plazo de
Ajustes. La tarjeta y la ficha enseñan la marca
*Actualización revertida*.

- La comprobación sin descargar no marca disponible la
  candidata bloqueada: la dice revertida, con la salida
  de descartar la vuelta atrás o esperar al plazo, y sin
  aviso webhook de disponible.
- La actualización global la excluye o la bloquea dicha,
  con la candidata nombrada; no se reintenta en silencio.
- El Update manual de tarjeta y la descarga desde la
  ficha de un `.image` avisan del bloqueo con la
  candidata nombrada y piden confirmación expresa exacta
  en el plan confirmado; sin ella bloquean sin descargar.
- El temporizador nativo de Podman no obedece el bloqueo
  de podpot: si la política efectiva sigue activa, la
  ficha y el plan lo avisan con la salida de quitar la
  política o parar el temporizador. Podpot no para nada
  en silencio.

## Descartar y caducar

Descartar la vuelta atrás —desde la ficha, con plan
exacto y reautenticación reciente— limpia anterior,
candidata, marca revertida y bloqueo, y libera la
protección en limpieza. Si la candidata sigue en disco,
se reetiqueta como declarada antes de limpiar la
anotación, sin reiniciar nada; si ya no está, se dice y
se descarta igual. Si reetiquetar la candidata falla, no
se descarta nada.

Pasado el plazo sin descartar, la vuelta atrás caduca:
ya no se ofrece y la anterior y la candidata vuelven a
ser huérfanas ofrecibles en limpieza si nada más las
protege. Cambiar el plazo en Ajustes mueve la caducidad
de lo no revertido; un bloqueo ya puesto al revertir no
se reescribe.

## Limpieza

Mientras la anotación protege —plazo sin caducar o
bloqueo de revertida vigente— la imagen anterior y la
candidata no se ofrecen en limpieza. Si el estado de
actualizaciones es ilegible, limpieza no ofrece imágenes
ni caché y lo dice, dejando el resto de categorías.

## Registro

La vuelta atrás y el descarte se registran por servicio
con actor, objetivo y resultado, sin contenido ni
secretos. La salida del trabajo se mezcla en el flujo de
logs de cada tarjeta afectada. No hay aviso webhook de
la vuelta manual: quien la pide está delante.

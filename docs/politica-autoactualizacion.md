# Política de autoactualización

[English](politica-autoactualizacion.en.md)

Estado: hecho en el PR 2 de la fase 5, con el
temporizador nativo gobernado y la página de
actualizaciones hechos en el PR 3 y la comprobación
manual sin descargar en el PR 4 y actualizar desde la
lista con comprobación periódica en el PR 5, la vuelta
atrás manual en el PR 6 y la automática en el PR 7, con
la fase 5 cerrada en `development` al fusionar su
cierre. La puerta de release sigue
abierta sin excepción: nada de esto autoriza fusionar a
`main` ni publicar release hasta probar el ejemplo en
la máquina de Lorenzo —política cambiada contra su
Podman real y etiqueta efectiva tras recrear incluida—,
medir la ligereza real allí y obtener su aprobación
expresa.

podpot gobierna el auto-update nativo de Podman sin
reinventarlo: la política vive en el Quadlet como
`AutoUpdate=registry` o `AutoUpdate=local`, y quien
descarga y recrea es Podman con su temporizador. El
Update manual de tarjeta sigue existiendo como estaba.

## Declarada contra efectiva

Cada servicio enseña dos verdades:

- *Declarada*: lo que dice el Quadlet, normalizada a
  sin autoactualización, `registry`, `local` o no
  soportada. El alias histórico `image` declarado a
  mano se enseña no soportada: se puede sustituir o
  retirar desde el panel.
- *Efectiva*: lo que dice la etiqueta
  `io.containers.autoupdate` del contenedor real, con
  el alias histórico leído como `registry`. Sin
  contenedor es desconocida y se dice desconocida.

Cuando discrepan, la marca *pendiente de aplicar* vive
hasta recrear el contenedor, porque la etiqueta solo
nace al recrearlo. Una tarjeta que mezcla políticas por
servicio se dice *mezclada*, con sus activos y
pendientes contados. Una política activa con el
temporizador parado, ausente o degradado lleva el
aviso real de su estado, con la salida de la página
*Actualizaciones*; con el temporizador activo no se
avisa de mentira. Ver
`docs/temporizador-autoactualizacion.md`.

## El interruptor

El botón *Política* de tarjeta y de servicio abre un
selector de tres estados y pide el plan exacto antes
de confirmar: archivos que se tocarían con su política
de origen, bloqueos con motivo y salida, y avisos.
Confirmar reescribe solo la línea `AutoUpdate=` dentro
de `[Container]`, dejando el resto del archivo byte a
byte: sustituye conservando la sangría, inserta tras
`Image=` si falta y retira la línea al pasar a sin
política. El conjunto entero se valida con el
generador en una pasada, se guarda copia previa de
cada archivo que cambia antes de escribir ninguno, la
escritura es atómica y hay una sola recarga de
systemd. Nada se reinicia ni se descarga.

Bloquea dicho, sin escribir nada:

- `AutoUpdate=` duplicada —también con el mismo
  valor—, continuada con barra, fuera de `[Container]`
  o sin sección `[Container]`.
- Sin generador alcanzable: sin generador no se guarda
  ningún Quadlet, falla cerrado.
- Para `registry`: sin imagen declarada, nombre corto
  sin cualificar, imagen fijada por digest, imagen
  local o resuelta por un recurso `.image` o `.build`.
  Cada bloqueo dice su salida: cualificar el nombre,
  declarar el recurso o usar `local` si hay paso local.
- Archivo inválido o servicio bloqueado en la tarjeta.

`local` sobre una fuente de registro sin paso local
avisa sin bloquear: la política se escribe y el aviso
dice que no habrá nada local que recoger.

El interruptor es estricto: si el plan cambió desde
que se enseñó —huellas o membresía de la tarjeta— no
se escribe ninguno y se pide plan nuevo. Un fallo de
escritura a mitad restaura lo escrito y el parcial se
dice por archivo con sus copias.

## La política por defecto

La política por defecto vive en *Ajustes*, guardada en
HOME y modificable por el usuario. Manda en la
plantilla de cada servicio nuevo: el editor la enseña
antes de guardar y se puede editar o quitar en el
texto. Si Ajustes no responde al crear, se dice y la
plantilla nace sin política, sin fingir el defecto.

Guardar el defecto no reescribe ningún Quadlet
existente. Aplicarla a los existentes va por botón
aparte en *Ajustes*, con la lista exacta de archivos
que se tocarían, exclusiones dichas —la propia
siempre, lo inválido y lo bloqueado por referencia—,
confirmación y reautenticación reciente en plan y
ejecución. Solo se toca lo confirmado: lo que cambió
desde el plan falla dicho por elemento y el resto se
aplica, con el parcial enseñado por archivo. El botón
aplica el defecto guardado, no un borrador sin
guardar: si el borrador difiere, el botón se
deshabilita diciéndolo.

## La propia de podpot

podpot no se autoactualiza por defecto y no se activa
la política a sí mismo desde el panel: el selector la
deshabilita con el motivo escrito. Si se le pone
`AutoUpdate=registry` a mano en su Quadlet, la tarjeta
protegida lo enseña con aviso de corte —actualizarla
corta el panel— y quitarla desde el panel sí se
permite, con reautenticación reciente. Aplicar el
defecto a existentes la excluye siempre, dicha en la
lista. Activar una tarjeta que contiene la propia
bloquea entero si eso cambiaría la declarada de la
propia: se quita o se activa por servicio.

## Registro

Cada plan y cada cambio quedan en el registro de
acciones y en últimas acciones con etiqueta en llano,
actor, objetivo con la política destino y resultado
`ok`, `partial` o `error`, sin contenido de archivos.

# Design

## Decisiones del plan aplicadas

Las decisiones 5, 6 y la mitad de la 16 del plan de
fase 5: declarada contra efectiva con tarjeta
mezclada dicha, interruptor y aplicación del defecto
sobre el pipeline del editor, y reautenticación solo
para aplicar a existentes y tocar la política de la
propia.

## Modelo

Cada servicio lleva su política en un objeto propio:
declarada normalizada —`none`, `registry`, `local` o
`unsupported` con el valor crudo conservado en el
campo histórico—, efectiva —`none`, `registry`,
`local`, `unsupported` o nula sin contenedor que la
diga— desde la etiqueta
`io.containers.autoupdate`, alias `image` como
`registry`, marca pendiente y avisos. Pendiente es
declarada activa que la efectiva aún no casa, o
declarada ausente con efectiva activa: sin contenedor
y declarada activa también es pendiente, porque la
etiqueta solo nace al recrear. Declarada ausente sin
contenedor no es pendiente: no hay nada que aplicar.

La tarjeta resume sin mentir: estado único si todos
casan, `mixed` si mezclan, conteo de pendientes y de
activos. El aviso de temporizador no gobernado viaja
como texto cuando hay política declarada activa,
hasta que el PR 3 sepa el estado real.

## Reescritura

Solo la línea `AutoUpdate=` dentro de `[Container]`,
resto byte a byte, como mover etiqueta. Sustituir la
existente conservando sangría, insertar tras `Image=`
si existe y si no al abrir la primera sección
`[Container]`, retirar la línea al pasar a sin
política. Duplicada —también con el mismo valor—,
continuada, en otra sección con valor que mande o
sin sección bloquea dicho: a diferencia de la
etiqueta, aquí no se limpia en silencio porque dos
valores son dos intenciones. Valor no soportado se
puede sustituir o retirar: es justo lo que hay que
arreglar. Sin cambio no se toca ni una línea.

## API y ejecución

Plan y ejecución en dos llamadas, en el molde de
Down y Build: servicio en
`POST /api/v1/model/entities/{file}/auto-update/plan`
y `.../auto-update`, tarjeta en
`POST /api/v1/model/cards/{id}/auto-update/plan` y
`.../auto-update`, y aplicar el defecto en
`POST /api/v1/settings/default-auto-update/apply/plan`
y `.../apply`. El plan lista archivos exactos con
huella, política actual y si cambiarían, bloqueos,
avisos y exclusiones; ejecutar devuelve la lista
confirmada y re-resuelve: membresía o huella
cambiadas bloquean sin escribir en el interruptor.

La ejecución valida el conjunto entero con el
generador en una pasada, copia todos antes de
escribir ninguno, escribe atómicamente y recarga una
vez, sin reiniciar. En el interruptor, fallo de
escritura a mitad restaura lo escrito y el parcial se
dice, como mover etiqueta. Al aplicar el defecto a
existentes el parcial es por elemento: lo bloqueado
o cambiado se excluye dicho y el resto se aplica,
con resultado por archivo y una sola recarga; la
política confirmada tiene que seguir siendo la de
Ajustes o el plan caducó entero.

Bloqueos de referencia para `registry`: sin imagen,
nombre corto sin cualificar, fijada por digest,
imagen local sin puerto de registro o resuelta por
`.image` o `.build`, cada uno con su salida. Aviso
sin bloqueo para `local` sobre fuente de registro
sin paso local. Propia: activar bloqueado con
`protected_unit`, quitar permitido con
reautenticación reciente en plan y ejecución, y
aplicar el defecto la excluye siempre dicha.

## Panel

Botón de política en tarjeta y en ficha de servicio
que abre un diálogo con selector de tres estados;
al elegir se pide el plan y se enseña la lista exacta
con bloqueos y avisos antes de confirmar. La marca
pendiente, la mezclada y el aviso de temporizador se
enseñan donde vive la política. La creación lee el
defecto de Ajustes, lo aplica a la plantilla de
servicio y lo dice antes de guardar; si Ajustes no
responde, se dice y la plantilla nace sin política,
sin fingir el defecto. La página de Ajustes gana el
botón de aplicar a existentes con el mismo diálogo
de plan y reautenticación guiada sin ejecutar sola.

## Huecos resueltos con criterio

- Rutas y campos en inglés como el resto del cable;
  página, diálogo y guía en español.
- El campo histórico `auto_update` en crudo se
  conserva para no romper consumidores; la política
  normalizada vive en el objeto nuevo.
- Insertar tras `Image=` y no al final de la sección:
  la política se lee junto a la imagen que gobierna.
- Duplicada con el mismo valor bloquea, a diferencia
  de la etiqueta: no hay reinicio que la haga
  inofensiva y el generador manda el último valor.
- Aplicar el defecto excluye también lo bloqueado por
  referencia, no solo propia e inválidos: el parcial
  por elemento del plan lo cubre y se dice por qué.
- Sin trabajo en segundo plano: escribir archivos y
  recargar es la operación acotada del editor, no una
  acción larga; el resultado viaja en la respuesta.

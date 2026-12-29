# Proposal

## Why

El PR 1 de la fase 2 dejó el guardado seguro en backend: validar
con el generador en contexto, conflicto por huella, copia previa
restaurable y marca de cambio pendiente. El panel sigue editando
con el formulario tipado y su guarda canónica, que bloquea cualquier
archivo con comentarios o claves no modeladas, y creando con el
aviso de formulario provisional. Este es el PR 2 del plan
`plans/PLAN-034.md`: el editor llega al panel y la vía tipada muere.

## What Changes

- Ruta de editor cargada de forma diferida: texto entero con
  resaltado propio y números de línea, guardar, cancelar con aviso
  si hay cambios sin guardar, y desenlaces dichos sin fingir:
  guardado con marca pendiente, no valida con la salida del
  generador a la vista y el texto intacto, conflicto con diferencia
  y tres salidas explícitas, sin generador en solo lectura con
  motivo y montaje que falta, recarga fallida con restauración a un
  clic y archivo mayor de 1 MiB no editable con su tamaño.
- Editar desde tarjeta, servicio, recurso y ficha abre el editor
  con contenido y huella. Un archivo inválido para el modelo
  también se abre y se arregla; la tarjeta propia se edita validada
  sin aplicar hasta el siguiente reinicio, sin botón de aplicar que
  corte el panel sin aviso expreso.
- Los tres caminos de creación terminan en el editor con plantilla
  mínima válida precargada y la etiqueta ya puesta donde toca;
  guardar crea por el pipeline sin pisar nombre existente y sin
  arrancar nada. Fuera el aviso de formulario tipado provisional;
  la plantilla sigue sin escribir `AutoUpdate=` hasta la fase 5 y
  se dice.
- Copias previas en la ficha, con fecha y quién guardó, y restaurar
  con confirmación que dice qué se sustituye y que lo sustituido
  también se copia.
- Marca de cambio pendiente de aplicar en tarjeta, servicio,
  recurso y ficha, con botón de reiniciar lo afectado que solo toca
  servicios que ya corrían y lista las tarjetas afectadas en
  recurso compartido. Estado desconocido dicho sin botón.
- Borrador del editor que sobrevive al salto de reautenticación con
  el patrón actual, extendido a texto y huella; si el borrador no
  cabe, se avisa antes de saltar.
- Retirada de la vía tipada de escritura: formulario de creación y
  edición, `POST` y `PATCH /api/v1/quadlets`, render desde campos
  modelados y guarda `unmodelled_content` con su código. La
  lectura tipada de la definición se queda para la ficha de
  inspección y el borrado sigue como está hasta el PR 5.
- API de contenido gana crear un archivo nuevo por el pipeline y
  consultar el estado del generador antes de crear; guardar y
  restaurar la Quadlet propia deja de bloquearse.

## Capabilities

### Modified Capabilities

- `editor`: creación por la API de contenido, estado del generador
  consultable y Quadlet propia editable por el pipeline.
- `quadlet-creation`: crear es plantilla en el editor validada por
  el generador; fuera render tipado y sanitización de campos.
- `quadlet-edition`: editar es texto entero por el pipeline; fuera
  la guarda canónica; el borrado se queda hasta el PR 5.
- `ui`: editor en el panel, creación que termina en editor, copias
  en la ficha, marca pendiente con botón y tarjeta propia editable.
- `api-shell`: rutas de contenido con crear y estado del generador;
  rutas tipadas de escritura retiradas.

## Impact

- Frontend: página de editor diferida, diferenciador por líneas
  propio, plantillas de creación como texto, cliente y tipos del
  editor, panel con marca pendiente y copias en la ficha, y
  retirada de `FormularioDeCreacion` con sus tests.
- Backend: crear por la API de contenido, estado del generador,
  guarda de la propia solo para borrar y retirada de la escritura
  tipada con su guarda.
- Sin dependencia frontend nueva: el resaltado es propio y mínimo,
  para no tocar el lock sin poder regenerarlo en esta máquina.

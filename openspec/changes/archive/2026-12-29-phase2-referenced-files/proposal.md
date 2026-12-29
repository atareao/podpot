# Proposal

## Why

El PR 2 de la fase 2 puso el editor de Quadlets en el panel, pero un
archivo referenciado por un servicio o recurso —un entorno, un
Containerfile, un `AuthFile=` o un secreto— todavía obliga a salir a
SSH. Es el PR 3 del plan `plans/PLAN-034.md`: cualquier ruta
referenciada accesible se edita con la misma red que un Quadlet y lo
que no se alcanza dice el montaje que falta.

## What Changes

- El modelo resuelve las referencias de sistema de archivos contra el
  disco visible: expande `%h` y `~` con el HOME del despliegue,
  relativos contra la raíz de Quadlets y `%%` como porcentaje literal;
  publica ruta resuelta, ruta real si existe, si es editable, motivo
  si no lo es, montaje exacto que falta cuando procede, tamaño y
  fecha. Lo accesible fuera de la raíz deja de fingirse inaccesible
  por el solo hecho de estar fuera.
- Abrir, guardar, listar copias y restaurar un referenciado se
  identifica por entidad, clave y valor declarados y se resuelve en
  el servidor contra el modelo reconstruido. La API no acepta una
  ruta libre del cliente: lo no declarado se rechaza sin leerlo.
- Abrir también pide reautenticación reciente, porque puede enseñar
  un secreto. Guardar usa huella, conflicto con diferencia, copia
  previa restaurable, límite de 1 MiB y escritura atómica, sin
  validación de generador y sin `daemon-reload` inventado. Sin
  generador alcanzable, el referenciado se sigue guardando.
- Un enlace simbólico se enseña con su ruta real y se guarda sobre el
  destino conservando sus permisos, sin sustituir el enlace. Un
  directorio u otro no regular se enseña como tal y no se abre. Una
  referencia rota no se crea en silencio desde el editor.
- Si la referencia apunta a un Quadlet descubierto, no se salta su
  pipeline: la ficha enlaza al editor de ese Quadlet, con validación
  y recarga.
- La marca de cambio pendiente incorpora la fecha de los
  referenciados editables: en el servicio que los declara y, cuando
  cuelgan de un recurso, en ese recurso y en las tarjetas que lo
  usan, listando servicios y tarjetas afectadas. Aplicar reinicia
  solo lo que ya corría.
- La ficha de servicio y de recurso hace accionables sus referencias
  de archivo: abrir si editable, motivo y montaje si no. El editor
  reutiliza la ruta diferida, el conflicto, las copias y el borrador
  de reautenticación, sin contenido en URL, journal ni descargas.

## Capabilities

### Modified Capabilities

- `editor`: referenciados editables resueltos contra el modelo, con
  reautenticación al abrir, enlace al destino y sin generador ni
  recarga al guardar.
- `modelo`: resolución enseñable de rutas referenciadas y marca
  pendiente derivada también de ellas.
- `ui`: referencias accionables en la ficha y editor de referenciado
  con sus estados dichos.
- `api-shell`: rutas de contenido de referenciado identificadas por
  entidad, clave y valor declarados, tras el gate y con
  reautenticación también al abrir.

## Impact

- Backend: resolución de referencias en el modelo, pipeline de
  referenciado sobre el de copias y conflicto, escritura atómica por
  ruta real, rutas de API y errores con detalle sin contenido.
- Frontend: tipos y cliente del editor, referencias accionables en
  la ficha, modo referenciado en la página de editor, copias y
  borrador extendidos.
- Sin dependencia nueva y sin tocar workflows ni despliegue más allá
  de explicar montajes en la guía.

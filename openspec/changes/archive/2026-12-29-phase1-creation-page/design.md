# Design

## Contexto

La especificación manda que los tres caminos de creación terminen
en el editor con plantilla válida, pero el editor seguro es fase
2. La decisión 9 del plan de fase 1 fija la forma provisional: los
tres caminos terminan en el formulario tipado actual extendido a
los cinco tipos y a la etiqueta, dicho en la interfaz. La
decisión 10 acota la edición tipada: aprende la etiqueta, las
referencias por archivo y los campos mínimos de `.image` y
`.build`; todo lo demás sigue bloqueando con
`unmodelled_content`.

## Decisiones

- El borrador tipado gana `stack` (solo `.container`, se renderiza
  como `Label=podpot.stack=<nombre>`), `networks` (referencias
  `Network=` por archivo) y los campos mínimos de los tipos
  nuevos: `.image` reutiliza `image`; `.build` gana `image_tag` y
  `file`. `pod_name` desaparece con `.pod`.
- El nombre de tarjeta se valida con el mismo charset que el stem
  antes de tocar disco: es el valor de una etiqueta y la identidad
  de la tarjeta, no texto libre.
- El orden canónico del render pone la etiqueta tras `Image=` y
  las referencias `Network=` tras los puertos, antes de
  `Volume=`: un archivo creado por el panel se puede reeditar sin
  caer en la guarda canónica, y un archivo ajeno con otro orden
  sigue bloqueado como hoy.
- La página de creación vive en su propia ruta y lee las tarjetas
  descubiertas del modelo para el camino de servicio en tarjeta
  existente. Al crear, vuelve a la principal enseñando la tarjeta
  creada desde el modelo refrescado, sin inventar estado.
- Crear no arranca nada: guardar escribe y recarga, y el Start
  sigue siendo decisión del usuario. La plantilla no escribe
  `AutoUpdate=`: la política por defecto es fase 5 y se dice en
  la página.

## Riesgos

- La guarda canónica sigue siendo estricta con archivos ajenos:
  etiqueta o referencias en otro orden bloquean la edición hasta
  el editor de la fase 2. Es el comportamiento declarado, no una
  regresión nueva.

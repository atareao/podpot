# ui Specification

## MODIFIED Requirements

### Requirement: Creación desde el panel

El panel SHALL ofrecer una página propia de creación con
tres caminos: tarjeta nueva pidiendo nombre de tarjeta y
del primer servicio, servicio en una tarjeta existente
elegida de las descubiertas, y recurso de tipo volume,
network, image o build con su nombre. Cada camino SHALL
terminar en el editor con la plantilla mínima válida
precargada como texto, con la etiqueta ya puesta cuando
toca y la política por defecto de Ajustes aplicada y
enseñada antes de guardar en las plantillas de servicio,
sin aviso de formulario provisional ni de que no se
escribe `AutoUpdate=`. Nada SHALL arrancarse al crear y
abandonar el editor sin guardar NO SHALL dejar archivo
escrito. Al guardar con éxito SHALL volverse al panel
enseñando lo creado desde el modelo refrescado, sin
inventar estado; al fallar SHALL mostrarse el error
devuelto por la API sin dar la creación por buena. La
página principal NO SHALL llevar formulario siempre
visible, y SHALL ofrecer atajos desde la tarjeta a crear
servicio en ella y desde recursos a crear recurso.

### Requirement: Página de Ajustes diferida

El panel SHALL tener página de Ajustes en ruta diferida
`/ajustes`, enlazada desde la pantalla principal, con
origen de cada valor enseñado, cada preferencia diciendo
cuándo empieza a mandar, degradado de solo lectura con
el montaje que falta y reautenticación guiada sin guardar
sola al volver. La política por defecto SHALL decir que
se aplica a los servicios nuevos y ofrecer aplicarla a
los existentes con lista exacta. NO SHALL llevar
selector de idioma ni campos de arranque u OIDC.

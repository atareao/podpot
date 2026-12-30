# Design

## Decisiones del plan aplicadas

Las decisiones 1 a 4 y la mitad de la 16 del plan de
fase 5: rutas y formato TOML con versión de esquema,
estado separado del de preferencias, montajes mínimos
con degradado dicho, webhook con Ajustes mandando y la
variable como semilla heredada, y reautenticación solo
al cambiar la URL.

## Archivos y valores

Ajustes en `~/.config/podpot/settings.toml`, respetando
`XDG_CONFIG_HOME` absoluto; estado en
`~/.local/state/podpot/update-state.toml`, respetando
`XDG_STATE_HOME` absoluto. XDG relativo se ignora, se
cae al defecto de HOME si es absoluto y el aviso viaja
en la vista de Ajustes y en el volcado de arranque. Sin
ruta resoluble no hay archivo: solo lectura degradada
con el montaje exacto, sin fingir persistencia.

Claves de Ajustes, en inglés como el resto del cable:
`schema_version`, `default_auto_update` —`none`,
`registry` o `local`—, `check_frequency` —`off`,
`hourly`, `every_6_hours`, `daily` o `weekly`—,
`check_time` en hora y minuto, `webhook_update_available`,
`webhook_url` o `webhook_disabled` expreso,
`rollback_window_minutes` de 1 a 60 y
`rollback_retention_days` de 1 a 90. Nacimiento seguro:
sin autoactualización por defecto, comprobación diaria
a las 04:00, aviso de disponible apagado, ventana de
10 minutos y plazo de 7 días. La semanal es el lunes a
la misma hora, decisión 12 del plan: no hay ajuste de
día que guardar.

El estado nace con `schema_version` y sin servicios:
la estructura por servicio llega con quien la escribe,
no se inventa un esquema vacío con campos que nadie
llena. Su guardado ya es real y medible: serializado,
atómico, con huella y conflicto si cambió fuera.

## Guardado

Temporal en el mismo directorio, permisos `0600`,
`fsync`, renombrado y `fsync` del directorio; el
directorio se crea `0700` solo si su padre ya existe,
para no crear una casa entera dentro del contenedor
cuando falta el montaje: si el padre no existe o no se
puede escribir, degradado de solo lectura con el
montaje exacto `Volume=%h/.config/podpot:...` o el de
estado. Clave desconocida se conserva al guardar y se
avisa por nombre. Valor inválido rechaza el guardado
entero con error por clave. Archivo corrupto al
arrancar: valores seguros, error enseñado y ningún
guardado lo sobrescribe sin copia previa con marca de
tiempo junto a él. Conflicto por huella: si el archivo
cambió fuera desde la lectura, guardar bloquea y hay
que recargar; no se pisa en silencio.

## Webhook mudado

La foto viva de ajustes decide la URL efectiva: valor
o apagado expreso en Ajustes manda y la variable queda
tapada y dicha; sin decir nada en Ajustes, la variable
manda como semilla heredada con su origen enseñado. El
primer guardado desde Ajustes escribe valor o apagado
expreso, así la variable deja de mandar desde
entonces. Guardar reconstruye el avisador sin
reiniciar; el fan-out siembra la foto de transiciones
cuando el webhook nace y la suelta cuando muere, sin
avisar del estado inicial y sin comparar cuando está
apagado. Cambiar la URL —ponerla, cambiarla o
apagarla— pide reautenticación reciente; guardar el
resto no. La URL viaja al panel solo para quien ya
puede ver Ajustes tras la cerradura; nunca al registro
de acciones, a errores ni al volcado de arranque, que
solo dice si el webhook efectivo está activado y de
qué origen sale.

## API

`GET /api/v1/settings` en lecturas y
`PUT /api/v1/settings` en mutaciones, tras el gate y
con la guarda CSRF de la casa. La lectura trae valores
efectivos, origen por clave —defecto, archivo o
variable heredada—, solo lectura degradada con motivo
y montaje, claves desconocidas, error de archivo
corrupto y estado de actualizaciones resumido sin
contenido. El guardado recibe el conjunto entero de
preferencias y la huella leída; contesta la vista
nueva. Errores por clave en el detalle de la envoltura,
código estable propio y sin repetir la URL que llegó.

## Huecos resueltos con criterio

- Nombres de clave y de la API en inglés, como el
  resto del cable; la página y la guía en español.
- Plazo de vuelta atrás acotado de 1 a 90 días: el
  plan fija el defecto y no el rango; sin cota, un
  plazo absurdo protegería imágenes para siempre.
- El directorio se crea solo si su padre existe: con
  el montaje puesto el padre es el montaje o HOME; sin
  montaje no se fabrica una casa efímera en el
  contenedor que finja persistir.
- La huella viaja en la vista y vuelve al guardar,
  como en el editor: dos pestañas no se pisan.
- El estado vacío no se escribe al arrancar: nace al
  primer guardado de estado, que en este PR solo
  ejercen las pruebas del módulo. Leerlo corrupto no
  tumba el arranque y se enseña en Ajustes.
- Sin botón de envío de prueba del webhook, como dice
  la decisión 4.

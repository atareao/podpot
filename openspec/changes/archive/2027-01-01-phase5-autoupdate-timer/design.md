# Design

## Decisiones del plan aplicadas

Las decisiones 3, 7, 8 y 16 del plan de fase 5:
montaje mínimo nuevo con degradado dicho, temporizador
gobernado por D-Bus con nombres fijos, hora con
drop-in propio y reset, y reautenticación reciente
para activar, parar, cambiar la hora y lanzar.

## Puerto acotado

El puerto vive en la capa systemd como métodos del
cliente con nombres fijos en el código: ningún
parámetro de unidad llega del cliente HTTP. Leer
devuelve, por unidad, existencia, `LoadState`,
`ActiveState`, `SubState`, `UnitFileState`,
`FragmentPath` y `DropInPaths`; el temporizador
añade `TimersCalendar`, próximo disparo y último
disparo, y el servicio su `ExecStart` si D-Bus lo da,
leído como valor genérico para no atarse a la firma
exacta de cada versión. Ausente no es error de
transporte: es un estado enseñable. Un fallo de bus
sí es error, y el modelo lo trata como degradado sin
inventar estado.

Gobernable es solo `enabled` o `disabled` con carga
`loaded` o `not-found` coherente; enmascarado,
estático, generado, enlazado, indirecto, alias,
transitorio o ausente degradan con remedio manual.
Activar: `EnableUnitFiles` persistente sin forzar,
recarga y arranque esperando el job. Parar: parada
esperando el job, `DisableUnitFiles` persistente y
recarga. Lanzar la inmediata: arranque del servicio
esperando su job con plazo largo, como trabajo con
clave de exclusión propia y de las tarjetas con
política activa, sin salida inventada.

La poda se lee del comando: si algún `ExecStart`
contiene `image prune` o `system prune`, se enseña
que poda; si el comando se leyó entero y no lo
contiene, se enseña que no poda; si no se pudo leer,
desconocido. Nunca se deduce de la distribución.

## Drop-in propio

Directorio resuelto al arrancar desde
`XDG_CONFIG_HOME` absoluto o
`~/.config/systemd/user/podman-auto-update.timer.d`,
sin variable nueva. El archivo propio es
`50-podpot.conf` con marca de cabecera, sección
`[Timer]`, `OnCalendar=` vacío y
`OnCalendar=*-*-* HH:MM:00` después. Hora válida:
`HH:MM` de 00:00 a 23:59, sin segundos ni zona: la
zona es la del sistema, como el calendario de
paquete.

Antes de escribir se leen los drop-ins que systemd
declara y los del directorio propio: cualquier
drop-in que no sea el propio bloquea, y el propio
solo se toca si su contenido casa exactamente con el
formato que podpot escribe; tocado a mano bloquea.
La huella del propio viaja en la vista y vuelve al
guardar; si cambió, conflicto sin escribir. Copia
previa junto al archivo con marca de tiempo antes de
sustituir o borrar, escritura atómica con el mismo
mecanismo de Ajustes, recarga, reinicio del
temporizador si estaba activo y verificación:
calendario declarado con una sola entrada diaria a
la hora pedida y próximo disparo presente si está
activo. Si la verificación falla, se dice y no se
finge hecho; el drop-in queda enseñado para
resolverlo a mano o quitarlo.

Sin directorio alcanzable o escribible, la hora se
enseña en solo lectura con el montaje exacto
`Volume=%h/.config/systemd/user/podman-auto-update.timer.d:%h/.config/systemd/user/podman-auto-update.timer.d`
y no se crea una casa efímera en el contenedor: el
directorio se crea solo si su padre existe, como en
Ajustes. Quitar la hora propia exige el mismo
formato exacto y huella, copia previa, recarga,
reinicio si estaba activo y verificación de que el
calendario ya no es el propio.

## API y página

Lectura en `GET /api/v1/auto-update/timer` tras el
gate: temporizador, servicio, calendario, políticas
activas del modelo, horario propio con huella y
bloqueos, poda leída o desconocida y la comprobación
en seco dicha como pendiente del PR 4. Mutaciones
tras CSRF y con reautenticación reciente en las
cuatro: `POST .../timer/enable`, `POST .../timer/disable`,
`POST .../timer/run` —202 con el trabajo—,
`POST .../timer/schedule` y
`POST .../timer/schedule/remove`. Cuerpos cerrados:
ningún nombre de unidad del cliente tiene dónde
entrar.

La página diferida `/actualizaciones` se enlaza desde
la principal. Enseña estado, calendario, próxima y
último disparo, fragmento y drop-ins, políticas
activas y su aviso si el temporizador no corre,
degradados con remedio, hora propia con selector y
confirmaciones que dicen qué se programa, qué se
para, la poda y que la inmediata es pedirle a Podman
lo suyo con su vuelta atrás nativa. El resultado del
trabajo se sigue por el canal de trabajos existente.
Sin botón de comprobación en seco: se dice que llega
con el motor del PR 4.

## Aviso real en el modelo

Construir la instantánea pide también el resumen del
temporizador al puerto, en paralelo con las demás
capas. Política declarada activa con temporizador
activo no avisa; parado avisa de que la etiqueta no
se aplicará sola; ausente, degradado o bus caído
avisa de que no se sabe o no existe, con la salida de
la página de actualizaciones. El texto del PR 2 de
que aún no se gobierna desaparece de modelo, API de
política, guía y specs.

## Huecos resueltos con criterio

- Rutas y campos en inglés como el resto del cable;
  página y guía en español.
- La inmediata es trabajo y no llamada síncrona:
  puede descargar y reiniciar media casa y el canal
  de trabajos ya sabe contarlo.
- Activar y parar no son trabajos: son operaciones
  acotadas del gestor y su resultado viaja en la
  respuesta con la vista rehecha.
- El plazo de la inmediata es largo, como Build y
  Update: 60 minutos esperando el job; si vence, el
  trabajo lo dice y el servicio puede seguir en
  systemd.
- La copia previa del drop-in vive junto a él con
  sufijo de marca de tiempo y no se lista como
  drop-in porque no termina en `.conf`.
- Verificar tras quitar compara contra el calendario
  de paquete leído antes: si systemd sigue declarando
  solo la hora propia, no se dice hecho.

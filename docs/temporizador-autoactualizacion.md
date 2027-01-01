# Temporizador de autoactualización gobernado

Estado: hecho en el PR 3 de la fase 5, con la
comprobación manual sin descargar y la en seco hechas
en el PR 4 y actualizar desde la lista con comprobación
periódica en el PR 5, la vuelta atrás manual en el PR 6
—el temporizador nativo no obedece su bloqueo, dicho en
la ficha y en el plan— y la automática en el PR 7, con
la fase 5 cerrada en `development` al fusionar su
cierre. La puerta de release sigue
abierta sin excepción: nada de esto autoriza fusionar
a `main` ni publicar release hasta probar el ejemplo
en la máquina de Lorenzo —temporizador contra su
systemd real incluido—, medir la ligereza real allí y
obtener su aprobación expresa.

podpot gobierna el temporizador nativo de Podman sin
reinventarlo. La página *Actualizaciones* enseña el
estado de `podman-auto-update.timer` y de su servicio
tal y como los declara el gestor de usuario de
systemd: existencia, estado de archivo, activo y
subestado, calendario, próxima y último disparo,
fragmento y drop-ins. Los nombres son fijos en el
código: ningún cliente puede nombrar otra unidad por
esta vía y no pasa por la guarda de Quadlets, porque
esta unidad no es una Quadlet.

## Activar y parar

Activar es habilitar persistentemente y arrancar el
temporizador; parar es pararlo y deshabilitarlo. Las
dos piden reautenticación reciente y confirmación que
dice qué se programa: Podman actualizará solo los
contenedores con política activa y reiniciará los que
cambien de imagen. Una política activa con el
temporizador parado, ausente o degradado se avisa en
la tarjeta, en el servicio y en la página; con el
temporizador activo no se avisa de mentira.

Enmascarado, estático, generado, enlazado o ausente
se enseña degradado con el remedio manual exacto.
podpot no crea unidades de paquete ni desenmascara
nada: si tu distribución no trae el temporizador, lo
dice y el panel sigue funcionando.

## La hora, con drop-in propio

Cambiar la hora diaria escribe el drop-in propio
`~/.config/systemd/user/podman-auto-update.timer.d/50-podpot.conf`
con `OnCalendar=` vacío primero —el reset que borra
el calendario de paquete— y el nuevo valor diario
después. La escritura es atómica, con copia previa y
huella; después hay recarga de systemd, reinicio del
temporizador si estaba activo y verificación de que
systemd declara el calendario nuevo y un próximo
disparo antes de decir hecho. Si la verificación no
casa, se dice y no se finge hecho.

Drop-ins ajenos o el propio tocado a mano bloquean
dicho, con la lista enseñada: la salida es editar la
hora a mano en esos drop-ins o retirar el ajeno y
volver. Quitar la hora propia borra solo ese drop-in,
con su copia previa, y vuelve al horario de paquete.
La verdad del horario es systemd; *Ajustes* no guarda
una segunda hora.

Sin el montaje del directorio de drop-ins la hora se
enseña en solo lectura con el montaje exacto:

`Volume=%h/.config/systemd/user/podman-auto-update.timer.d:%h/.config/systemd/user/podman-auto-update.timer.d`

Crea el directorio en el anfitrión antes de arrancar
si no existe. Activar, parar y lanzar la inmediata
van por D-Bus y no necesitan ese montaje. No se
adelanta HOME completo: es un montaje mínimo más,
como los de ajustes y estado.

## La inmediata

*Actualizar ahora* arranca el servicio nativo como
trabajo esperando su job: es pedirle a Podman lo
suyo, con su vuelta atrás nativa. El detalle por
contenedor sale del modelo, el journal y la siguiente
foto, no de una salida que D-Bus no da. Si el servicio
de tu distribución incluye poda de imágenes tras
actualizar y se puede leer de su comando, la
confirmación lo enseña antes de lanzar; si el
comando se leyó entero y no poda, también se dice; si
no se puede leer, se dice desconocido. Nunca se
deduce de la distribución.

La comprobación en seco vive en la página con el
motor del PR 4, acotada a políticas efectivas; ver
[`docs/comprobacion-actualizaciones.md`](comprobacion-actualizaciones.md).
Ni el temporizador ni la en seco actualizan
seleccionados, comprueban periódicamente o vuelven
atrás por su cuenta: eso sigue en su PR.

## Registro

Activar, parar, cambiar o quitar la hora y lanzar la
inmediata quedan en últimas acciones con etiquetas en
llano, actor, objetivo y resultado, sin contenido de
archivos ni secretos. La hora nueva sí se registra:
es el dato que el cambio declara.

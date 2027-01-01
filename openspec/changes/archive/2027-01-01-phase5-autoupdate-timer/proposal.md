# Proposal

## Why

La política `AutoUpdate=` ya se gobierna por servicio
y tarjeta, pero quien la aplica es el temporizador
nativo `podman-auto-update.timer`, invisible desde el
panel: el aviso de hoy dice que aún no se gobierna.
Este PR 3 de la fase 5 lo gobierna sin reinventarlo:
ver su estado y su calendario, activarlo o pararlo,
cambiar su hora con un drop-in propio y lanzar la
actualización inmediata como trabajo. La comprobación
en seco llega con el motor del PR 4 y la página lo
dice, sin botón muerto. No comprueba digests, no
actualiza seleccionados y no vuelve atrás.

## What Changes

- Puerto systemd acotado a los dos nombres fijos
  `podman-auto-update.timer` y
  `podman-auto-update.service` del gestor de usuario,
  con su doble: existencia, estado de archivo, activo
  y subestado, calendario, próxima y último disparo,
  fragmento y drop-ins, y el comando del servicio si
  D-Bus lo da. Sin unidades arbitrarias del cliente y
  sin pasar por la guarda de Quadlets.
- Activar es habilitar persistentemente y arrancar;
  parar es parar y deshabilitar. Enmascarado,
  estático, generado, enlazado o ausente se enseña
  degradado con el remedio manual exacto; podpot no
  crea unidades de paquete ni desenmascara nada.
- Hora diaria con drop-in propio
  `50-podpot.conf`: `OnCalendar=` vacío primero y el
  nuevo valor después, escritura atómica con copia y
  huella, recarga, reinicio si estaba activo y
  verificación de calendario y próximo disparo antes
  de decir hecho. Drop-ins ajenos o propio tocado a
  mano bloquean dicho con la lista enseñada; quitar
  la hora propia borra solo ese drop-in. Sin montaje
  del directorio, hora en solo lectura con el montaje
  exacto. La verdad del horario es systemd; Ajustes
  no guarda una segunda hora.
- Página diferida de actualizaciones con estado del
  temporizador, políticas activas sin temporizador
  avisadas, activar o parar con reautenticación
  reciente y confirmación que dice qué se programa.
  La inmediata arranca el servicio nativo como
  trabajo esperando su job; el detalle por contenedor
  sale del modelo, el journal y la siguiente foto. Si
  el servicio incluye poda de imágenes y se puede
  leer, se enseña antes de confirmar; si no, se dice
  desconocido.
- El aviso de temporizador no gobernado del PR 2 se
  convierte en aviso real en el modelo: política
  activa con temporizador parado, ausente o degradado
  se dice; con temporizador activo no se avisa.
- Ejemplo con montaje mínimo del directorio de
  drop-ins, guía del temporizador gobernado y
  registro de cambios y lanzamientos en llano.

## Capabilities

### Modified Capabilities

- `actualizaciones`: temporizador nativo gobernado,
  hora con drop-in propio e inmediata como trabajo.
- `systemd-dbus`: puerto acotado a los dos nombres
  fijos, separado de la guarda de Quadlets.
- `modelo`: aviso real de política activa sin
  temporizador.
- `api-shell`: rutas del temporizador con sus
  guardas y reautenticación.
- `ui`: página diferida de actualizaciones.
- `registros`: cambios y lanzamientos del
  temporizador en el registro.
- `deploy`: montaje mínimo del directorio de
  drop-ins en el ejemplo.

## Impact

Backend: tipos y puerto del temporizador en la capa
systemd con cliente D-Bus y doble, módulo de drop-in
con copia y huella, API nueva y aviso real en el
modelo. Frontend: tipos y API del temporizador,
página diferida enlazada desde la principal y
etiquetas en últimas acciones. Sin dependencias
nuevas y sin tocar workflows. La puerta de release
sigue abierta: temporizador y drop-in contra el
systemd real de Lorenzo entran en ella.

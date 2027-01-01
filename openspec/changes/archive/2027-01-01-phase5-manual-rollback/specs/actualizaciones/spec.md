# actualizaciones Specification

## ADDED Requirements

### Requirement: Vuelta atrás manual con plan exacto
Volver atrás SHALL pedir primero un plan desde la ficha del servicio con todos los servicios que comparten la referencia efectiva, avisos y bloqueos, y ejecutar solo la lista confirmada re-resolviendo antes de reetiquetar: si la membresía compartida cambió, SHALL bloquearse sin reetiquetar nada. Ejecutar SHALL reetiquetar la imagen anterior anotada con la referencia efectiva declarada por la API de Podman sin editar el Quadlet, anotar la actualización como revertida con el bloqueo de la candidata durante el plazo de Ajustes y reiniciar solo lo que corría con resultado por servicio. Lo parado SHALL quedar pendiente de arranque sin levantarse. Si reetiquetar falla, NO SHALL anotarse revertido ni reiniciarse nada; si un reinicio falla, la marca SHALL quedar y el parcial SHALL decirse. Referencia fijada por digest, anterior ausente de disco, plazo caducado, estado ilegible o no escribible SHALL bloquear dicho.

#### Scenario: Compartida que no entra
- **WHEN** un servicio que comparte la referencia no tiene imagen anterior anotada
- **THEN** el plan SHALL listar a todos y bloquear entero sin reetiquetar

#### Scenario: Parado pendiente de arranque
- **WHEN** el servicio revertido estaba parado
- **THEN** SHALL reetiquetarse sin levantarlo y decirse pendiente de arranque

### Requirement: Candidata bloqueada y confirmación expresa
La candidata de una actualización revertida SHALL quedar bloqueada durante el plazo: la comprobación NO SHALL marcarla disponible ni avisar por webhook, la actualización global SHALL excluirla o bloquearla dicha con la candidata nombrada, y el Update manual de tarjeta y la descarga de ficha `.image` SHALL avisar del bloqueo y exigir confirmación expresa exacta de los servicios revertidos en el plan confirmado, bloqueando sin descargar si falta. El temporizador nativo NO obedece el bloqueo y la ficha y el plan SHALL decirlo con la salida de quitar la política o parar el temporizador cuando la política efectiva siga activa.

#### Scenario: Update manual sin confirmación
- **WHEN** se confirma un Update de tarjeta con un servicio revertido sin reconocerlo expresamente
- **THEN** SHALL bloquearse sin descargar nombrando la candidata

### Requirement: Descarte de la vuelta atrás
Descartar SHALL pedir plan exacto con los mismos compartidos y, al ejecutar, reetiquetar la candidata como declarada si sigue en disco sin reiniciar nada, limpiar anterior, candidata, marca revertida y bloqueo y liberar la protección en limpieza. Si la candidata ya no está, SHALL decirse y descartarse igual; si reetiquetarla falla, NO SHALL descartarse nada. Caducar el plazo SHALL liberar la protección igual y la vuelta SHALL dejar de ofrecerse.

#### Scenario: Descarte con candidata en disco
- **WHEN** se descarta una vuelta atrás con la candidata en disco
- **THEN** SHALL reetiquetarse como declarada sin reiniciar y la anterior SHALL dejar de protegerse en limpieza

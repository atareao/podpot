# actualizaciones Specification

## ADDED Requirements

### Requirement: Observación tras actualizar
Cuando una actualización lanzada por podpot reinicie un servicio que corría con imagen nueva, podpot SHALL abrir una observación persistida con la ventana de Ajustes —10 minutos por defecto, entre 1 y 60— desde el arranque del contenedor nuevo, y el resumen del trabajo SHALL decir la observación abierta en vez de un éxito cerrado. Descargar sin aplicar y lo parado NO SHALL abrir ventana. Cambiar la ventana en Ajustes NO SHALL reescribir observaciones abiertas.

#### Scenario: Actualizado y en observación
- **WHEN** Update reinicia un servicio con imagen nueva
- **THEN** el resumen SHALL decirlo en observación hasta el fin de la ventana

### Requirement: Señales exactas de fallo
Dentro de la ventana, podpot SHALL volver atrás si la unidad pasa a fallida, si el contador de reinicios del contenedor crece dos o más desde la base al armar, o si el healthcheck pasa a *unhealthy* tras su periodo de arranque declarado. Un servicio lento sin healthcheck y sin notificación de listo NO SHALL declararse roto por tardar: sin señal no hay vuelta y activo al cerrar la ventana es éxito.

#### Scenario: Lento sin señal
- **WHEN** un servicio actualizado sigue activo sin healthcheck al cerrar la ventana
- **THEN** la observación SHALL cerrarse sin vuelta atrás

### Requirement: Vigilancia acotada y cancelación manual
La vigilancia SHALL alimentarse de avisos del vigilante systemd y lecturas de inspección solo de los servicios en ventana, y SHALL apagarse al cerrar la última: fuera de ventana NO SHALL sondear el modelo ni contenedores. Parar o reiniciar a mano durante la ventana SHALL cancelar la observación, dicho en la ficha y en el registro.

#### Scenario: Parada manual en ventana
- **WHEN** una persona para el servicio observado desde el panel
- **THEN** la observación SHALL quedar cancelada dicha y no SHALL volver atrás

### Requirement: Vuelta automática sin duplicar
Al detectar la señal, podpot SHALL ejecutar la vuelta del PR 6 como trabajo sin persona —reetiquetar la anterior, reiniciar lo que corría, marca de revertida y bloqueo de la candidata durante el plazo— con actor podpot y sin duplicar si la vuelta manual o el descarte llegaron antes. Compartida que no entra SHALL bloquear entera dicha en vez de reetiquetar a medias.

#### Scenario: Manual antes que automática
- **WHEN** la vuelta manual ya revirtió el servicio observado
- **THEN** la automática NO SHALL reetiquetar ni reiniciar otra vez

### Requirement: Nativo solo con anterior conocida
Una actualización del temporizador nativo SHALL observarse solo en lo observable y si podpot conocía la imagen anterior anotada vigente; sin anterior guardada NO SHALL inventarse ninguna ni armarse observación. Con podpot caído durante la ventana, al volver la observación vencida SHALL cerrarse dicha sin fingir control sobre lo no visto.

#### Scenario: Nativo sin anterior
- **WHEN** el temporizador actualiza un servicio sin anterior anotada
- **THEN** podpot NO SHALL armar observación y la ficha SHALL seguir diciendo que no hay anterior guardada

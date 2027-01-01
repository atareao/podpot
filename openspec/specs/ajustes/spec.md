# ajustes Specification

## Purpose
Preferencias de funcionamiento persistentes en HOME y estado de actualizaciones sin base de datos.

## Requirements

### Requirement: Ajustes persistentes en HOME
Las preferencias de funcionamiento SHALL vivir en `~/.config/podpot/settings.toml`, respetando `XDG_CONFIG_HOME` absoluto e ignorando el relativo diciéndolo, con versión de esquema, guardado atómico, directorio `0700` y archivo `0600`. Se SHALL aplicar sin reiniciar podpot. Arranque y cerradura NO SHALL tocarse desde Ajustes.

#### Scenario: Guardar y reiniciar
- **WHEN** se guarda una preferencia y podpot reinicia con el montaje puesto
- **THEN** el valor SHALL seguir vigente y su origen SHALL decir archivo

#### Scenario: Clave desconocida
- **WHEN** el archivo lleva una clave que podpot no conoce y se guarda desde el panel
- **THEN** la clave SHALL conservarse y SHALL avisarse por nombre

#### Scenario: Archivo corrupto
- **WHEN** el archivo no parsea o un valor es inválido al arrancar
- **THEN** SHALL mandarse con valores seguros, el error SHALL enseñarse y ningún guardado SHALL sobrescribirlo sin copia previa

#### Scenario: Sin montaje
- **WHEN** el directorio de ajustes no es alcanzable o no se puede escribir
- **THEN** Ajustes SHALL enseñarse en solo lectura con el montaje exacto que falta, sin fingir persistencia

### Requirement: Estado de actualizaciones separado
El estado de actualizaciones SHALL vivir en `~/.local/state/podpot/update-state.toml`, respetando `XDG_STATE_HOME` absoluto, con el mismo guardado atómico y conflicto por huella si cambió fuera. NO SHALL reintroducirse base de datos.

#### Scenario: Estado vacío real
- **WHEN** aún no hay comprobaciones ni vueltas atrás
- **THEN** el estado SHALL existir como esquema versionado vacío y su lectura corrupta NO SHALL tumbar el arranque

### Requirement: Política por defecto que manda
La política por defecto de Ajustes SHALL aplicarse a los servicios nuevos al crear y SHALL poder aplicarse a los existentes solo por botón aparte con lista exacta y confirmación. Guardar el defecto NO SHALL reescribir ningún Quadlet existente.

#### Scenario: Guardar el defecto no toca existentes
- **WHEN** se cambia la política por defecto en Ajustes
- **THEN** ningún Quadlet existente SHALL cambiar hasta pulsar aplicar a existentes

### Requirement: Última comprobación en el estado
El estado persistente SHALL anotar la última comprobación —hora, origen y resumen— y el resultado por servicio con imagen declarada, estado, motivo y digest o identificador conocido, conservando claves desconocidas. Sin montaje o con conflicto, la comprobación SHALL funcionar diciendo que no pudo anotar, sin fingir marca persistente. Ninguna credencial SHALL entrar en el estado.

#### Scenario: Sin montaje de estado
- **WHEN** se comprueba sin directorio de estado escribible
- **THEN** la lista SHALL enseñarse y SHALL decirse que no se pudo anotar con el montaje exacto

### Requirement: Anterior y candidata anotadas antes de actualizar
Antes de descargar o reiniciar, cada servicio actualizado por podpot SHALL anotar en el estado persistente imagen declarada, identificador y digest de la imagen anterior, digests de repositorio conocidos, candidata conocida, hora y origen; al terminar SHALL completarse la candidata con el identificador resuelto. Sin anotación posible NO SHALL descargarse nada y SHALL decirse el montaje que falta. Comprobar SHALL conservar anterior, candidata, marca de revertida, bloqueo y digest avisado. La anotación SHALL enseñarse como imagen anterior guardada, sin botón de vuelta atrás en este paso.

#### Scenario: Sin montaje de estado
- **WHEN** se actualiza sin directorio de estado escribible
- **THEN** NO SHALL descargarse nada y SHALL decirse el montaje exacto que falta

### Requirement: Revertida y caducidad en el estado
El estado de actualizaciones SHALL guardar la marca revertida con su hora y el bloqueo de la candidata puesto al revertir según el plazo de Ajustes. La protección en limpieza SHALL durar hasta ese bloqueo si está revertida y hasta la actualización anotada más el plazo vigente si no; cambiar el plazo SHALL mover lo no revertido y NO SHALL reescribir bloqueos ya puestos. Descartar SHALL limpiar anterior, candidata, revertida y bloqueo conservando el digest avisado y las claves desconocidas.

#### Scenario: Plazo cambiado tras revertir
- **WHEN** se cambia el plazo con una actualización ya revertida
- **THEN** su bloqueo puesto SHALL seguir mandando y lo no revertido SHALL moverse con el plazo nuevo

### Requirement: Ventana y observación en el estado
La ventana de vuelta atrás de Ajustes SHALL mandar al armar cada observación, entre 1 y 60 minutos con 10 por defecto, sin reescribir las abiertas al cambiarla. El estado de actualizaciones SHALL guardar por servicio la observación —estado, inicio, fin, señal, origen y base de reinicios— conservando claves desconocidas y el digest avisado, y SHALL sobrevivir a reiniciar podpot dentro de la ventana.

#### Scenario: Reinicio en ventana
- **WHEN** podpot reinicia con una observación abierta sin vencer
- **THEN** la vigilancia SHALL retomarla hasta su fin anotado

### Requirement: Idioma en Ajustes

La preferencia `language` SHALL vivir en
`settings.toml` con valores `auto`, `es` y `en`,
origen enseñado como el resto y degradado de solo
lectura dicho sin fingir persistencia. Guardarla SHALL
aplicarla sin reiniciar y NO SHALL tocar arranque ni
cerradura.

# Design

## Decisiones del plan aplicadas

Las decisiones 2, 4, 11, 12 y 16 del plan de fase 5: estado persistente separado con anterior, candidata, revertida y observación; webhook con Ajustes mandando y payload de claves exactas; actualizar todo es todo lo disponible del plan confirmado con la propia solo expresa; planificador que duerme, recupera sin ráfaga y coordina con el nativo; reautenticación solo para la propia en marcha y registro con actor `podpot` en la periódica.

## Actualización global

Rutas nuevas en mutaciones: `POST /api/v1/auto-update/update/plan` y `POST /api/v1/auto-update/update`. El cuerpo del plan lleva `mode` —`selected` o `all_available`— y `services` pedidos; el de ejecución lleva además las listas confirmadas `confirmed_services`, `confirmed_sources` y `confirmed_excluded`. Re-resolver con el mismo modo y pedidos y comparar las tres listas: si difieren, `update_plan_changed` sin descargar nada. Campos en inglés como el resto del cable; página y guía en español.

Disponible vigente es la marca del modelo: resultado anotado disponible con la misma imagen declarada y digest del contenedor sin cambiar. En modo todo entran solo esos, menos la propia —excluida dicha como *propia no arrastrada*— y menos revertidos con bloqueo vigente, no comprobables y bloqueados por `AuthFile=`, excluidos o bloqueados dichos. En modo seleccionados entra lo pedido aunque no conste disponible —actualizar a mano sigue valiendo—, pero revertido con bloqueo, no comprobable anotado y `AuthFile=` en vía de registro bloquean ese servicio dicho sin detener al resto, y un servicio desconocido o repetido bloquea el plan entero dicho. La propia seleccionada expresamente entra con aviso de corte y reautenticación si corre; parada se descarga sin levantarla y sin reautenticación.

El motor es el de Update generalizado: fuentes deduplicadas entre tarjetas, una descarga o build por fuente en secuencia, fallo atribuido a sus servicios sin detener el resto, reinicio solo de lo que corría y cambió de identificador, parada que se queda parada y resumen por servicio —sin cambio, actualizado y reiniciado, descargado sin reiniciar por parado, fallido—. En observación y revertido no se venden en este PR: son códigos de los PR 6 y 7 y el resumen no los finge. Claves de exclusión: `card:<id>` de todas las tarjetas tocadas y `entity:<fuente>` de cada `.image` o `.build`. Trabajo `update` con objetivo `selection` o `all-available`, salida mezclada en los flujos de las tarjetas afectadas y registro por servicio.

## Anotación anterior y candidata, y limpieza adelantada

Antes de ejecutar la primera fuente, cada servicio no bloqueado anota en `update-state.toml`: imagen declarada, identificador y digest de la imagen anterior —la del contenedor si corre, la resuelta si está parado—, digests de repositorio conocidos de esa imagen, candidata conocida al planificar —digest remoto anotado o identificador resuelto— y hora y origen de la actualización. Al terminar, la candidata se completa con el identificador resuelto tras descargar. Si la anotación previa no se puede guardar, no se descarga nada: actualizar sin anterior anotada rompería la vuelta atrás futura, y se dice con el montaje que falta. Esto vale también para Update de tarjeta y para la ficha de `.image`, que anota sus servicios afectados sin reiniciarlos.

La anotación se enseña en la lista como *imagen anterior guardada*, sin botón de vuelta atrás. La protección en limpieza se adelanta a este PR porque el cálculo ya es un conjunto protegido por identificador: anterior y candidata entran en él por identificador y por digest de repositorio, y estado ilegible bloquea las categorías de imágenes como capa degradada dicha, sin bloquear contenedores, redes ni volúmenes. El PR 6 añade botón, descarte y plazo sobre esta protección ya hecha.

La comprobación conserva anterior, candidata, revertida, bloqueo y digest avisado al sustituir el resultado de un servicio: comprobar no borra la vuelta atrás futura. Escrituras del estado serializadas con mutación bajo el mismo candado que comprueba huella y escribe, para que anotar, comprobar y avisar no se pisen claves.

## Planificador periódico

Una sola tarea lanzada al arrancar el binario —no al componer el estado, para que las pruebas no programen nada— que duerme hasta la próxima hora debida y despierta si cambian Ajustes, si se anota una comprobación o al apagarse el proceso. Sin sondeo corto. Frecuencias: apagada, cada hora y cada 6 horas desde la última comprobación persistida, diaria a la hora elegida —04:00 por defecto— y semanal el lunes a la misma hora, en la zona horaria del sistema. Sin última comprobación, la primera es la próxima hora futura: nacer no dispara una recuperación inventada. Con última y hora debida vencida —podpot estuvo caído—, una sola de recuperación tras espera corta con dispersión determinista por proceso, no una ráfaga por periodo perdido; al anotarse, la siguiente sale de esa hora.

Zona horaria sin caja nueva: se lee `TZ` si nombra una zona del sistema o `/etc/localtime` como archivo TZif, con cálculo civil propio. Hora inexistente por cambio de hora: se ejecuta en la primera hora válida siguiente, el instante del salto. Hora repetida: en su segunda aparición, para no duplicar. Si no se puede leer zona alguna, UTC dicho en la guía y en el estado de la periódica.

Coordinación: al ejecutar la periódica se lee el temporizador nativo; si está activo y su próximo disparo cae en la misma noche que la hora debida —misma ventana de 18:00 a 12:00 local—, los servicios con política efectiva `registry` o `local` se excluyen de esa comprobación y quedan anotados como omitidos por temporizador nativo en la última comprobación y en la página; los sin política se comprueban igual. La manual nunca se excluye y la en seco sigue siendo solo efectivas. La periódica es el mismo trabajo `update-check` con origen `periodic`, actor `podpot` y una línea de resumen en el registro, sin una por servicio al día.

## Webhook de disponible

Tras anotar una comprobación manual o periódica —nunca la en seco, que no tiene efectos—, cada servicio disponible cuyo digest no sea el último avisado avisa una vez si `webhook_update_available` está activo y hay URL efectiva. Payload de claves exactas: `event` con `update_available`, `card_id`, `card_name`, `service`, `unit`, `declared_image`, `remote_digest` y `timestamp_ms`; sin logs, contenido, secretos ni URL, con el mismo plazo y un reintento. El digest avisado se anota solo si la entrega tuvo éxito, para no perder el aviso si el receptor estaba caído; si no se pudo anotar la comprobación, no se avisa, porque no habría forma de no repetirlo. Disponible local sin digest remoto avisa por su identificador resuelto como digest de la candidata.

## Página

La lista gana casilla por servicio disponible o bloqueado dicho, botones *Actualizar seleccionados* y *Actualizar todo lo disponible*, confirmación con la lista exacta del plan —servicios, fuentes compartidas, excluidos con motivo, propia con aviso de corte si entra— y resumen final del trabajo por servicio. Estado de la periódica junto a la comprobación: frecuencia y hora de Ajustes, última con origen, próxima calculada y omitidas por temporizador de la última. Ajustes manda sin reiniciar: guardar despierta el planificador. Sin botón de vuelta atrás.

## Huecos resueltos con criterio

- Rutas y campos en inglés; página y guía en español.
- Seleccionado no disponible entra; todo disponible solo marca vigente. Actualizar a mano un servicio al día sigue siendo decisión de la persona, y el resumen dirá sin cambio.
- Sin anotación previa no hay descarga: la anterior es la promesa del PR 6 y no se rompe por un montaje ausente.
- Protección en limpieza adelantada a este PR, con estado ilegible bloqueando solo imágenes.
- Noche definida como ventana local de 18:00 a 12:00 para coordinar con el nativo, determinista y testeable.
- Hora repetida en su segunda aparición; inexistente en el instante del salto.
- Webhook solo tras anotar y con digest avisado guardado tras entregar; en seco no avisa.
- Sin caja de zona horaria: TZif del sistema y cálculo civil propio, con UTC dicho si no hay zona legible.

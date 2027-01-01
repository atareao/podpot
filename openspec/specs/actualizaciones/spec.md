# actualizaciones Specification

## Purpose
Política de autoactualización nativa de Podman gobernada desde el panel, sin reinventarla.

## Requirements

### Requirement: Política visible declarada y efectiva
Cada servicio SHALL enseñar su política declarada normalizada —sin autoactualización, `registry`, `local` o valor no soportado enseñado sin tocarlo— y la efectiva desde la etiqueta `io.containers.autoupdate` del contenedor, leyendo el alias histórico `image` como `registry`. Sin contenedor, la efectiva SHALL decirse desconocida. Si difieren, SHALL marcarse política declarada pendiente de aplicar. Una tarjeta con políticas mezcladas SHALL enseñarse mezclada con el detalle por servicio.

#### Scenario: Declarada sin aplicar
- **WHEN** el Quadlet declara `AutoUpdate=registry` y el contenedor vivo no lleva la etiqueta
- **THEN** la ficha SHALL enseñar declarada `registry`, efectiva sin política y marca pendiente hasta recrearlo

#### Scenario: Tarjeta mezclada
- **WHEN** una tarjeta mezcla servicios con y sin política
- **THEN** SHALL decirse mezclada y NO SHALL resumirse a una sola política

### Requirement: Interruptor de política con plan exacto
Cambiar la política por servicio o tarjeta SHALL pedir primero un plan con la lista exacta de archivos y huellas, y ejecutar solo la lista confirmada reescribiendo solo la línea `AutoUpdate=` dentro de `[Container]`, validando el conjunto con el generador, con copias previas de todos, una recarga y ningún reinicio ni descarga. Membresía o huella cambiadas SHALL bloquear sin escribir.

#### Scenario: Activar en una tarjeta
- **WHEN** se confirma activar `registry` en una tarjeta
- **THEN** cada Quadlet SHALL llevar `AutoUpdate=registry` validado y recargado, y ningún contenedor SHALL reiniciarse

#### Scenario: Plan cambiado
- **WHEN** un archivo cambia en disco entre el plan y la ejecución
- **THEN** NO SHALL escribirse ninguno y SHALL decirse qué cambió

### Requirement: Bloqueos de política con motivo y salida
`registry` SHALL bloquearse con motivo y salida si la referencia no está totalmente cualificada, va fijada por digest, es local o se resuelve por `.image` o `.build`. Clave duplicada, sección ambigua y archivo inválido SHALL bloquear dicho. `local` sobre fuente de registro sin paso local SHALL avisar sin bloquear.

#### Scenario: Nombre corto con registry
- **WHEN** un servicio declara imagen sin cualificar y se pide `registry`
- **THEN** el plan SHALL bloquear ese servicio diciendo que Podman no lo autoactualizaría y cuál es la salida

### Requirement: Defecto al crear y aplicar a existentes
La plantilla de creación de servicio SHALL aplicar la política por defecto de Ajustes y enseñarla antes de guardar. Aplicar el defecto a los existentes SHALL ser botón aparte con lista exacta de Quadlets que cambiarían, exclusiones dichas, confirmación, reautenticación reciente y parcial por elemento. Cambiar el defecto NO SHALL reescribir nada existente en silencio.

#### Scenario: Crear con defecto registry
- **WHEN** el defecto es `registry` y se crea un servicio
- **THEN** la plantilla SHALL llevar `AutoUpdate=registry` y la página SHALL decirlo antes de guardar

#### Scenario: Aplicar con exclusiones
- **WHEN** se aplica el defecto y un servicio es la propia o no parsea
- **THEN** SHALL excluirse diciendo por qué y el resto SHALL aplicarse con resultado por elemento

### Requirement: Propia sin autoactualización desde el panel
Podpot NO SHALL activarse política a sí mismo desde el panel. Si su Quadlet la lleva declarada a mano, la tarjeta protegida SHALL enseñarla con aviso de corte, y quitarla desde el panel SHALL permitirse con reautenticación reciente.

#### Scenario: Propia con política a mano
- **WHEN** el Quadlet propio declara `AutoUpdate=registry`
- **THEN** SHALL enseñarse con aviso de corte y el interruptor NO SHALL ofrecer activarla


### Requirement: Temporizador nativo gobernado
La página de actualizaciones SHALL enseñar el estado de `podman-auto-update.timer` y `podman-auto-update.service` —existencia, estado de archivo, activo y subestado, calendario, próxima y último disparo, fragmento y drop-ins— y SHALL permitir activar el temporizador habilitándolo persistentemente y arrancándolo, o pararlo parándolo y deshabilitándolo, con reautenticación reciente y confirmación que dice qué se programa. Enmascarado, estático, generado, enlazado o ausente SHALL enseñarse degradado con el remedio manual exacto; podpot NO SHALL crear unidades de paquete ni desenmascarar nada.

#### Scenario: Activar el temporizador
- **WHEN** se confirma activar un temporizador deshabilitado y parado
- **THEN** SHALL quedar habilitado y activo y la vista SHALL enseñar su próxima ejecución

#### Scenario: Temporizador ausente
- **WHEN** la distribución no trae la unidad
- **THEN** la página SHALL decirlo con el remedio manual y el panel SHALL seguir funcionando

### Requirement: Hora con drop-in propio y reset
Cambiar la hora diaria SHALL escribir el drop-in propio `50-podpot.conf` con `OnCalendar=` vacío primero y el nuevo valor después, con copia previa, huella, escritura atómica, recarga, reinicio del temporizador si estaba activo y verificación de calendario y próximo disparo antes de decir hecho. Drop-ins ajenos o el propio tocado a mano SHALL bloquear dicho con la lista enseñada. Quitar la hora propia SHALL borrar solo ese drop-in y volver al horario de paquete. Sin montaje del directorio, la hora SHALL enseñarse en solo lectura con el montaje exacto. Ajustes NO SHALL guardar una segunda hora.

#### Scenario: Cambiar la hora
- **WHEN** se confirma la hora 04:30 sin drop-ins ajenos
- **THEN** el drop-in SHALL llevar el reset y `OnCalendar=*-*-* 04:30:00` y systemd SHALL declarar ese calendario

#### Scenario: Drop-in ajeno
- **WHEN** existe un drop-in que no es el propio
- **THEN** cambiar la hora SHALL bloquearse enseñando la lista y sin escribir nada

### Requirement: Actualización inmediata como trabajo
Lanzar la inmediata SHALL arrancar el servicio nativo como trabajo esperando su job, con reautenticación reciente y confirmación que dice que es pedirle a Podman lo suyo con su vuelta atrás nativa. Si el comando del servicio incluye poda de imágenes y se puede leer, SHALL enseñarse antes de confirmar; si no se puede leer, SHALL decirse desconocido. La comprobación en seco SHALL resolverse con el motor de comprobación sobre políticas efectivas.

#### Scenario: Inmediata con poda
- **WHEN** el comando del servicio incluye poda y se confirma lanzar
- **THEN** la confirmación SHALL haber dicho la poda y el trabajo SHALL esperar el job nativo

### Requirement: Comprobación sin descargar
Comprobar SHALL listar por servicio actualización disponible, al día o no comprobable con motivo y salida, sin descargar capas, sin ejecutar unidades `.image`, sin construir `.build` y sin reiniciar ni levantar nada. La vía de registro SHALL hablar la API v2 directa con cabeceras del manifiesto y caída a GET acotado, digest de cabecera o calculado y comparación contra los digests locales del mismo repositorio; si no casa de forma segura SHALL decirse no comprobable, nunca disponible inventado. Fuentes compartidas SHALL comprobarse una vez, con concurrencia y plazo acotados y errores clasificados por servicio.

#### Scenario: Registro público con digest nuevo
- **WHEN** el registro devuelve un digest distinto del local comparable
- **THEN** el servicio SHALL listarse disponible sin que se descargue nada

#### Scenario: Multi-arquitectura que no casa
- **WHEN** solo hay digest de plataforma o ningún digest local comparable
- **THEN** SHALL decirse no comprobable con el motivo, sin inventar disponible

### Requirement: Credencial de comprobación sin publicar
La credencial SHALL salir solo del `AuthFile=` declarado y alcanzable o del archivo de autenticación del usuario montado, usarse en memoria en el flujo de token y NO SHALL aparecer en registro, errores ni estado. Declarada no alcanzable SHALL ser no comprobable con el montaje exacto o la salida `.image`. Límite de ritmo, credencial rechazada, no encontrado y registro caído SHALL clasificarse con motivo y salida.

#### Scenario: AuthFile no alcanzable
- **WHEN** el servicio declara `AuthFile=` fuera de los montajes
- **THEN** SHALL listarse no comprobable diciendo el montaje que falta o declarar un `.image`

### Requirement: Comparación local sin ejecutar
Para `local`, `.image` y `.build` SHALL compararse la imagen local resuelta con la del contenedor sin descargar ni construir. `.image` SHALL además comprobarse contra su registro distinguiendo descargada sin aplicar de en el registro sin descargar. `.build` sin imagen local nueva SHALL decirse no comprobable sin construir. Servicio parado SHALL comprobarse contra su imagen declarada sin levantarlo.

#### Scenario: Build sin construir
- **WHEN** un `.build` no tiene imagen resultante nueva en disco
- **THEN** SHALL decirse no comprobable sin construir y Build SHALL seguir siendo la acción

### Requirement: En seco sobre políticas efectivas
La comprobación en seco del temporizador SHALL resolverse con el mismo motor acotado a servicios con política efectiva activa, sin invocar CLI de Podman y sin botón muerto. La manual SHALL cubrir todos los servicios y ninguna de las dos SHALL pedir reautenticación reciente.

#### Scenario: En seco con pendiente de aplicar
- **WHEN** un servicio declara política pero su contenedor aún no lleva la etiqueta
- **THEN** la en seco NO SHALL incluirlo, porque el temporizador aplica la etiqueta efectiva

### Requirement: Actualización global con plan exacto
Actualizar seleccionados o todo lo disponible SHALL pedir primero un plan con servicios, fuentes deduplicadas entre tarjetas y excluidos con motivo, y ejecutar solo las listas confirmadas re-resolviendo antes de descargar: si la membresía, las fuentes o los excluidos cambiaron, SHALL bloquearse sin descargar nada. Todo SHALL significar todo lo disponible vigente del plan confirmado, nunca todo servicio a ciegas. Fuentes compartidas SHALL ejecutarse una vez, el fallo de una SHALL atribuirse a sus servicios sin detener el resto, solo SHALL reiniciarse lo que corría y cambió de imagen, lo parado SHALL quedarse parado y el resumen SHALL decir por servicio sin cambio, actualizado y reiniciado, descargado sin reiniciar por parado o fallido.

#### Scenario: Selección entre tarjetas con fuente compartida
- **WHEN** dos servicios de tarjetas distintas comparten un `.image` y se seleccionan los dos
- **THEN** la fuente SHALL ejecutarse una vez y cada servicio SHALL llevar su resultado en el resumen

#### Scenario: Plan cambiado
- **WHEN** un servicio deja de estar disponible entre el plan de todo y la ejecución
- **THEN** NO SHALL descargarse nada y SHALL decirse que el plan cambió

### Requirement: Propia solo expresa y bloqueos dichos
La propia SHALL entrar en una actualización global solo seleccionada expresamente, con aviso de corte y reautenticación reciente si está en marcha, y NO SHALL ser arrastrada por un todo. Revertidos con bloqueo vigente, no comprobables y bloqueados por `AuthFile=` SHALL excluirse o bloquearse dichos en la lista previa sin detener al resto. Actualizar seleccionados sin la propia NO SHALL pedir reautenticación.

#### Scenario: Todo con la propia disponible
- **WHEN** la propia tiene actualización disponible y se pide actualizar todo
- **THEN** SHALL quedar excluida dicha como propia no arrastrada y el resto SHALL entrar en el plan

### Requirement: Comprobación periódica que duerme y coordina
La comprobación periódica SHALL programarse según Ajustes —apagada, cada hora, cada 6 horas, diaria a la hora elegida o semanal el lunes a la misma hora, en la zona horaria del sistema— con una sola tarea que duerme hasta la hora debida calculada desde la última comprobación persistida y despierta al cambiar Ajustes. Vencida con podpot caído SHALL recuperarse una sola vez tras espera corta con dispersión, sin ráfaga por periodo perdido. Hora inexistente por cambio de hora SHALL ejecutarse en la primera hora válida siguiente y hora repetida en su segunda aparición. Si el temporizador nativo está activo y su próximo disparo cae en la misma noche que la hora debida, los servicios con política efectiva SHALL excluirse de esa comprobación anotándose omitidos por temporizador nativo, y los sin política SHALL comprobarse igual. La manual NO SHALL excluirse nunca.

#### Scenario: Misma noche que el nativo
- **WHEN** la periódica vence a las 04:00 y el temporizador nativo dispara esa misma noche
- **THEN** los servicios con política efectiva SHALL anotarse omitidos por temporizador nativo y los demás SHALL comprobarse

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

### Requirement: Versión de podpot solo al pulsar

Comprobar si hay versión nueva de podpot SHALL ocurrir
solo al pulsar su botón: sin llamada al arrancar, sin
aviso automático, sin marca persistente y sin anotar el
resultado como actual al recargar. La propia SHALL
resolverse contra la foto del modelo; sin ninguna
protegida o con varias en conflicto NO SHALL adivinarse
ni llamarse a ningún registro. Con una sola, SHALL
preguntarse sin descargar capas al repositorio de su
imagen declarada —digest de `latest` y etiquetas para
nombrar la última versión semántica— sin credenciales
nuevas, y enseñarse versión actual del binario, digest
que corre o desconocido dicho, digest disponible y si
hay versión nueva. Sin digest que corre conocido NO
SHALL darse veredicto de al día o disponible. Errores
de registro SHALL clasificarse como en la comprobación
de servicios, sin reintentar solo. NO SHALL existir
botón de actualizar podpot ni autoactualización por
defecto.

#### Scenario: Hay versión nueva

- **WHEN** se pulsa el botón y el digest de `latest`
  difiere del que corre, con una etiqueta semántica
  mayor que la del binario
- **THEN** SHALL enseñarse la versión disponible, ambos
  digests y el procedimiento manual, sin descargar nada

#### Scenario: Sin pulsar no hay llamada

- **WHEN** nadie pulsa el botón
- **THEN** podpot NO SHALL preguntar a ningún registro
  por su propia versión

#### Scenario: Propia no resuelta

- **WHEN** no hay servicio protegido o hay varios en
  conflicto
- **THEN** el resultado SHALL ser no comprobable dicho,
  sin llamar a ningún registro

# actualizaciones Specification

## ADDED Requirements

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

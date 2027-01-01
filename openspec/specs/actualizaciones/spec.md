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
Lanzar la inmediata SHALL arrancar el servicio nativo como trabajo esperando su job, con reautenticación reciente y confirmación que dice que es pedirle a Podman lo suyo con su vuelta atrás nativa. Si el comando del servicio incluye poda de imágenes y se puede leer, SHALL enseñarse antes de confirmar; si no se puede leer, SHALL decirse desconocido. La comprobación en seco SHALL decirse pendiente del motor del PR 4, sin botón muerto.

#### Scenario: Inmediata con poda
- **WHEN** el comando del servicio incluye poda y se confirma lanzar
- **THEN** la confirmación SHALL haber dicho la poda y el trabajo SHALL esperar el job nativo

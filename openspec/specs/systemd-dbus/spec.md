# systemd-dbus Specification

## Purpose
El cliente D-Bus de podpot contra el manager de systemd del usuario: descubre las unidades quadlet, lee su estado y las controla.

## Requirements

### Requirement: Lectura de estado

La aplicación SHALL leer `ActiveState` y `SubState` de cada unidad para informar de su estado.

#### Scenario: Unidad activa

- **WHEN** una unidad quadlet está en ejecución
- **THEN** su estado reportado SHALL corresponder a activa/en ejecución

### Requirement: Control de unidades

La aplicación SHALL poder arrancar, parar y reiniciar una unidad, respetando que las operaciones D-Bus de systemd son **asíncronas** (devuelven un *job*): SHALL esperar el resultado antes de dar la acción por concluida.

#### Scenario: Arrancar una unidad inactiva

- **WHEN** se pide arrancar una unidad inactiva
- **THEN** la operación SHALL completarse y la unidad SHALL quedar activa

#### Scenario: Unidad inexistente

- **WHEN** se pide una acción sobre una unidad que no existe
- **THEN** SHALL devolver un error tipado que nombra la unidad, sin filtrar detalles internos

### Requirement: Nombres de unidad escapados

La aplicación SHALL escapar los nombres de unidad al construir las rutas y argumentos de D-Bus.

#### Scenario: Nombre con caracteres especiales

- **WHEN** el nombre de unidad contiene `.` o `-`
- **THEN** la ruta D-Bus SHALL usar su forma escapada (`_2e`, `_2d`) y la llamada SHALL funcionar

### Requirement: Solo la instancia de usuario

La aplicación SHALL operar exclusivamente contra el manager de systemd del usuario; NUNCA sobre el manager de sistema (root).

#### Scenario: Ámbito de usuario

- **WHEN** la aplicación se conecta al bus
- **THEN** SHALL usar el bus de usuario del host, no el bus del sistema

### Requirement: Vigilante de cambios de unidades

La capa de systemd SHALL exponer un puerto de **notificaciones de cambio** de unidades que avise cuando el conjunto o el estado de las unidades pueda haber cambiado, sin transportar datos de unidad. La implementación real SHALL alimentarse de las señales que systemd emite por D-Bus (cambios de propiedades de las unidades y alta/baja de unidades), y SHALL habilitar la emisión de esas señales antes de escucharlas. Las notificaciones SHALL coalescerse para no avisar en ráfaga. El doble de pruebas SHALL poder emitir notificaciones sin bus real.

#### Scenario: Señal de cambio reenviada como notificación

- **WHEN** systemd emite por D-Bus una señal de cambio de una unidad
- **THEN** el vigilante SHALL emitir una notificación de cambio a sus suscriptores

#### Scenario: Alta o baja de unidad

- **WHEN** aparece o desaparece una unidad (alta/baja)
- **THEN** el vigilante SHALL emitir una notificación de cambio

#### Scenario: Notificaciones coalescidas

- **WHEN** llegan varias señales en un intervalo corto
- **THEN** el vigilante SHALL coalescerlas en una sola notificación

#### Scenario: El doble emite notificaciones sin bus

- **WHEN** una prueba usa el doble de systemd y este emite una notificación
- **THEN** los suscriptores del puerto SHALL recibirla, sin necesidad de un bus de sesión real

#### Scenario: El bus cierra el stream de señales

- **WHEN** el bus de systemd cierra el stream de señales (el bus se cae o la conexión se corta)
- **THEN** el vigilante SHALL registrarlo (un aviso en el log) y SHALL reintentar la suscripción con una espera creciente (backoff), de modo que la pérdida del canal no quede invisible ni sea permanente

### Requirement: Acciones solo sobre Quadlets reconocidas

Solo SHALL accionarse lo descubierto en la raíz: la unidad SHALL
ser la esperada por un archivo descubierto en
`~/.config/containers/systemd` —o el directorio que resuelva la
configuración— y su procedencia SHALL casar con ese archivo. Una
unidad generada desde otra ruta SHALL contestarse como no
encontrada (`unit_not_found`, `404`) sin llamar a `StartUnit`,
`StopUnit` ni `RestartUnit`, aunque systemd la conozca; lo mismo
SHALL aplicar a pedir sus logs. Debajo, la capa de systemd SHALL
seguir comprobando que la unidad es una Quadlet reconocida —generada
y con fichero de origen de Quadlet— antes de accionar, con la misma
regla en el cliente D-Bus y en el doble fake, para que ningún
llamador pueda accionar una unidad ajena. El doble fake SHALL
compilar solo en tests o debug: en release NO SHALL estar disponible
como backend.

#### Scenario: Acción sobre unidad de otra ruta

- **WHEN** se acciona una unidad generada desde un archivo fuera de
  la raíz descubierta
- **THEN** SHALL contestarse `unit_not_found` sin pedir la operación
  al gestor

#### Scenario: Logs de unidad de otra ruta

- **WHEN** se piden los logs de esa unidad
- **THEN** SHALL contestarse `unit_not_found` sin abrir el flujo

#### Scenario: Acción sobre Quadlet descubierta

- **WHEN** se acciona la unidad de un archivo descubierto en la raíz
  con procedencia que casa
- **THEN** la operación SHALL pedirse al gestor como hasta ahora

### Requirement: Lectura de unidades para el modelo

El cliente de systemd SHALL ofrecer una lectura para el modelo que
devuelva las unidades cargadas relevantes: las esperadas por los
archivos descubiertos, aunque no sean Quadlets reconocidas, y las
Quadlets generadas, con nombre, `LoadState`, estado activo, subestado,
`UnitFileState` y procedencia. La procedencia SHALL poder contrastarse
con el archivo descubierto para dar la unidad por suya o marcar
pendiente de daemon-reload. Es la única lectura de conjunto del
puerto: NO SHALL existir un listado de Quadlets generadas como vía
de descubrimiento ni de gobierno, porque el descubrimiento es por
archivos en la raíz.

#### Scenario: Unidad esperada que no es Quadlet

- **WHEN** una unidad cargada lleva el nombre esperado por un archivo
  pero su procedencia no es ese archivo
- **THEN** la lectura SHALL devolverla para que el modelo enseñe el
  choque en vez de darla por ausente

#### Scenario: Unidad vieja tras cambiar ServiceName

- **WHEN** una Quadlet generada con la procedencia de un archivo lleva
  un nombre distinto del esperado
- **THEN** la lectura SHALL devolverla para marcar pendiente de
  daemon-reload

### Requirement: Puerto acotado al temporizador nativo
El cliente systemd SHALL exponer el gobierno de `podman-auto-update.timer` y `podman-auto-update.service` con los nombres fijos en el código, sin unidades arbitrarias del cliente y sin pasar por la guarda de Quadlets: leer existencia, estado de archivo, activo y subestado, calendario, próxima y último disparo, fragmento, drop-ins y comando del servicio si D-Bus lo da; habilitar y arrancar, parar y deshabilitar el temporizador; y lanzar el servicio esperando su job. El doble SHALL ejercer los mismos desenlaces sin bus.

#### Scenario: Nombre del cliente no entra
- **WHEN** una petición intenta nombrar otra unidad
- **THEN** NO SHALL existir vía para accionarla por este puerto

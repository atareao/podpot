# registros Specification

## Purpose
El canal que lleva al panel los logs de una tarjeta, leídos de journald por unidad con la CLI canónica, mezclados con la salida de acciones y servidos por SSE.

## Requirements

### Requirement: Canal SSE de logs de una quadlet

El servidor SHALL exponer `GET /api/v1/model/cards/{id}/logs/stream` como un flujo `text/event-stream`, donde `{id}` es la identidad de tarjeta que publica el modelo. Al establecer la conexión SHALL enviar el estado del journal y la cola inicial de las unidades de los servicios de la tarjeta —las últimas 200 líneas— y después, mientras la conexión siga abierta, cada línea nueva según se produzca. Cada línea SHALL emitirse como un evento `log` con su secuencia como `id` y contenido con hora, archivo del servicio si casa, unidad, origen —journal o acción—, prioridad si viene, texto y marca de recorte. El flujo SHALL indicar un `retry`, SHALL enviar latidos y SHALL cerrarse cuando el servidor se apague. Reconectar con `Last-Event-ID` SHALL repetir solo lo posterior a esa secuencia si sigue en el anillo; si ya no está, SHALL enviar un evento de reinicio y la cola fresca entera, sin duplicar de forma visible ni disimular el hueco. Una identidad que no sea una tarjeta del modelo SHALL contestarse `404` con código `unit_not_found` sin abrir el flujo. La ruta por entidad SHALL dejar de existir.

#### Scenario: Cola inicial al conectar

- **WHEN** un cliente abre el canal de logs de una tarjeta
- **THEN** SHALL recibir primero el estado del journal y las últimas líneas de las unidades de sus servicios sin esperar a que se produzcan otras nuevas

#### Scenario: Líneas nuevas según se producen

- **WHEN** una unidad de la tarjeta escribe una nueva línea estando la conexión abierta
- **THEN** SHALL emitirse un evento `log` con esa línea, su servicio y su origen

#### Scenario: Reanudación sin duplicar

- **WHEN** el cliente reconecta con `Last-Event-ID` de la última secuencia recibida y sigue en el anillo
- **THEN** SHALL recibir solo las líneas posteriores, sin repetir las ya vistas

#### Scenario: Reinicio dicho

- **WHEN** el cliente reconecta con una secuencia que ya no está en el anillo
- **THEN** SHALL recibir un evento de reinicio y después la cola fresca entera

#### Scenario: Cierre con el servidor

- **WHEN** el servidor se apaga con un visor de logs abierto
- **THEN** el flujo SHALL cerrarse sin bloquear el apagado ordenado

#### Scenario: Tarjeta desconocida

- **WHEN** se piden los logs de una identidad que no es una tarjeta del modelo
- **THEN** SHALL responder `404` con código `unit_not_found` sin abrir el flujo

### Requirement: Puerto de registros con doble de pruebas

La capa SHALL exponer un puerto de journald que entregue líneas de journal y estado degradado para un conjunto de unidades, de modo que el hub y el canal SSE no dependan del binario real. El doble de pruebas SHALL poder entregar líneas fabricadas, declararse degradado y contar lectores abiertos y cerrados sin journal real.

#### Scenario: El doble entrega líneas

- **WHEN** una prueba usa el doble de journald y este entrega líneas
- **THEN** el canal SSE SHALL emitirlas como eventos `log`, sin necesidad de un journal real

#### Scenario: El doble se declara degradado

- **WHEN** una prueba usa el doble en modo degradado
- **THEN** el flujo SHALL abrirse con el estado degradado, su motivo y el montaje que falta

### Requirement: Fuente de logs de journald por CLI canónica

Los logs SHALL leerse de journald por unidad systemd con `journalctl --output=json --follow`, argumentos separados y sin shell, filtrando por las unidades esperadas de los servicios de la tarjeta y con cursor para reanudar el lector sin duplicar. El binario y los directorios de journal SHALL salir de la configuración. Si el binario no existe, ningún directorio configurado existe o el lector sale con error, el flujo SHALL abrirse degradado con motivo y montaje exacto que falta, sin volver a la fuente Podman y sin relanzar el lector en bucle. Un servicio con `LogDriver=` no journald SHALL enseñarse como discrepancia y su salida de aplicación NO SHALL fingirse desde otra fuente.

#### Scenario: Journal alcanzable

- **WHEN** se abre el flujo de una tarjeta con el journal montado
- **THEN** las líneas SHALL salir de journald por las unidades de sus servicios, con su hora y su prioridad si viene

#### Scenario: Sin journal alcanzable

- **WHEN** ningún directorio de journal existe o el binario no se puede lanzar
- **THEN** el flujo SHALL abrirse degradado diciendo el motivo y el montaje exacto, y el resto del panel SHALL seguir habitable

#### Scenario: LogDriver no journald

- **WHEN** un servicio de la tarjeta declara `LogDriver=k8s-file` o `none`
- **THEN** el visor SHALL enseñar su discrepancia y NO SHALL fingir su salida de aplicación

### Requirement: Hub de logs por tarjeta

Un lector SHALL compartirse por tarjeta entre sus
suscriptores, con anillo acotado a 2.000 líneas y 8 MiB —lo
que antes se alcance— y línea individual recortada a 8 KiB
enseñando el recorte. Sin suscriptores durante 30 segundos el
lector SHALL apagarse y el anillo soltarse; al volver SHALL
servirse cola inicial fresca con reinicio dicho. Las líneas de
acción de los trabajos SHALL entrar en el mismo anillo con
origen de acción distinguible, sin fingirse del journal ni
escribirse en él: cada paso del trabajo —arranque, elemento en
curso, resultado por elemento y desenlace— SHALL llegar como
línea de acción a la tarjeta afectada, o a cada tarjeta que
usa el recurso accionado. Ninguna línea de logs SHALL ir al
registro de acciones ni a errores genéricos.

#### Scenario: Lector compartido

- **WHEN** dos clientes abren el flujo de la misma tarjeta
- **THEN** SHALL existir un solo lector y ambos SHALL recibir
  la cola y el vivo

#### Scenario: Lectores dormidos

- **WHEN** el último suscriptor se va y pasa la gracia
- **THEN** el lector SHALL apagarse y el anillo SHALL
  soltarse

#### Scenario: Anillo acotado

- **WHEN** entran más líneas o bytes de los que caben en el
  anillo
- **THEN** las más antiguas SHALL salir y el anillo SHALL
  quedar dentro de su tope

#### Scenario: Línea de acción distinguible

- **WHEN** un trabajo publica su progreso en el hub de su
  tarjeta
- **THEN** la línea SHALL llegar con origen de acción,
  distinguible de las del journal

### Requirement: Unidad del build en el hub de la tarjeta

El lector del hub de una tarjeta SHALL incluir las unidades
de los `.build` que la tarjeta referencia, además de las de
sus servicios, con el mismo criterio de procedencia. La
membresía SHALL ser una sola lista compartida por la
suscripción de logs y por la publicación de salida de
acciones, para que publicar nunca sustituya el hub que un
visor abierto está leyendo.

#### Scenario: Salida de construcción en el flujo

- **WHEN** una tarjeta construye su `.build` referenciado con
  el visor de logs abierto
- **THEN** las líneas del journal de la unidad del build
  llegan al mismo flujo sin reconectar

### Requirement: Unidad del .image en el hub de la tarjeta

El lector del hub de una tarjeta SHALL incluir las unidades
de los `.image` que la tarjeta referencia, además de las de
sus servicios y sus `.build`, con el mismo criterio de
procedencia. La membresía SHALL ser una sola lista
compartida por la suscripción de logs y por la publicación
de salida de acciones, para que publicar nunca sustituya el
hub que un visor abierto está leyendo.

#### Scenario: Salida de descarga en el flujo

- **WHEN** una tarjeta actualiza su `.image` referenciado con
  el visor de logs abierto
- **THEN** las líneas del journal de la unidad del `.image`
  llegan al mismo flujo sin reconectar

### Requirement: Registro de acciones con marca legible de vuelta

Cada acción registrada SHALL escribirse en el journal de
la unidad de podpot con una marca inequívoca y un payload
estructurado con identificador único, hora, actor, acción,
objetivo y resultado, además de los campos legibles para
quien mire el journal a mano. El registro SHALL NOT llevar
contenido editado, secretos, credenciales, email ni
grupos. Una ventana en memoria SHALL guardar las últimas
100 entradas desde el arranque del proceso, alimentada por
el mismo punto que emite al journal.

#### Scenario: Acción registrada y leída de vuelta

- **WHEN** una acción se registra
- **THEN** su entrada del journal se parsea por la marca
  sin depender del formato de texto del registro y la
  ventana en memoria la contiene

#### Scenario: Sin contenido ni secretos

- **WHEN** se edita un archivo referenciado con secretos
- **THEN** la entrada registra qué archivo y el resultado,
  y no lleva el contenido ni ningún secreto

### Requirement: Últimas acciones desde el journal propio

La lectura de últimas acciones SHALL leer la cola del
journal de la unidad propia declarada por el puerto de
journald, con escaneo, plazo y salida acotados, quedarse
solo con las entradas con marca y fusionarlas con la
ventana en memoria sin duplicar por identificador,
acotada a las últimas 100 de más reciente a más antigua.
La cola SHALL pedir solo los campos que el análisis lee y
drenar la salida entera descartando más allá del tope, sin
dejar al proceso bloqueado en el tubo hasta vencer el
plazo. Sin journal alcanzable o sin unidad propia
declarada, la lectura SHALL entregar la ventana en memoria
etiquetada como tal, con el motivo y el montaje exacto que
falta si falta uno, sin fingir historia completa.

#### Scenario: Historia desde el journal

- **WHEN** el journal propio se alcanza y hay acciones de
  antes del arranque
- **THEN** las últimas acciones incluyen las de antes del
  arranque y la fuente dice journal

#### Scenario: Sin journal alcanzable

- **WHEN** el journal no está montado
- **THEN** se enseñan solo las acciones desde el arranque,
  la fuente dice memoria y el degradado nombra el montaje
  que falta

#### Scenario: Sin unidad propia declarada

- **WHEN** el despliegue no declara su unidad propia
- **THEN** se enseña la ventana en memoria y el motivo
  dice que falta declarar la identidad, sin adivinar
  ninguna unidad por nombre

#### Scenario: Cola que pasa del tope

- **WHEN** la cola del journal propio emite más bytes que
  el tope de lectura
- **THEN** la lectura SHALL terminar drenando el resto y
  entregar lo leído hasta el tope, sin vencer el plazo por
  tubo bloqueado

### Requirement: Aviso de webhook en el registro de acciones

Cada aviso de webhook enviado o fallido SHALL dejar
entrada en el registro de acciones con actor `podpot`,
acción `webhook`, objetivo el servicio y resultado según
el desenlace, visible en últimas acciones. La entrada NO
SHALL llevar la URL configurada, logs ni secretos.

#### Scenario: Aviso entregado registrado

- **WHEN** un aviso de fallida se entrega al receptor
- **THEN** últimas acciones SHALL enseñar la entrada del
  aviso con su servicio y resultado correcto, sin la URL

#### Scenario: Aviso fallido registrado

- **WHEN** el receptor no responde tras el reintento
- **THEN** últimas acciones SHALL enseñar la entrada del
  aviso con resultado de error, sin la URL

### Requirement: Terminal en el registro de acciones

La apertura de terminal y sus rechazos por sin shell,
contenedor parado, tarjeta propia y límites de sesión
SHALL registrarse en el registro de acciones con
actor, archivo de servicio como objetivo y resultado
estable, y la vista de últimas acciones SHALL
enseñarla con etiqueta en llano. NO SHALL registrarse
lo tecleado, la salida, la shell elegida ni el tamaño
de la terminal, y ningún error o mensaje de rechazo
SHALL llevarlos tampoco, ni la ruta del socket ni
credenciales.

#### Scenario: Apertura registrada sin tecleo

- **WHEN** se abre una terminal y se teclea en ella
- **THEN** el registro SHALL llevar actor, servicio y
  resultado `ok`, y NO SHALL llevar nada de lo
  tecleado ni de la salida

#### Scenario: Rechazo registrado

- **WHEN** una apertura se rechaza por sin shell o
  por contenedor parado
- **THEN** el registro SHALL llevar el rechazo con su
  resultado estable y sin contenido

### Requirement: Limpieza en el registro de acciones

El plan de limpieza y cada elemento limpiado SHALL registrarse
en el registro de acciones con actor, acción `cleanup-plan` o
`cleanup`, objetivo por categoría e identidad y resultado
estable, y la vista de últimas acciones SHALL enseñarlos con
etiqueta en llano. NO SHALL registrarse contenido, secretos ni
salida de Podman más allá del motivo recortado que el parcial ya
enseña, y el webhook NO SHALL ganar eventos de limpieza.

#### Scenario: Elemento limpiado registrado

- **WHEN** un huérfano seleccionado se borra
- **THEN** el registro SHALL llevar actor, categoría e identidad
  y resultado correcto, sin contenido

#### Scenario: Parcial registrado por elemento

- **WHEN** Podman se niega a borrar un elemento seleccionado
- **THEN** el registro SHALL llevar ese elemento con resultado de
  error y los demás con el suyo

### Requirement: Cambios de Ajustes registrados sin la URL
Cada guardado de Ajustes SHALL quedar en el registro de acciones con actor y resultado, sin publicar la URL del webhook ni valores con credencial, y últimas acciones SHALL enseñarlo en llano.

#### Scenario: Cambio de URL registrado
- **WHEN** se cambia la URL del webhook
- **THEN** el registro SHALL decir que Ajustes cambió y NO SHALL llevar la URL

### Requirement: Cambios de política registrados
Cada cambio de política y cada aplicación del defecto SHALL quedar en el registro de acciones con actor, objetivo y resultado, sin contenido de archivos, y últimas acciones SHALL enseñarlo en llano.

#### Scenario: Política cambiada registrada
- **WHEN** se activa la política de una tarjeta
- **THEN** el registro SHALL decir la tarjeta y la política sin llevar contenido

### Requirement: Temporizador registrado
Activar, parar, cambiar o quitar la hora y lanzar la inmediata SHALL quedar en el registro de acciones con actor, objetivo y resultado, sin contenido de archivos, y últimas acciones SHALL enseñarlo en llano.

#### Scenario: Hora cambiada registrada
- **WHEN** se cambia la hora del temporizador
- **THEN** el registro SHALL decir la hora nueva sin llevar contenido del drop-in

### Requirement: Comprobación registrada con resumen
La comprobación manual y la en seco SHALL registrarse con actor, origen y resumen por conteos, sin una línea por servicio y sin credenciales, digests con token ni contenido.

#### Scenario: Comprobación terminada
- **WHEN** una comprobación manual termina
- **THEN** últimas acciones SHALL enseñar una entrada con su resumen

### Requirement: Periódica y global registradas
La comprobación periódica SHALL registrarse con actor `podpot`, origen y resumen por conteos incluidas las omitidas por temporizador, sin una línea por servicio. La actualización global SHALL registrarse por servicio con actor, servicio y resultado. Ningún registro SHALL llevar URL de webhook, credenciales ni contenido.

#### Scenario: Periódica terminada
- **WHEN** una comprobación periódica termina
- **THEN** últimas acciones SHALL enseñar una entrada con actor `podpot` y su resumen

### Requirement: Vuelta atrás registrada sin secretos
El plan, la vuelta atrás y el descarte SHALL registrarse por servicio con actor, objetivo y resultado, sin contenido, secretos ni digests completos innecesarios, y la salida del trabajo SHALL mezclarse en el flujo de cada tarjeta afectada. La vuelta manual NO SHALL emitir webhook.

#### Scenario: Vuelta atrás ejecutada
- **WHEN** un servicio se revierte y se reinicia
- **THEN** últimas acciones SHALL enseñar la vuelta atrás con su resultado y ningún secreto

### Requirement: Observación registrada sin secretos
Armar, cancelar, cerrar y ejecutar la vuelta automática SHALL registrarse con actor podpot —o la persona que cancela a mano—, servicio, señal y resultado, sin contenido ni secretos. La salida de la vuelta SHALL mezclarse en el flujo de cada tarjeta afectada.

#### Scenario: Vuelta automática registrada
- **WHEN** la señal dispara la vuelta atrás
- **THEN** últimas acciones SHALL enseñarla firmada por podpot con su resultado

### Requirement: Versión de podpot registrada con resumen

Cada comprobación de versión de podpot SHALL registrarse
con actor, objetivo y resultado resumido —al día,
disponible o no comprobable—, sin digest completo, sin
URL del registro y sin credenciales. La vista de
últimas acciones SHALL etiquetarla en llano.

#### Scenario: Comprobación registrada

- **WHEN** se pulsa el botón de versión y contesta el
  registro o falla
- **THEN** últimas acciones SHALL enseñar la
  comprobación con su resultado, sin digest completo

### Requirement: Cambio de idioma registrado

Cada cambio de idioma guardado SHALL quedar en el
registro de acciones con su etiqueta en llano en ambos
idiomas, sin registrar textos enseñados ni secretos.

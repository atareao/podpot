## ADDED Requirements

### Requirement: Archivos referenciados editables contra el modelo

Un archivo referenciado por un Quadlet descubierto SHALL poder
abrirse y guardarse cuando existe en el disco visible y su destino
real es un archivo regular, sea secreto o credencial y esté donde
esté, sin valla de HOME. Se SHALL identificar por la entidad que lo
declara, la clave y el valor exactos, y el servidor SHALL resolverlo
contra las referencias del modelo reconstruido: la API NO SHALL
aceptar una ruta libre del cliente y lo no declarado SHALL
rechazarse sin leerlo, aunque exista. Abrir, listar copias, guardar
y restaurar SHALL pedir reautenticación reciente antes de resolver o
leer. Guardar SHALL comparar la huella base contra el destino real,
bloquear el conflicto devolviendo el contenido actual y su huella,
copiar la versión anterior fuera de la raíz asociada a la ruta real,
escribir atómicamente conservando los permisos del destino y podar
la retención, con límite de edición de 1 MiB y rechazo de lo no
UTF-8. Guardar un referenciado NO SHALL validar con el generador ni
pedir `daemon-reload`, y sin generador alcanzable SHALL seguir
pudiendo guardarse. Restaurar SHALL pasar por el mismo camino. El
contenido referenciado NO SHALL ir al journal, a la URL ni a
descargas; el registro SHALL decir actor, entidad, clave, ruta y
tarjetas afectadas, nunca qué llevaba dentro.

#### Scenario: Secreto referenciado editable

- **WHEN** un servicio declara un `AuthFile=` accesible y se abre y
  guarda con autenticación reciente
- **THEN** SHALL abrirse con huella y copias, guardarse con copia
  previa y sin recarga, y su contenido NO SHALL aparecer en el
  registro ni en los errores

#### Scenario: Ruta arbitraria no declarada

- **WHEN** se pide a la API un archivo existente que ningún Quadlet
  descubierto declara
- **THEN** SHALL rechazarse sin leerlo

#### Scenario: Abrir sin autenticación reciente

- **WHEN** se abre un referenciado con autenticación de más de 15
  minutos
- **THEN** SHALL contestarse `reauth_required` sin enseñar contenido
  ni tocar el disco

#### Scenario: Guardar sin generador

- **WHEN** no hay generador alcanzable y se guarda un referenciado
  accesible
- **THEN** SHALL guardarse con copia, conflicto y atomicidad, sin
  validación ni recarga

### Requirement: Enlace, no regular y referencia rota

Si la ruta referenciada es un enlace simbólico, abrir SHALL enseñar
la ruta real resuelta y guardar SHALL escribir sobre el destino con
sus permisos, sin sustituir el enlace por un archivo regular. Si lo
referenciado existe y no es archivo regular —directorio, FIFO,
dispositivo o socket— SHALL enseñarse como no regular con su clase
y NO SHALL abrirse. Si el archivo no existe y su directorio padre
sí, SHALL enseñarse como referencia rota y NO SHALL crearse en
silencio desde el editor. Si la ruta real es un Quadlet descubierto,
la vía referenciada NO SHALL editarlo: SHALL dirigirse a su editor
de Quadlet, con validación y recarga.

#### Scenario: Enlace simbólico al destino

- **WHEN** se guarda un referenciado que es un enlace a un archivo
  regular
- **THEN** el destino SHALL quedar escrito con sus permisos y el
  enlace SHALL seguir siendo enlace

#### Scenario: Directorio referenciado

- **WHEN** un `Volume=` declara un directorio existente
- **THEN** SHALL enseñarse como no regular y no como referencia rota,
  y NO SHALL abrirse en el editor

#### Scenario: Quadlet referenciado

- **WHEN** una referencia apunta a un Quadlet descubierto en la raíz
- **THEN** la vía referenciada SHALL rechazarlo y el panel SHALL
  enlazar a su editor de Quadlet

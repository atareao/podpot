# Design

## Contexto

Decisiones que mandan, cerradas en el grill y en el
plan de la fase 4: terminal solo dentro del contenedor
en marcha, con su shell y su usuario, nada en el
anfitrión y muerte al cerrar la pestaña;
reautenticación si la última fue hace más de 15
minutos, guiada sin reejecutar sola; frontend React,
TypeScript y Ant Design con la terminal cargada solo
al abrirla; y las decisiones 7, 8 y 9 del plan
—propia bloqueada con motivo y externos sin terminal;
una sesión por servicio y cuatro en total, con cierre
dicho si el contenedor se para a mitad; xterm.js
diferido como el editor, con peso medido en el build
de CI y guarda de presupuesto—.

El PR 3 dejó el contrato: WebSocket tras gate, Host,
Origin y reautenticación antes del upgrade, sesión
abierta entera antes de aceptar y rechazos en la
envoltura habitual. Este PR lo consume y resuelve el
hueco que aquel diseño no vio: un WebSocket de
navegador no expone el cuerpo de una respuesta de
rechazo previa al upgrade. Solo llega un error y un
cierre genérico, así que sin más, el panel no podría
distinguir *reauth_required* de *sin shell* ni de los
límites, y los criterios de salida piden enseñar cada
uno y guiar el step-up.

## Decisiones

### Diagnóstico legible sin cambiar el WebSocket

Se añade `POST /api/v1/model/entities/{file}/terminal/check`
en la mitad de mutaciones del router —gate con lista
revalidada, Host, Origin y cabecera CSRF— y el
manejador comprueba la reautenticación reciente antes
de resolver nada, como la apertura. Repite las mismas
comprobaciones en el mismo orden: servicio conocido,
propia protegida, capa Podman presente, contenedor
real en marcha con archivo válido y sin bloqueo,
límites mirados sin reservar y shell probada en orden
fijo. Si todo pasa contesta la shell que abriría; si
algo falla contesta el mismo código y mensaje que la
apertura, en la envoltura habitual.

El diagnóstico no reserva hueco, no abre sesión y no
registra: quien registra la apertura y sus rechazos
sigue siendo el intento de WebSocket, una sola vez.
El panel solo lo llama cuando el WebSocket se cierra
antes del evento `ready`. Así el camino feliz no paga
una segunda sonda de shell, y el rechazo se enseña
exacto. La carrera que queda —el diagnóstico pasa
porque el motivo ya desapareció, o el motivo cambia
entre el rechazo y el diagnóstico— se dice genérica:
*la terminal no se pudo abrir* con lo que el
diagnóstico conteste si contesta un rechazo, y sin
fingir sesión en ningún caso.

Alternativas descartadas: aceptar el upgrade para
mandar el rechazo como evento —cambia el contrato del
PR 3 y acepta WebSockets sin reautenticación reciente
solo para decir que no—; comprobar antes de cada
apertura —doble sonda de shell en el camino feliz y
una carrera entre comprobar y abrir que seguiría
necesitando el diagnóstico—; y fiar la reautenticación
a la ventana que publica la sesión —la sesión del
panel puede estar vieja y los demás rechazos seguirían
opacos—.

El puerto de terminal gana comprobar la shell sin
abrir: la implementación real reutiliza la sonda del
PR 3 y devuelve la primera shell que existe, y el
doble contesta según su fallo programado sin contar
sesión abierta. Abrir sigue probando y creando como
antes; no se cachea ninguna shell entre diagnóstico y
apertura.

### Botón y motivos

El botón vive en el bloque de acciones de entidad,
que ya sirve a la fila del servicio en su tarjeta y a
su ficha: un solo sitio, dos superficies. Solo se
pinta para servicios; recursos y externos no lo ven.
Activo solo si el servicio está en marcha, con el
archivo válido, sin bloqueo por discrepancia y no
propio. La unidad no cargada no bloquea por sí sola:
manda el contenedor real, como en el backend, y un
contenedor en marcha con la unidad inactiva acepta
terminal.

Desactivado, el motivo va escrito junto al botón en
texto secundario, además del aviso al pasar por
encima: la propia dice que esa shell correría junto
al socket, el bus y los secretos; el parado o fallido
dice su estado; el bloqueado y el archivo inválido
dicen su bloqueo. El nombre accesible lleva la
identidad del archivo, como el resto de acciones.

### Diálogo diferido y puente

El diálogo es un modal de la casa con título por
servicio y botón de cerrar. Dentro, el componente de
terminal entra con importación dinámica en el molde
del editor: xterm.js, su addon de ajuste y su CSS solo
se descargan al abrir el primer diálogo. Vite da a
`@xterm/*` un chunk propio `vendor-terminal`, fuera
del `vendor` genérico que sí entra en la primera
carga, y el test de bundle comprueba que existe, que
pesa menos que el presupuesto y que ningún chunk de la
entrada lo importa de forma estática.

El presupuesto se fija en 400 KiB raw: el módulo ESM
publicado de `@xterm/xterm` 6.0.0 pesa unos 345 kB sin
minificar y el addon unos 2 kB, así que el chunk
minificado debe quedar por debajo con margen. La
cifra exacta sale del build de CI y se dice en el PR;
si CI la pasa, el presupuesto se revisa con la cifra
delante, no a ciegas.

Al montar, la vista crea la terminal con el tamaño
que el addon de ajuste propone para el contenedor
—acotado a las cotas del backend— y abre el WebSocket
con ese tamaño en la query. Entrada de la tty va en
binario tal cual; salida binaria se escribe en la
terminal tal cual; el texto JSON es control: `ready`
enseña la shell elegida y `closed` enseña su motivo
en llano sin reconectar. Un observador de tamaño del
contenedor reajusta la terminal y manda el control de
redimensionado cuando el tamaño cambia de verdad.
Cerrar el diálogo desmonta la vista: el efecto cierra
el WebSocket y dispone la terminal, y el backend mata
la sesión al ver el cierre. Cerrar la pestaña hace lo
mismo por el propio WebSocket.

Estados enseñados sin fingir: conectando hasta el
`ready`, abierta con su shell, cerrada con el motivo
del servidor —la shell terminó, el contenedor se paró
o error— y rechazada con el motivo del diagnóstico.
Si el diagnóstico dice `reauth_required`, el diálogo
ofrece reautenticarse y al volver nada se abre solo:
se pulsa el botón otra vez, como el resto de acciones
delicadas. La apertura aparece en últimas acciones
con su etiqueta desde el PR 3; la página refresca esa
lista al cerrar el diálogo.

### Dependencias y lock

Entran `@xterm/xterm` 6.0.0 y `@xterm/addon-fit`
0.11.0, las versiones estables vigentes al escribir
esto, MIT y sin dependencias transitivas ni scripts de
instalación. Esta máquina no tiene pnpm, así que
`package.json` y `pnpm-lock.yaml` se editan a mano con
la versión y la integridad reales del registro; el
lock gana solo esas dos entradas y sus instantáneas.
CI instala con el lock congelado y es quien comprueba
que la edición a mano es la que pnpm habría escrito.
El addon de ajuste se usa en vez de calcular celdas en
casa: medir la celda real de la fuente es justo lo que
la librería ya resuelve, y pesa unos 2 kB.

### Tests

Frontend con la librería sustituida por doble —clase
terminal y addon fabricados que cuentan apertura,
escritura, entrada, redimensionado y disposición— y
el WebSocket por doble que el test gobierna por
condición, sin esperas de reloj. Se afirma: botón
activo en marcha y desactivado con motivo en parado,
fallido y propio, en tarjeta y en ficha acotando con
`within`; externos sin botón; apertura con tamaño en
la query, `ready` enseñado, entrada y salida binarias,
redimensionado enviado y cierre del diálogo que cierra
el socket; rechazo antes de `ready` que llama al
diagnóstico y enseña su motivo, con reautenticación
guiada y sin abrir sola; cierre dicho si el contenedor
se para a mitad. Backend: diagnóstico que contesta
cada rechazo sin abrir sesión ni registrar, y que
pasa con la shell sin reservar hueco.

### CSP

La CSP vigente ya trae `connect-src 'self'`, que cubre
el WebSocket al mismo origen, y el CSS de xterm.js
viaja como hoja del chunk diferido al mismo origen:
no se toca. Lo que solo se puede comprobar en el
navegador real de Lorenzo queda dicho para la puerta
de release, como el resto de la terminal.

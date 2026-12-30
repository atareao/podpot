# Design

## Contexto

El borrado por capas del PR 5 de la fase 2 dejó el molde: plan
y ejecución en dos llamadas, resolución contra el modelo
reconstruido, preflight entero, reautenticación también en el
plan y parcial dicho por capas. Los trabajos del PR 2 de esta
fase dejaron el ejecutor: serialización por claves, progreso
por elemento, salida en el flujo y registro por elemento. Down
compone ambas piezas y añade una sola capacidad nueva de
actuación: retirar la red real por el puerto de borrado que ya
existe, sin forzado. La unidad de la red no se para como paso
aparte: al retirar el objeto, la siguiente vez que la tarjeta
arranque systemd lo recrea desde su archivo, que no se toca.

## Decisiones

### Dos llamadas con listas confirmadas que vuelven

`POST /api/v1/model/cards/{id}/down/plan` resuelve el plan
contra el modelo reconstruido y no toca nada.
`POST /api/v1/model/cards/{id}/down` recibe las listas
confirmadas —servicios, redes a retirar, redes respetadas y
conservados— y vuelve a resolver: si alguna lista difiere de
la confirmada, bloquea sin ejecutar con `409` y código
`down_plan_changed`, diciendo qué cambió, para que nadie
confirme una lista y se ejecute otra. Si el plan re-resuelto
trae bloqueos, bloquea con `409` y código `down_blocked`, o
`protected_unit` en la tarjeta propia. Con el preflight
limpio nace el trabajo y la respuesta es `202` con el trabajo,
como el resto de acciones; Down no crea trabajo bloqueado
porque su confirmación ya enseñó los bloqueos en el plan.

### Qué red se retira y cuál se respeta

Solo se retira la red declarada con `Network=` que resuelve a
un recurso `.network` descubierto y que ninguna otra tarjeta
ni recurso referencia, por archivo o por nombre crudo. Se
respeta, listada con su motivo:

- la compartida con otra tarjeta o referenciada por un
  recurso, diciendo con quién se comparte;
- la externa sin archivo, aunque solo la use esta tarjeta:
  podpot no retira lo que no declara ningún Quadlet;
- la de sistema o por defecto —`host`, `none`, `private`,
  `bridge`, `slirp4netns`, `pasta` y sus opciones—;
- la que el servicio solo nombra por nombre crudo y casa con
  recurso de otra tarjeta: es la compartida de arriba, dicha
  también como referencia por nombre;
- la que solo se alcanza por dependencia de unidad
  (`Requires=` y familia): no es la red del contenedor y no
  se retira por Down;
- la de un recurso con conflicto de nombre o archivo
  inválido: retirar podría llevarse la red equivocada, así
  que se respeta y el motivo lo dice, sin bloquear la parada.

La referencia por nombre crudo a un recurso que solo usa esta
tarjeta sí se retira: el plan solo respeta la que otra tarjeta
reclama, y la confirmación la lista como cualquier otra. Si
la capa Podman no respondió, el plan bloquea: sin saber si la
red existe ni con qué nombre, no hay lista exacta que
confirmar. Una red ya ausente se lista como tal y su elemento
termina bien sin llamar a Podman.

### Servicios ya parados y bloqueos

El plan lista todos los servicios de la tarjeta y dice cuáles
hay que parar. El ya parado —unidad inactiva o fallida sin
contenedor vivo— no se acciona por D-Bus y su elemento termina
bien diciendo que ya estaba parado: Down sobre una tarjeta
parada sigue retirando su red. Bloquea el plan entero, sin
tocar nada: la tarjeta propia protegida, un servicio con
archivo inválido o referencia bloqueada —la lista de redes
saldría de un archivo que no se puede fiar—, la capa systemd
caída, un contenedor vivo con la unidad no activa y una
unidad activa cargada desde otra ruta. La unidad no cargada
con el contenedor parado no bloquea: no hay nada que parar.

### Orden fijo y parcial por capas

El trabajo lleva un elemento por servicio y uno por red a
retirar. Primero para los contenedores en el orden de la
tarjeta, con resultado por servicio y sin detenerse en el
fallo de uno. Solo con todos parados retira las redes, una a
una y sin forzado; si un servicio no paró, ninguna red se
retira y sus elementos quedan dichos como no retirados porque
algo quedó vivo. Si Podman se niega a retirar una red porque
algo ajeno la retiene, ese elemento termina en error con el
motivo de Podman recortado y publicable, las demás redes se
intentan igual y el desenlace del trabajo dice el parcial.
Las redes respetadas y lo conservado no son elementos del
trabajo: no se actúa sobre ellos y su sitio es el plan, la
confirmación y las líneas de salida que los nombran.

### Claves, registro y salida

El trabajo declara la clave de la tarjeta y la de cada red a
retirar, para no pisarse con un trabajo sobre esa red ni con
otra acción de la tarjeta; las tarjetas que comparten una red
respetada no entran, porque sobre esa red no se actúa. Cada
elemento se registra en el journal con actor, tarjeta, acción
`down` y resultado, sin contenido ni secretos; el plan y la
ejecución aceptada o bloqueada también dejan su registro. La
salida se mezcla en el flujo de la tarjeta con origen de
acción, nombrando lo parado, lo retirado, lo respetado y lo
conservado.

### Reautenticación siempre y tarjeta propia

Plan y ejecución piden autenticación reciente siempre, en el
molde del borrado: el plan enseña el objetivo y es la antesala
de retirar una red. Sin sesión en loopback no hay identidad
que reautenticar y la guarda pasa, como en el resto de
acciones delicadas. La acción nunca se reejecuta sola al
volver de reautenticarse: el diálogo se reabre y el plan se
vuelve a pedir. La tarjeta propia protegida bloquea el plan
con `protected_unit` y el botón nace desactivado con el motivo
legible, como Stop y borrar.

### Panel: confirmación de lista exacta

El botón Down vive en la tarjeta y en su ficha, junto a
arrancar, parar y reiniciar. Al abrirlo, el diálogo pide el
plan y enseña servicios que se paran y ya parados, redes que
se retiran, redes respetadas con su motivo y con quién se
comparten, y volúmenes, imágenes y archivos conservados. La
confirmación dice que la red retirada vuelve sola al arrancar
la tarjeta. Con bloqueos, el diálogo los enseña y no ofrece
ejecutar. Al ejecutar, el panel espera el trabajo lanzado en
la sesión y enseña el resultado por elemento sin resumir el
parcial, como el resto de acciones.

## Riesgos

- Una red retirada que un contenedor ajeno retenía: Podman se
  niega sin forzado y el parcial lo dice por capas; nunca se
  fuerza.
- Membresía que cambia entre plan y ejecución: la comparación
  de listas bloquea y obliga a confirmar de nuevo.
- Trabajo encolado cuyo plan envejeció: ejecuta lo que el
  preflight aprobó al nacer, como el resto de trabajos; la
  serialización por tarjeta hace la ventana corta y el
  resultado por elemento dice lo que systemd y Podman
  contestaron.
- Red por nombre crudo retirada que el próximo arranque no
  recrea igual: la confirmación la lista con su nombre real y
  el archivo del recurso queda intacto para recrearla.

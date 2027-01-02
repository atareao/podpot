# Down con lista exacta

[English](down-con-lista-exacta.en.md)

Down baja una tarjeta entera como en dockrs: para sus
contenedores y retira la red que solo ella usa. Parar la
unidad ya borra el contenedor, pero la red sobrevive salvo
`NetworkDeleteOnStop=true`; eso es lo que Down añade a Stop.
Nunca borra volúmenes, imágenes ni archivos Quadlet.

## Plan y confirmación

- El botón **Down** vive en la tarjeta y en su ficha. Al
  abrirlo se pide el plan exacto al servidor y se enseña tal
  cual antes de actuar: servicios que se paran y ya parados,
  redes que se retiran, redes respetadas con su motivo y con
  quién se comparten, y volúmenes, imágenes y archivos
  conservados.
- Ejecutar devuelve las listas confirmadas y el servidor
  vuelve a resolver contra el modelo: si la membresía cambió
  desde el plan, bloquea con `409 down_plan_changed` sin
  ejecutar nada y dice qué cambió. Se pide el plan de nuevo y
  se confirma la lista nueva.
- Plan y ejecución piden reautenticación reciente siempre,
  también el plan: es la antesala de retirar una red. Al
  volver de reautenticarse nada se reejecuta solo; se abre el
  diálogo y se confirma de nuevo.
- La tarjeta propia de podpot no ofrece Down ejecutable y el
  motivo se lee en el botón, como Stop y borrar.

## Qué red se retira y cuál se respeta

Solo se retira la red declarada con `Network=` que resuelve a
un recurso `.network` descubierto y que ninguna otra tarjeta
ni recurso referencia. Se respeta, listada con su motivo:

- la compartida con otra tarjeta, diciendo con quién;
- la externa sin archivo, aunque solo la use esta tarjeta;
- la de sistema o por defecto —`host`, `none`, `private`,
  `bridge`, `slirp4netns`, `pasta`—;
- la alcanzada solo por dependencia de unidad;
- la de un recurso con conflicto de nombre o archivo
  inválido, porque retirar podría llevarse la equivocada.

La red retirada vuelve sola al arrancar la tarjeta: su
archivo no se tocó y systemd la recrea. Down no es borrar la
definición.

## Ejecución por capas

Down nace como trabajo de acción en orden fijo: primero para
los contenedores con resultado por servicio —el ya parado no
se acciona y se dice como tal— y solo con todos parados
retira las redes, una a una y sin forzado, por el puerto de
borrado de Podman. Si un servicio no para, ninguna red se
retira y el parcial lista qué quedó vivo. Si Podman se niega
porque algo ajeno retiene la red, ese elemento termina en
error con el motivo y el desenlace dice el parcial por capas.
La salida se mezcla en los logs de la tarjeta y cada capa se
registra en el journal con usuario, tarjeta, acción y
resultado, sin contenido ni secretos.

## API

- `POST /api/v1/model/cards/{id}/down/plan` — el plan exacto
  sin tocar nada.
- `POST /api/v1/model/cards/{id}/down` — ejecuta las listas
  confirmadas y contesta `202` con el trabajo; bloqueos con
  `409 down_blocked` o `down_plan_changed`, la propia con
  `protected_unit` y tarjeta desconocida con `404`.

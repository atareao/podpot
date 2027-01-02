# Migración a la fase 1 de podpot: de stacks a etiquetas

*Nota de archivo: documento histórico o interno conservado solo en español. Las guías vivas están en español e inglés; esta no se finge bilingüe.*

Guía para pasar del modelo anterior —agrupación por prefijo de
nombre y `groups.toml`— al modelo de la fase 1: tarjetas por
`Label=podpot.stack`, recursos sin dueña y tres verdades. No hay
migración asistida: cada quien etiqueta sus `.container` a mano, y
mientras tanto nada desaparece del panel.

## Qué cambia

- La agrupación ya no sale del nombre del archivo. `atareao-web` y
  `atareao-db` ya no caen juntos por compartir prefijo.
- `groups.toml` deja de leerse. Si existe en el directorio de
  Quadlets, podpot lo ignora y **no lo borra**: es tu archivo, y
  retirarlo es decisión tuya cuando la etiqueta ya mande.
- Solo se gobierna la raíz de `~/.config/containers/systemd` —o el
  directorio que resuelva `PODPOT_QUADLET_DIR`—, sin recursión ni
  drop-ins. Una unidad generada desde otra ruta ya no se acciona ni
  da logs desde podpot.
- Los tipos gobernados son `.container`, `.volume`, `.network`,
  `.image` y `.build`. `.pod`, `.kube` y `.artifact` se enseñan como
  no soportados, sin acciones; plantillas e instancias quedan
  excluidas.

## Qué se ve antes de etiquetar

Cada `.container` sin etiqueta aparece en su **tarjeta propia**,
señalada como tal y nombrada por su archivo. No hay tarjeta común
de no agrupados ni nada escondido: estado, discrepancias, acciones
y logs funcionan igual. Los recursos —volúmenes, redes, imágenes,
construcciones— aparecen en su zona con ficha propia, y los objetos
de Podman sin archivo Quadlet, en la zona de externos marcada *sin
Quadlet*, en solo lectura.

## Etiquetar a mano

En cada `.container` que forme parte de una tarjeta, añade la
etiqueta en la sección `[Container]`:

```ini
[Container]
Image=docker.io/library/nginx:latest
Label=podpot.stack=atareao
```

El nombre tras `podpot.stack=` es el nombre de la tarjeta, y la
clave es fija: no hay otra clave configurable. Todos los servicios
con la misma etiqueta caen en la misma tarjeta. Después, recarga el
gestor para que systemd genere las unidades con la etiqueta nueva:

```sh
systemctl --user daemon-reload
```

Etiquetar no reinicia nada: el contenedor en marcha sigue como
estaba y la tarjeta se forma en la siguiente lectura del panel. La
etiqueta nace en el contenedor cuando este se recrea, así que hasta
el próximo reinicio el panel puede enseñar la discrepancia entre
archivo y realidad; es una de las tres verdades, no un error de la
migración.

## Recursos: no se etiquetan

Un volumen o una red no llevan `podpot.stack` ni pertenecen a una
tarjeta. Cada recurso existe una vez, con su ficha, y aparece
referenciado desde las tarjetas cuyos contenedores lo usan. Si lo
usan varias, se marca **compartido** y dice con quién. Parar una
tarjeta actúa solo sobre sus contenedores: una red compartida con
otra tarjeta se respeta, y accionar el recurso desde su ficha pide
confirmación listando las tarjetas afectadas.

## Ruptura de API

La API vieja de unidades muere en esta fase, con minor mientras la
mayor sea 0:

- Fuera `GET /api/v1/units`, `GET /api/v1/units/stream` y
  `POST /api/v1/units/{name}/{action}`, y con ellos el campo
  `stack` que publicaban.
- La lectura es `GET /api/v1/model` y su canal
  `GET /api/v1/model/stream`: capas, tarjetas, servicios, recursos,
  externos, no gobernados y discrepancias en una instantánea.
- Las acciones son `POST /api/v1/model/cards/{id}/{action}` para la
  tarjeta —solo sus contenedores, con resultado por servicio— y
  `POST /api/v1/model/entities/{file}/{action}` para un servicio o
  recurso por nombre de archivo.
- Los logs van por archivo:
  `GET /api/v1/model/entities/{file}/logs/stream`. El canal de
  trabajos sigue en `GET /api/v1/jobs/stream` con el nombre de
  unidad en cada evento, porque un job de systemd se identifica por
  su unidad.
- Las mutaciones siguen exigiendo la cabecera `x-podpot-request: 1`
  y la cerradura de la fase 0 sigue intacta: lista permitida, sesión
  de 7 días, hosts, CSRF y reautenticación delicada.

## Lo que todavía no es

La fase 1 deja la casa bien enseñada y accionable en lo básico, no
terminada. Crear termina en el formulario tipado provisional —no es
el editor seguro, que llega en la fase 2— y editar un archivo que
difiere del render de los campos modelados se bloquea con
`409 unmodelled_content` sin tocarlo. No hay Down, Build ni Update
de tarjeta, los logs siguen viniendo de la API de Podman —journald
es fase 3—, los externos no tienen salida hasta la limpieza de la
fase 4 y la política `AutoUpdate=` se enseña, no se gobierna.

Cerrar la fase 1 tampoco autoriza release: la puerta sigue abierta
—ejemplo Quadlet probado en tu máquina, incluido que `%h` y `%t`
expanden, ligereza medida allí y aprobación expresa antes de
`main` o release—.

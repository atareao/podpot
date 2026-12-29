## ADDED Requirements

### Requirement: Borrado por capas con preflight entero

Borrar un servicio, una tarjeta o un recurso SHALL separar
archivo, unidad y objeto real, con preflight entero antes de
tocar nada: objetivo gobernado, protección propia,
referencias que bloquean, membresía y huellas del plan
enseñado, nombre de volumen escrito si se pide el objeto
real y copia previa posible. Si algo bloquea, NO SHALL
ejecutarse nada y SHALL decirse qué y por qué. Borrar un
servicio o una tarjeta SHALL parar primero sus contenedores
en marcha con el Stop existente, con resultado por servicio;
si un Stop falla, NO SHALL borrarse ningún archivo y el
parcial SHALL decirse parcial. Con los contenedores parados
SHALL copiarse antes cada archivo por el pipeline de copias,
borrarse los `.container`, pedirse una sola recarga de
systemd y conservarse volúmenes, redes e imágenes: el
borrado normal conserva los datos aunque el archivo se vaya.
Borrar un recurso referenciado SHALL bloquearse diciendo qué
servicios y tarjetas lo usan, incluidas las referencias por
nombre crudo, sin casilla que lo desbloquee. Borrar un
recurso no referenciado SHALL borrar por defecto solo el
archivo; el objeto real SHALL borrarse solo con casilla
aparte sin marcar y, en volumen, con su nombre exacto
escrito y comprobado en el servidor, después del archivo y
de la recarga, por la API de Podman y sin borrado forzado.
La tarjeta propia de podpot y su servicio SHALL seguir con
borrar bloqueado y su motivo. El registro SHALL decir actor,
objetivo, capa y resultado, nunca contenido.

#### Scenario: Servicio en marcha se para, se borra y conserva

- **WHEN** se borra un servicio en marcha que referencia un
  volumen y una red
- **THEN** su contenedor SHALL pararse, su archivo SHALL
  borrarse con copia previa y una recarga, y volumen y red
  SHALL conservarse listados como conservados

#### Scenario: Stop fallido no borra ningún archivo

- **WHEN** al borrar una tarjeta un Stop falla
- **THEN** ningún archivo SHALL borrarse y el resultado SHALL
  decir parcial con lo parado y lo que sigue en marcha

#### Scenario: Recurso referenciado bloqueado diciendo quién

- **WHEN** se intenta borrar un recurso que un servicio usa,
  también por nombre crudo
- **THEN** el borrado SHALL bloquearse nombrando servicio y
  tarjeta, sin tocar archivo ni objeto

#### Scenario: Recurso sin casilla solo archivo, con casilla objeto

- **WHEN** se borra un recurso no referenciado sin marcar la
  casilla, y después otro marcándola
- **THEN** el primero SHALL perder solo su archivo
  conservando el objeto real, y el segundo SHALL perder
  archivo y objeto

#### Scenario: Volumen sin nombre exacto bloqueado en servidor

- **WHEN** se pide borrar el volumen real sin escribir su
  nombre exacto, aunque el panel se salte la confirmación
- **THEN** el servidor SHALL bloquear sin tocar archivo ni
  volumen

### Requirement: Parcial de borrado dicho por capas

Si una capa del borrado falla después de que otra ya cambió
el estado —archivo borrado a mitad, recarga fallida con
archivos ya fuera, objeto real que Podman se niega a
borrar— el resultado SHALL decirse parcial por capas con la
lista exacta de lo hecho, lo no hecho y las copias previas,
con detalle estructurado. Un parcial NO SHALL resumirse como
éxito ni como bloqueo limpio. Si el objeto real ya no
existía, la capa SHALL decirse ya ausente y NO SHALL contar
como parcial.

#### Scenario: Objeto real que Podman se niega

- **WHEN** se borra un recurso con casilla y Podman se niega
  a borrar el objeto porque algo lo usa
- **THEN** el resultado SHALL decir archivo fuera y objeto
  todavía presente, sin forzar y sin fingir éxito entero

# modelo Specification

## ADDED Requirements

### Requirement: Acciones sobre el grafo

Start, Stop y Restart de una tarjeta SHALL actuar solo sobre los
`.container` agrupados en ella, en secuencia, con resultado por
servicio: systemd tira de los recursos referenciados al arrancar y
podpot NO SHALL accionarlos por su cuenta. Un Stop de tarjeta NO
SHALL parar una red compartida con otra tarjeta ni tocar volúmenes
o imágenes referenciados. Las acciones individuales de servicio y
de recurso SHALL salir de su ficha, sobre la identidad del modelo.
Un fallo parcial SHALL decirse parcial, por servicio, sin resumirse
como éxito.

#### Scenario: Stop con recurso compartido

- **WHEN** se para una tarjeta que referencia una red compartida con
  otra
- **THEN** SHALL pararse solo sus contenedores y la red SHALL quedar
  viva

#### Scenario: Start no acciona el volumen

- **WHEN** se arranca una tarjeta que referencia un volumen
- **THEN** podpot SHALL accionar solo los contenedores y systemd
  tirará del volumen si hace falta

#### Scenario: Fallo parcial

- **WHEN** un servicio de la tarjeta falla al accionar y otro no
- **THEN** el resultado SHALL decir el desenlace de cada servicio y
  el conjunto SHALL decirse parcial

### Requirement: Bloqueos de acción con motivo

Lo bloqueado NO SHALL ejecutarse ni a medias y SHALL enseñar su
motivo: archivo con error, unidad no cargada o pendiente de
daemon-reload, conflicto de nombre, referencia rota, ambigua o no
soportada que impida actuar con seguridad, tarjeta propia protegida
para Stop y reautenticación necesaria para reiniciar la propia. En
una tarjeta, si un servicio está bloqueado NO SHALL accionarse
ninguno. Cada acción SHALL registrarse en el journal con actor,
tarjeta o recurso, acción y resultado por elemento, sin contenido
ni secretos.

#### Scenario: Tarjeta con un servicio bloqueado

- **WHEN** se acciona una tarjeta con un servicio en conflicto de
  nombre
- **THEN** ningún servicio SHALL accionarse y el motivo SHALL
  enseñarse por servicio

#### Scenario: Registro por elemento

- **WHEN** una acción de tarjeta termina, parcial o bloqueada
- **THEN** el journal SHALL llevar actor, tarjeta, acción y el
  resultado de cada servicio

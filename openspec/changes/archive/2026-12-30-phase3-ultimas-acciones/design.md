# Design

## Contexto

`registrar_accion` escribe un evento de tracing con actor
`sub`, acción, objetivo y resultado. El formato de salida
es el de texto de `tracing_subscriber::fmt`: en el journal
la entrada es una línea con hora, nivel, destino, mensaje
y campos. Leer eso de vuelta parseando campos con reglas
de comillas del formateador sería adivinanza, y la
decisión 11 del plan de fase 3 lo prohíbe en espíritu: el
registro gana campos estables y una marca inequívoca en
esta fase.

La unidad propia se conoce solo si el despliegue la
declara con `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`;
sin declaración no se adivina ninguna por nombre, como en
el resto de guardas. La identidad automática es fase 6.

## Decisiones

### Marca con payload estructurado en el mensaje

Cada entrada se emite como mensaje
`podpot-accion {json}` con `v`, `id`, `ts`, `actor`,
`action`, `target` y `result`, y conserva los campos de
tracing legibles para quien mire el journal a mano. El
parseo busca la marca y lee el primer valor JSON tras
ella con el deserializador en flujo, ignorando los campos
que sigan: no depende de comillas del formateador ni del
orden de campos. El JSON escapa cualquier objetivo, así
que una entrada es siempre una línea. Cambiar el formato
global de tracing a JSON se descarta: tocaría todos los
logs del proceso por una sola clase de evento.

El identificador es arranque del proceso en milisegundos
más secuencia: único entre reinicios sin persistencia y
llave de deduplicación al fusionar journal y memoria. La
hora viaja en el payload y manda sobre la del journal al
parsear; si faltara, se usa la de la entrada.

Las entradas anteriores a la marca no se parsean. La
vista enseña historia desde que el registro lleva marca;
parsear el formato viejo con reglas de comillas sería la
adivinanza que la decisión 11 quiere evitar, y se dice en
la guía.

### Ventana en memoria del proceso

La ventana vive en un estático del proceso, acotada a las
últimas 100 entradas, alimentada por el mismo punto que
emite al journal: lo que se registra se ve, sin segunda
vía que pueda divergir. No vive en el estado de la
aplicación porque `registrar_accion` lo llaman ejecutores
de trabajos y autenticación sin estado a mano en todos
los sitios, y el proceso es uno: la ventana es del
proceso, como el journal al que respalda. Reiniciar la
pierde y la fuente lo dice.

### Lectura del journal propio por el puerto

El puerto de journald gana leer la cola de una unidad sin
seguirla: `journalctl --output=json --no-pager` con
`--user-unit=` de la unidad propia declarada,
`--directory=` por directorio existente y `--lines=` con
el escaneo acotado a 2.000 entradas, plazo de 5 segundos
y salida acotada en bytes y por entrada como el lector
en vivo. De esas entradas solo cuentan las que llevan la
marca; las demás líneas de la unidad se descartan sin
enseñarse. Si entre 2.000 entradas de la unidad hay menos
de 100 acciones, la vista enseña las que haya: el escaneo
acotado se dice en la guía, no se pagina historial.

Sin directorios existentes, sin binario o con
`journalctl` saliendo con error, el desenlace es el
degradado de la casa: motivo y montaje exacto que falta,
como los logs de tarjeta. Sin unidad propia declarada no
hay qué unidad leer: degradado con ese motivo y sin
montaje que ofrecer, porque lo que falta es declarar la
identidad, no montar nada.

### Fusión sin duplicar y fuente dicha

La respuesta fusiona journal y ventana en memoria
deduplicando por identificador y ordena de más reciente a
más antigua, acotada a 100. La ventana aporta frescura:
una acción recién registrada puede no haber llegado aún
al archivo del journal cuando el panel pregunta. La
fuente dice `journal` cuando el journal se leyó —la
historia manda, la memoria solo rellena lo último— y
`memory` cuando no, con el estado degradado entero en la
respuesta. Una lista vacía con fuente en memoria no
finge que nunca pasó nada: dice desde cuándo se mira.

### Qué se registra de autenticación

- Callback correcto sin step-up: `login` con resultado
  `ok`. Con step-up: `reauth` con resultado `ok`, porque
  no es un inicio nuevo y mezclarlos ensuciaría la vista.
- Callback con identidad fuera de la lista permitida:
  `login` con resultado `denied` y el `sub` como actor.
  Sin email ni grupos, como el resto del registro.
- Gate con sesión fuera de la lista actual: `login` con
  resultado `denied`. La respuesta borra la cookie, así
  que un navegador no repite en bucle; un cliente que
  insista deja constancia, que es lo que un registro de
  denegaciones debe hacer.
- Refresco con identidad ya no permitida: `login` con
  resultado `denied`, en el mismo gesto que revoca.
- Cierre con cookie que verifica: `logout` con resultado
  `ok` y su `sub`, haya o no `jti`. Cierre sin cookie o
  con cookie inválida: no se registra. No hubo sesión que
  cerrar, la ruta es pública e idempotente, y registrar
  cada llamada anónima dejaría que cualquiera llenara la
  ventana y el journal de ruido.
- Step-up con otro usuario o sin `auth_time` fresco: no
  entra en esta fase. Son rechazos del intento, no
  denegaciones por lista permitida, y ya se registran como
  aviso en el journal sin marca de acción.

En loopback sin sesión las acciones se registran con
actor `sin-sesion`, como hasta hoy, y la vista se atiende
igual: la ruta es de negocio y el gate solo existe en
modo OIDC.

### Ruta y vista

`GET /api/v1/actions` en lecturas, tras el gate, con la
envoltura de la casa: fuente, estado del journal y lista.
Sin parámetros: ni filtros ni paginación, que esto no es
un buscador de auditoría. La vista vive en su zona de la
pantalla principal, bajo el panel de tarjetas, con
refresco manual y al terminar acciones de la sesión; sin
sondeo, porque cada lectura lanza `journalctl` y nadie
necesita la lista moviéndose sola. Acción y resultado se
traducen a lenguaje llano en el panel con caída al código
crudo si es desconocido, como las etiquetas de trabajo.

# Proposal

## Why

El registro de acciones se escribe en el journal de podpot
desde la fase 0 y ahí se queda: el panel no enseña las
últimas acciones y el registro está incompleto frente a la
especificación, porque inicio y cierre de sesión y las
denegaciones por lista permitida no pasan por
`registrar_accion`. Es el PR 6 de la fase 3, sobre el
puerto de journald del PR 1: sin vista, saber quién hizo
qué exige salir a `journalctl` en la máquina.

## What Changes

- El registro gana campos estables y una marca inequívoca
  para leerse de vuelta sin adivinanza: cada entrada lleva
  identificador único, hora, actor, acción, objetivo y
  resultado en un payload estructurado tras la marca
  `podpot-accion`, además de los campos legibles de
  tracing que ya tenía. Nunca contenido editado, secretos,
  credenciales, email ni grupos: qué archivo, no qué
  llevaba dentro.
- Registro completo: a las acciones ya registradas
  —arrancar, parar, reiniciar, Down, Build, Update, crear,
  editar, restaurar, mover, renombrar, borrar, cancelar
  trabajo— se suman inicio de sesión, reautenticación,
  cierre de sesión con sesión real y denegaciones por
  lista permitida en el callback, en el gate y en el
  refresco. Un cierre sin sesión o con cookie inválida no
  se registra: no hubo sesión que cerrar y registrarlo
  sería ruido que cualquiera puede fabricar.
- Ventana en memoria de las últimas 100 acciones desde el
  arranque del proceso, alimentada por el mismo registro:
  es el respaldo etiquetado cuando el journal no se
  alcanza y la frescura de lo recién hecho cuando sí.
- Lectura de últimas acciones desde el journal de la
  unidad propia declarada, por el puerto de journald del
  PR 1, acotada en líneas escaneadas, plazo y tamaño, y
  fusionada con la ventana en memoria sin duplicar por
  identificador. Sin unidad propia declarada o sin journal
  alcanzable, la respuesta dice la fuente en memoria, el
  motivo y el montaje exacto que falta si falta uno: no
  se finge historia completa ni una lista vacía.
- `GET /api/v1/actions` tras el gate, acotada a las
  últimas 100, sin filtros: últimas acciones y nada más,
  no un buscador de auditoría.
- Vista en el panel en su zona de la pantalla principal:
  hora, actor, acción, objetivo y resultado de cada
  entrada, con la fuente dicha y el degradado con su
  montaje cuando el journal no se alcanza. En móvil la
  lista se lee entera, sin esconder acciones críticas.

## Capabilities

### New Capabilities

- Ninguna: últimas acciones nace dentro de los registros,
  la autenticación, la superficie API y la interfaz que
  ya existen.

### Modified Capabilities

- `registros`: marca y campos estables del registro de
  acciones, ventana en memoria y lectura del journal
  propio con respaldo etiquetado.
- `autenticacion`: inicio, reautenticación, cierre y
  denegaciones por lista permitida en el registro de
  acciones.
- `api-shell`: ruta de últimas acciones tras el gate,
  acotada a 100 y con la fuente y el degradado dichos.
- `ui`: zona de últimas acciones en la pantalla
  principal con hora, actor, acción, objetivo, resultado
  y fuente.

## Impact

- Backend: módulo de acciones con la ventana y el parseo
  de la marca, lectura de cola de una unidad en el puerto
  de journald con su doble, registro desde autenticación
  y ruta nueva; sin dependencias nuevas ni base de datos.
- Frontend: tipos y cliente de últimas acciones, zona en
  la pantalla principal y refresco al terminar acciones
  de la sesión.
- Fuera, con su fase: webhook y cierre de la fase 3 en el
  PR 7; limpieza y terminal en la fase 4 —su registro
  quedará preparado por este mecanismo, sin adelantarlas—;
  Ajustes y gobierno de actualizaciones en la fase 5. Las
  entradas anteriores a la marca no se parsean: la vista
  enseña desde que el registro lleva marca, y se dice.

# Proposal

## Why

Las fases 0 a 5 construyeron el producto entero sobre un
ejemplo con montajes mínimos dentro de HOME que fueron
creciendo por necesidad. Con mínimos, un archivo
referenciado repartido por HOME —un `.env` junto a otro
proyecto, un Containerfile en otro directorio— queda no
accesible, justo lo que Lorenzo corrigió en el grill al
cerrar HOME completo y sockets. Este PR 1 de la fase 6
retira el andamio: el Quadlet de ejemplo pasa a ser el
despliegue cerrado, con montajes exactos, degradados
dichos por pieza ausente y guía de despliegue como
puerta. El gobierno fino de SELinux y del generador, la
identidad propia automática, la publicación y el
bilingüismo quedan para los PR siguientes de la fase.

## What Changes

- Ejemplo reescrito: `Volume=%h:%h` HOME completo en
  escritura en la misma ruta dentro y fuera,
  `Volume=%t:%t` ejecución completa —bus y socket—,
  journal en solo lectura, generador del anfitrión y
  zona horaria comentados como hoy, fuera los montajes
  mínimos de dentro de HOME —Quadlets, copias, ajustes,
  estado y drop-ins—, cada montaje explicado con su
  porqué y su riesgo, `keep-id`, sin privilegiado y sin
  red del anfitrión, y la cerradura de exposición
  intacta.
- Sin reetiquetado SELinux por defecto: el ejemplo no
  lleva `:Z` ni `:z`, y la guía dice qué pasa en Fedora
  y derivados y qué salida tiene quien lo necesite, sin
  recomendar desactivar SELinux. El diagnóstico fino es
  el PR 2.
- Guía nueva `docs/despliegue.md` como puerta:
  instalación paso a paso, qué monta cada línea y por
  qué, referencia fuera de HOME con montaje añadido a
  mano, qué degrada si falta cada pieza con su remedio
  exacto y el riesgo de HOME completo más socket dicho
  sin suavizar. La guía de migración de la fase 0 queda
  como histórico enlazado.
- Degradados que nombraban montajes mínimos —ajustes,
  estado y hora del temporizador— actualizados a la
  ruta que falta de verdad: el montaje de HOME completo.
  Sin fabricar casa efímera y sin fingir capacidad.
- Tarjeta propia protegida verificada contra el ejemplo
  completo: identidad declarada, Restart y Update con
  aviso de corte y su Quadlet editable sin aplicar hasta
  el reinicio. La identidad automática es el PR 2.
- README EN/ES y `AGENTS.md` moviendo el despliegue
  completo a hecho en este PR solo en lo que el ejemplo
  y la guía cumplen, sin vender SELinux probado,
  bilingüismo ni release.
- Guardas de publicación del ejemplo completo: HOME
  presente, mínimos retirados, `keep-id` y sin
  privilegiado ni red del anfitrión, guía presente y
  enlazada, con prueba negativa.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `deploy`: el despliegue de referencia monta HOME
  completo y sockets en vez de directorios mínimos, el
  ejemplo deja de prohibir HOME completo y pasa a
  exigirlo, y los montajes mínimos de ajustes, estado y
  drop-ins se retiran como requisito porque HOME ya los
  trae.

## Impact

- Ejemplo, guía nueva, textos de degradado de ajustes,
  estado y temporizador con sus tests, documentación de
  ajustes, temporizador y editor en lo que nombraba
  montajes mínimos, README, `AGENTS.md`, plan del repo
  y comprobación de publicación. Sin API nueva, sin
  frontend de producto y sin workflows.
- Fuera, con su PR: generador detectado con versión,
  SELinux fino e identidad propia automática PR 2;
  publicación preparada y botón de versión PR 3;
  bilingüismo PR 4 a 6; cierre PR 7.
- Puerta de release abierta, sin excepción: ejemplo
  completo probado en la máquina de Lorenzo —`%h` y
  `%t` expandiendo HOME entero, referenciados repartidos
  por HOME editables, generador montado contra su Podman
  real, journal montado leído de verdad, consumo y
  terminal contra su Podman real, limpieza sin tocar lo
  referenciado en su casa, ajustes persistidos en su
  HOME, webhook contra su receptor, política con
  etiqueta efectiva tras recrear, temporizador contra
  su systemd real, comprobación contra sus registros,
  actualización global y vuelta atrás contra su Podman
  real y limpieza sin ofrecer la anterior protegida—,
  ligereza medida allí en reposo, mirando, con la
  periódica armada, durante una comprobación y con
  vigilancia en ventana, tabla de `docs/ligereza.md`
  rellenada y aprobación expresa antes de `main` o
  release.

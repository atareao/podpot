# Design

## Contexto

El ejemplo actual monta cinco directorios de dentro de
HOME —Quadlets, copias previas, ajustes, estado y
drop-ins del temporizador— más la ejecución completa, y
lleva comentados generador, journal y zona horaria. Los
degradados de ajustes, estado y hora nombran esos
montajes mínimos como remedio. La decisión 1 del plan de
la fase 6 fija los montajes exactos del despliegue
completo y la 2 el trato de SELinux en este PR: sin
reetiquetado por defecto y dicho en la guía, con el
diagnóstico fino en el PR 2.

## Decisiones

- **Montajes exactos de la decisión 1.** `Volume=%h:%h`
  y `Volume=%t:%t` activos; journal volátil y persistente,
  generador por distribución y `/etc/localtime`
  comentados en solo lectura como hoy. Fuera los cinco
  mínimos de dentro de HOME. `Environment=HOME=%h` se
  queda para que las rutas resueltas coincidan dentro y
  fuera. Sin `:Z` ni `:z`: reetiquetar HOME entero es
  destructivo para el resto del sistema.
- **El remedio degradado nombra HOME.** Sin HOME
  alcanzable, ajustes, estado y hora degradan enseñando
  `Volume=%h:%h`, la ruta que falta de verdad, en vez
  del subdirectorio mínimo que el ejemplo ya no trae.
  Si la ruta resuelta no cuelga de un HOME reconocible
  —XDG absoluto en otro sitio—, el remedio sigue siendo
  el montaje exacto de ese directorio, porque es la
  verdad de ese despliegue. Sin fabricar casa efímera:
  la disciplina de no crear directorios sin padre
  escribible no cambia.
- **La frontera real se dice, no se vende el montaje.**
  HOME en escritura más socket de Podman es, en la
  práctica, actuar como el usuario rootless; la
  cerradura es ese usuario más OIDC con lista permitida
  corta tratada como administradores totales. Ejemplo y
  guía lo dicen sin suavizar, y ninguna línea presenta
  HOME completo como inocuo por ser el despliegue
  cerrado.
- **Referencia fuera de HOME, montaje a mano.** La
  interfaz ya enseña el montaje exacto del padre cuando
  ni él existe en el disco visible; ejemplo y guía
  dicen que una referencia en `/srv` o `/mnt` necesita
  su `Volume=` añadido a mano en el Quadlet de podpot.
  No se monta nada fuera de HOME por defecto.
- **Guía nueva como puerta, migración como histórico.**
  `docs/despliegue.md` sustituye a la guía de migración
  de la fase 0 como puerta de instalación; la de
  migración se queda enlazada como histórico de su fase,
  sin reescribirla como si describiera el despliegue de
  hoy.
- **Guardas que invierten, no que se apilan.** La guarda
  que prohibía HOME completo en el ejemplo y las que
  exigían los montajes mínimos se retiran o se
  reescriben; dejarlas haría imposible el estado que
  este PR declara. La que prohíbe vender la fase 6 como
  hecha se acota a bilingüismo, cierre de fase y
  release: el despliegue completo sí es hecho de este
  PR y venderlo como pendiente pasa a ser el fallo.
- **Hueco: la variable de copias se queda.** El ejemplo
  conserva `PODPOT_BACKUP_DIR` apuntando a su ruta de
  siempre dentro de HOME: HOME completo ya la trae y
  quitar la variable cambiaría dónde caen las copias en
  despliegues que la hereden del ejemplo viejo. Queda
  escrito en el ejemplo que vive dentro de HOME y no
  necesita montaje propio.

# podpot

[English](README.md)

Panel web para gestionar **Quadlets de Podman** de la instancia rootless de
systemd de usuario.

Backend en **Rust + Axum** (`backend/`), frontend en **React + Ant Design**
(`frontend/`). Habla con systemd por **D-Bus** (`org.freedesktop.systemd1`).

## Estado actual, sin humo

Lo que podpot es hoy:

- Un panel rootless para unidades Quadlet ya generadas por systemd, agrupadas
  por prefijo de nombre y `groups.toml`.
- Creación, edición y borrado tipados de Quadlets, acciones de arranque,
  parada y reinicio, y estado en vivo por SSE.
- Registros desde la API de Podman e inicio de sesión OIDC genérico.

Lo que podpot **todavía no es**: tarjetas agrupadas por la etiqueta
`podpot.stack`, recursos compartidos sin dueña, zona de externos, editor
seguro, Down, Build, Update, auto-update nativo gobernado, gráficas de
consumo, terminal ni limpieza protegida por referencias. Ese modelo está
especificado y se construye por fases; la fase 0 (seguridad y publicación) va
primero. Ver `plans/PLAN-032.md`.

## Avisos antes de ejecutarlo

- **La cerradura de exposición se exige al arrancar.** Sin OIDC podpot solo
  arranca en loopback (`127.0.0.0/8`, `::1`). Escuchar en cualquier otro
  sitio —incluido el `0.0.0.0` de dentro de un contenedor, aunque el puerto
  se publique solo en el loopback del anfitrión— exige OIDC completo, lista
  permitida no vacía (`PODPOT_ALLOWED_USERS` o `PODPOT_ALLOWED_GROUPS`),
  hosts permitidos (`PODPOT_ALLOWED_HOSTS`), redirect HTTPS y los dos
  secretos montados como archivos (`PODPOT_OIDC_CLIENT_SECRET_FILE`,
  `PODPOT_SECRET_FILE`); los secretos por entorno se rechazan fuera de
  loopback.
- **Autenticarse no basta.** La lista permitida se aplica al entrar y se
  revalida en cada petición: se coincide por `sub` exacto, por email
  verificado o por grupo (scopes `openid email groups`). Si tu proveedor
  deja desmarcar el scope `groups` y tu lista es solo de grupos,
  desmarcarlo significa no entrar: concede el scope o usa lista por
  usuario. La sesión dura 7 días, con renovación deslizante en las últimas
  24 horas; cerrar sesión la invalida en el servidor mientras el proceso
  vive. No hay roles: todos los permitidos pueden todo. La fase 0 aún no
  está cerrada (queda el ejemplo Quadlet), así que no despliegues un
  estado intermedio como si lo estuviera.
- **La superficie HTTP está endurecida.** Toda petición exige un `Host`
  permitido (`PODPOT_ALLOWED_HOSTS` o loopback); las mutaciones exigen
  la cabecera `x-podpot-request: 1`, así que los clientes API que
  mutaban solo con cookie tienen que añadirla; un `Origin` ajeno en
  mutaciones y SSE se rechaza; las respuestas llevan CSP restrictiva y
  cabeceras de seguridad (HSTS solo con redirect HTTPS); el cuerpo de
  la API se acota a 1 MiB; y la salud pública solo dice estado y modo
  de autenticación. Un proxy inverso tiene que preservar el `Host`
  público, declarado en `PODPOT_ALLOWED_HOSTS`.
- Durante la fase 0 **no hay vía de despliegue soportada** hasta que llegue el
  ejemplo Quadlet. El desarrollo local en loopback es la vía segura.
- **Las acciones delicadas vuelven a preguntar.** Editar o borrar una
  Quadlet y reiniciar la unidad propia declarada exigen una autenticación
  de 15 minutos o menos; si no, la API contesta `403 reauth_required` y el
  panel te lleva a reautenticarte (`prompt=login`, `max_age=0`) con retorno
  local validado. La acción nunca se reejecuta sola: la confirmas de
  nuevo. Crear, arrancar, parar y reiniciar unidades ordinarias no piden.
- **El formulario tipado ya no pierde claves en silencio.** Si el archivo
  actual difiere del render canónico de los campos modelados —comentarios,
  claves desconocidas, secciones ajenas, formato no canónico— la edición
  se bloquea con `409 unmodelled_content` y el archivo queda intacto.
  Edita esos archivos fuera del panel hasta que llegue el editor seguro.
- **Declara la identidad propia** con `PODPOT_SELF_UNIT` y
  `PODPOT_SELF_QUADLET` a la vez (declarar solo una es error de arranque).
  Su unidad no se puede parar y su Quadlet no se edita ni se borra desde
  el panel (`403 protected_unit`); reiniciarla pide reautenticación. Sin
  declaración, podpot no adivina por nombre.
- Acciones y logs solo sobre Quadlets reconocidas: lo demás es
  `404 unit_not_found`, aunque systemd conozca la unidad. El backend fake
  (`PODPOT_SYSTEMD=fake`) solo existe en debug y tests; un binario release
  se niega a arrancar con él.

## Desarrollo

El `.justfile` es el punto de entrada: `just --list`. Las puertas de calidad
replican el CI: `just check-all` para backend y frontend,
`just publication-check` para la línea base de publicación. Las convenciones
viven en [AGENTS.md](AGENTS.md) y [GIT_FLOW.md](GIT_FLOW.md).

## Licencia

[MIT](LICENSE), Lorenzo Carbonell, 2026.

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
especificado y se construye por fases; la fase 0 (seguridad y publicación)
está cerrada y el modelo nuevo viene después. Ver
`plans/PLAN-032-ARCHIVED.md`.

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
  vive. No hay roles: todos los permitidos pueden todo.
- **La superficie HTTP está endurecida.** Toda petición exige un `Host`
  permitido (`PODPOT_ALLOWED_HOSTS` o loopback); las mutaciones exigen
  la cabecera `x-podpot-request: 1`, así que los clientes API que
  mutaban solo con cookie tienen que añadirla; un `Origin` ajeno en
  mutaciones y SSE se rechaza; las respuestas llevan CSP restrictiva y
  cabeceras de seguridad (HSTS solo con redirect HTTPS); el cuerpo de
  la API se acota a 1 MiB; y la salud pública solo dice estado y modo
  de autenticación. Un proxy inverso tiene que preservar el `Host`
  público, declarado en `PODPOT_ALLOWED_HOSTS`.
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

## Despliegue

La única vía documentada de despliegue es el Quadlet propio de podpot:
[`examples/podpot.container`](examples/podpot.container). Cópialo a
`~/.config/containers/systemd/podpot.container`, sustituye todos los
valores de ejemplo (issuer, client ID, redirect, lista permitida, hosts),
crea los dos secretos de Podman que monta como archivos y recarga el
gestor de usuario:

```sh
podman secret create podpot-oidc-client-secret -
podman secret create podpot-session-secret -
systemctl --user daemon-reload
systemctl --user start podpot.service
```

Dentro del contenedor podpot escucha en `0.0.0.0:8080`, así que OIDC
completo es obligatorio aunque el ejemplo publique el puerto solo en
`127.0.0.1` para tu proxy inverso. El proxy debe preservar el `Host`
público declarado en `PODPOT_ALLOWED_HOSTS`; publicar en una IP de VPN es
decisión tuya y no apaga OIDC. Fija una versión o un digest de imagen en
producción y actualiza a mano; podpot no se autoactualiza a sí mismo. El
socket de Podman montado equivale en la práctica a actuar como tu
usuario rootless, y por eso la lista permitida no es opcional.

¿Vienes de compose, SQLite u OIDC opcional? La guía de migración es
[`docs/migracion-fase-0.md`](docs/migracion-fase-0.md): parar el
despliegue viejo, fuera `DATABASE_URL`, crear los secretos, registrar el
redirect HTTPS exacto y esperar nuevo login y cabecera CSRF en clientes
API. La ligereza se mide y se publica, no se promete:
[`docs/ligereza.md`](docs/ligereza.md) guarda el método y la tabla de
línea base.

## Desarrollo

El desarrollo local en loopback no necesita OIDC: `just dev` para el
backend y `just ui-dev` para el panel. Todo lo que escuche fuera de
loopback exige la cerradura completa descrita arriba.

El `.justfile` es el punto de entrada: `just --list`. Las puertas de calidad
replican el CI: `just check-all` para backend y frontend,
`just publication-check` para la línea base de publicación. Las convenciones
viven en [AGENTS.md](AGENTS.md) y [GIT_FLOW.md](GIT_FLOW.md).

## Licencia

[MIT](LICENSE), Lorenzo Carbonell, 2026.

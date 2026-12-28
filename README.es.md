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
  está cerrada (quedan reautenticación delicada y el ejemplo Quadlet),
  así que no despliegues un estado intermedio como si lo estuviera.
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
- Editar desde el formulario tipado puede perder claves que el formulario no
  modela, hasta que entre la guarda prevista en la fase 0. Todavía no edites
  desde el panel archivos con claves ajenas al formulario.
- Podpot todavía no se reconoce a sí mismo de forma completa: no pares ni
  borres su propia unidad desde el panel.

## Desarrollo

El `.justfile` es el punto de entrada: `just --list`. Las puertas de calidad
replican el CI: `just check-all` para backend y frontend,
`just publication-check` para la línea base de publicación. Las convenciones
viven en [AGENTS.md](AGENTS.md) y [GIT_FLOW.md](GIT_FLOW.md).

## Licencia

[MIT](LICENSE), Lorenzo Carbonell, 2026.

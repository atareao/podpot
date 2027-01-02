# Migración a la fase 0 de podpot

*Nota de archivo: documento histórico o interno conservado solo en español. Las guías vivas están en español e inglés; esta no se finge bilingüe.*

*Histórico de la fase 0. La puerta de instalación vigente
es [`docs/despliegue.md`](despliegue.md), con el despliegue
completo de HOME entero y sockets; esta guía se conserva
para quien venga de compose, SQLite u OIDC opcional.*

Guía para pasar de un despliegue anterior —compose, SQLite y OIDC
opcional— al despliegue de la fase 0: contenedor rootless con su propio
Quadlet, OIDC genérico obligatorio fuera de loopback con lista permitida,
secretos montados como archivos y sin base de datos.

Es un cambio rompiente a propósito. Un despliegue viejo que conserve
`DATABASE_URL`, secretos por entorno fuera de loopback u OIDC sin lista
permitida **no arranca** con el binario nuevo, y el error nombra la
variable que sobra o que falta. No es un fallo: es la cerradura.

## 1. Para el despliegue viejo antes de tocar nada

Para el contenedor o la unidad que tengas, y no cambies configuración con
el panel en marcha. Si venías de compose, ese archivo queda como historia:
compose ya no es vía soportada, y un compose viejo que publique el panel
sin OIDC es inseguro aunque siga funcionando en tu red.

## 2. Retira `DATABASE_URL` y el volumen de SQLite

- Quita `DATABASE_URL` de la configuración. Si sigue definida, podpot no
  arranca y el error la nombra sin publicar su valor.
- El volumen o directorio de datos viejo **no se borra automáticamente** y
  podpot ya no lo toca. Solo contenía registros de creaciones y
  operaciones, una tabla de ajustes muerta y una tabla de acciones sin uso
  productivo. Archívalo o bórralo a mano cuando quieras; no hay migración
  de datos porque no hay datos que migrar.
- El registro de acciones vive ahora en el journal de la unidad, con
  actor, acción, objetivo y resultado. Nunca contenido editado ni
  secretos.

## 3. Crea los secretos de Podman

Dos secretos, montados como archivos dentro del contenedor. No los
escribas en el Quadlet ni los pases como variables de entorno: fuera de
loopback, los secretos por entorno se rechazan al arrancar.

Léelos de la entrada estándar para que no queden en el historial del
shell:

```sh
podman secret create podpot-oidc-client-secret -
podman secret create podpot-session-secret -
```

- `podpot-oidc-client-secret`: el secreto de cliente que te dé tu
  proveedor OIDC.
- `podpot-session-secret`: un secreto de firma de sesión inventado por ti,
  de **32 bytes como mínimo**. Generarlo con una herramienta de
  aleatoriedad y pegarlo en la entrada estándar es suficiente; si lo
  cambias, todas las sesiones vivas dejan de valer.

## 4. Registra el cliente en tu proveedor OIDC

OIDC genérico: PocketID o cualquier proveedor que hable OIDC. Registra un
cliente con:

- Redirect exacto, en HTTPS y con la ruta de callback:
  `https://podpot.example.com/api/v1/auth/callback`, sustituyendo el host
  por el tuyo. Tiene que coincidir carácter a carácter con
  `PODPOT_OIDC_REDIRECT_URL` y su host debe estar en
  `PODPOT_ALLOWED_HOSTS`.
- Scopes `openid email groups`. Si tu lista permitida es por grupos y el
  proveedor deja desmarcar el scope `groups`, desmarcarlo significa no
  entrar: concede el scope o usa lista por usuario.
- Reautenticación real: las acciones delicadas piden `prompt=login` con
  `max_age=0` y exigen un `auth_time` fresco. Si tu proveedor no lo
  devuelve, esas acciones quedan bloqueadas. Falla cerrado, a propósito.

## 5. Rellena lista permitida y hosts

Autenticarse no basta. Declara quién entra:

- `PODPOT_ALLOWED_USERS`: usuarios separados por comas. Se coincide por
  `sub` exacto, o por email solo si el proveedor lo verifica
  (`email_verified`). Si tu proveedor no verifica el email, usa el `sub`.
- `PODPOT_ALLOWED_GROUPS`: grupos separados por comas, coincidencia
  exacta con el claim `groups`.
- Una de las dos, o las dos. Sin lista no hay arranque en modo OIDC, ni
  siquiera en loopback. No hay comodín que deje entrar a todo el mundo y
  no hay roles: todos los permitidos pueden todo.
- `PODPOT_ALLOWED_HOSTS`: el host que ve el navegador, con puerto si el
  navegador lo usa. Sin esquema, sin ruta y sin comodines. El healthcheck
  por loopback sigue pasando aunque el host público sea otro.

## 6. Copia el ejemplo Quadlet y sustituye los valores

```sh
cp examples/podpot.container ~/.config/containers/systemd/podpot.container
```

Sustituye issuer, client ID, redirect, lista permitida y hosts por los
tuyos. El ejemplo publica el puerto solo en `127.0.0.1:8080` y escucha en
`0.0.0.0:8080` dentro del contenedor, así que OIDC completo es obligatorio
aunque la publicación sea loopback: el proceso no puede saber cómo se
publicó el puerto y no hay variable de confianza que lo declare seguro.

Fija una versión o un digest de imagen en producción en vez de `latest` y
actualiza a mano. Podpot no se autoactualiza a sí mismo por defecto.

Requisitos del anfitrión: Podman rootless con Quadlet, systemd de usuario
con linger activo si quieres que el panel exista sin sesión abierta, y el
directorio `~/.config/containers/systemd` creado. La imagen corre con el
uid del anfitrión gracias a `UserNS=keep-id`; sin él, el bus de usuario
montado existe pero no responde.

## 7. Proxy inverso, VPN o desarrollo local

Tres caminos, sin mezclar:

- **Proxy inverso (el del ejemplo):** publica podpot solo en loopback,
  termina TLS en el proxy y **preserva el Host público**, que es el que
  declaras en `PODPOT_ALLOWED_HOSTS`. Un proxy que reescriba el Host rompe
  el acceso hasta corregir proxy o lista.
- **VPN con HTTPS:** publica el puerto en la IP de tu VPN si quieres,
  sabiendo que eso no apaga OIDC ni la lista permitida. La red es defensa
  en profundidad, no la cerradura.
- **Desarrollo local sin OIDC:** solo en loopback, con `just dev` y el
  panel en Vite. En cuanto el bind sale de loopback, la cerradura entera
  es obligatoria.

El socket de Podman montado en el contenedor equivale en la práctica a
actuar como tu usuario rootless: quien comprometa podpot puede lanzar
contenedores como tú. La frontera real es tu usuario rootless y OIDC con
lista permitida, no el montaje.

## 8. Arranca y comprueba

```sh
systemctl --user daemon-reload
systemctl --user start podpot.service
curl -fsS http://127.0.0.1:8080/api/v1/health
```

La salud responde solo estado y modo de autenticación. El panel exige
login; con una identidad autenticada pero fuera de la lista, el proveedor
autentica y podpot deniega sin enseñar la lista.

Si la unidad no arranca, el journal dice qué variable falta o sobra, sin
valores de secreto:

```sh
journalctl --user -u podpot.service
```

## 9. Lo que cambia para quien ya lo usaba

- **Nuevo login para todo el mundo.** La forma de los claims de sesión
  cambió —grupos, email verificado y `auth_time`— y las cookies antiguas
  dejan de valer. La sesión nueva dura 7 días, renovable en sus últimas
  24 horas.
- **Clientes API caseros:** las mutaciones exigen la cabecera
  `x-podpot-request: 1`, además de cookie y Host permitido. Sin ella,
  `403` y no se ejecuta nada. El logout también la exige.
- **Acciones delicadas:** editar o borrar una Quadlet y reiniciar la
  unidad propia piden autenticación de 15 minutos o menos. La acción no
  se reejecuta sola tras reautenticar: la confirmas de nuevo.
- **Editar archivos con claves ajenas al formulario** se bloquea con
  `409 unmodelled_content` y el archivo queda intacto, en vez de perder
  comentarios y claves en silencio. Edítalos fuera del panel hasta el
  editor seguro de la fase 2.
- **La unidad propia declarada** en el ejemplo no se para ni se edita o
  borra desde el panel. Sin declaración, podpot no adivina por nombre.
- **Cerrar sesión** invalida en el servidor mientras el proceso vive. Sin
  base de datos, una cookie capturada antes del logout podría volver a
  valer tras reiniciar podpot si aún no caducó; es un riesgo residual
  conocido de esta fase, no un descuido.

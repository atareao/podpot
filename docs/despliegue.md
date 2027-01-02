# Despliegue de podpot

[English](despliegue.en.md)

Guía de instalación del despliegue especificado completo:
contenedor rootless con su propio Quadlet, HOME completo
en escritura y en la misma ruta dentro y fuera, bus de
usuario de systemd y socket de Podman por el directorio
de ejecución, journal en solo lectura, generador del
anfitrión, `keep-id`, sin modo privilegiado y sin red del
anfitrión. Es la única vía documentada; compose no es vía
vigente. La migración desde un despliegue anterior a la
fase 0 sigue en
[`docs/migracion-fase-0.md`](migracion-fase-0.md), como
histórico de su fase.

La puerta de release sigue abierta: este despliegue aún
tiene que probarse en una máquina real —que `%h` y `%t`
expanden HOME entero, que los referenciados repartidos
por HOME se editan, que el generador montado valida
contra el Podman real y que el journal montado se lee de
verdad— antes de cualquier release. Lo que esta guía
afirma es el despliegue cerrado y sus degradados; lo que
solo una máquina real puede probar se dice como tal.

## 1. Antes de copiar nada

- Podman 5.2 o superior y systemd de usuario, con linger
  activo para que tu usuario y su systemd existan sin
  sesión: `loginctl enable-linger`.
- Un proveedor OIDC genérico —PocketID o cualquier
  otro— con una aplicación para podpot y el redirect
  HTTPS exacto registrado, con la ruta
  `/api/v1/auth/callback`.
- Un proxy inverso con TLS delante que preserve el Host
  público: el ejemplo publica el puerto solo en
  `127.0.0.1` y dentro del contenedor podpot escucha en
  `0.0.0.0:8080`, así que OIDC completo es obligatorio
  aunque publiques solo en loopback. Publicar en loopback
  es defensa en profundidad, no una excusa para apagar la
  cerradura, y no hay variable de confianza que declare
  segura la publicación.

## 2. El riesgo, dicho sin suavizar

HOME completo en escritura más el socket de Podman es, en
la práctica, actuar como tu usuario rootless: quien entre
en el panel puede editar cualquier archivo referenciado
de tu HOME, secretos incluidos, y lanzar contenedores
como tú. El montaje no es la cerradura; la frontera real
es ese usuario más OIDC con lista permitida. Todos los
permitidos pueden todo, así que la lista permitida es una
lista de administradores totales: corta, por `sub` exacto
o por grupo, y el email solo autoriza si tu proveedor lo
verifica. Sin contraseña local de emergencia: si tu
proveedor OIDC cae, el panel espera y tus servicios
siguen corriendo. El socket de Podman no debe exponerse
jamás fuera de la máquina.

## 3. Instalación paso a paso

Copia el ejemplo a tu raíz de Quadlets y sustituye todos
los valores de ejemplo —issuer, client ID, redirect,
lista permitida y hosts—:

```sh
cp examples/podpot.container ~/.config/containers/systemd/podpot.container
```

Crea los dos secretos de Podman sin escribirlos en el
Quadlet ni en el historial del shell; el guion lee de la
entrada estándar y el de sesión pide mínimo 32 bytes:

```sh
podman secret create podpot-oidc-client-secret -
podman secret create podpot-session-secret -
```

Descomenta en el ejemplo los montajes comentados que tu
máquina tenga: el generador de tu distribución, los
directorios de journal que existan y la zona horaria. La
variable del generador solo hace falta si su ruta no es
una de las conocidas: sin declararla, podpot prueba las
rutas conocidas por distribución y dice cuál responde.
Recarga y arranca:

```sh
systemctl --user daemon-reload
systemctl --user start podpot.service
```

Fija una versión o un digest de la imagen en producción y
actualiza a mano; `latest` es solo el punto de partida
del ejemplo y podpot no se autoactualiza por defecto. La
imagen vive en GHCR con etiquetas por versión y
`latest`, solo amd64; hasta la primera release tras la
puerta puede que aún no exista en el registro. Registro,
versionado, botón de versión y vuelta atrás están en
[`docs/publicacion.md`](publicacion.md).

## 4. Qué monta cada línea y por qué

- `Volume=%h:%h` — HOME completo en escritura y en la
  misma ruta dentro y fuera. Los Quadlets de
  `~/.config/containers/systemd`, los archivos
  referenciados repartidos por HOME, las copias previas
  del editor, Ajustes en `~/.config/podpot`, el estado
  en `~/.local/state/podpot` y los drop-ins del
  temporizador viven ahí, y las rutas significan lo
  mismo en ambos lados. Por eso el ejemplo ya no lleva
  montajes mínimos de directorios de dentro de HOME:
  sobran y enseñaban un despliegue que no es el cerrado.
  `%h` es el HOME del usuario según systemd; si tu
  distribución no lo expande así, sustitúyelo por tu ruta
  real, igual dentro y fuera.
- `Volume=%t:%t` — el directorio de ejecución completo,
  `$XDG_RUNTIME_DIR`: trae el bus de systemd de usuario
  y el socket de Podman rootless. `%t` es ese directorio
  según systemd.
- `UserNS=keep-id` — imprescindible: sin él el bus
  montado existe pero no responde, porque el uid del
  contenedor debe coincidir con el del anfitrión. Sin
  modo privilegiado y sin red del anfitrión: no los
  añadas.
- Generador del anfitrión comentado, en solo lectura y
  en la misma ruta — es el juez que valida cada guardado
  con `--dryrun`, con la versión que realmente generará
  las unidades, y nunca uno empaquetado en la imagen.
  Sin `PODPOT_QUADLET_GENERATOR`, podpot prueba las rutas
  conocidas por distribución —el generador de usuario,
  el de sistema y el binario `quadlet` de Podman— y dice
  cuál responde en el volcado de arranque, en el editor y
  en la zona de despliegue de la pantalla principal. Con
  la variable declarada manda ella: si falta, no se cae a
  otra ruta en silencio y el degradado nombra el montaje
  exacto. Al arrancar se le pide la versión sin efectos y
  se enseña junto a la del servidor Podman leída por el
  socket; si difieren en mayor o menor, la zona avisa,
  porque un generador más nuevo puede validar claves que
  la recarga real salta en silencio y la unidad
  desaparece, y uno más viejo rechaza claves válidas y
  bloquea guardar. Si la versión no se puede leer se dice
  desconocida, sin inventar compatibilidad. Si el binario
  montado no corre dentro por librerías, el editor queda
  en solo lectura con el error y el montaje exacto: la
  salida es casar la distribución del anfitrión con la
  imagen base.
- Journal comentado, en solo lectura y en la misma ruta
  — volátil en `/run/log/journal` y persistente en
  `/var/log/journal`; descomenta los que existan. De ahí
  salen los logs por tarjeta, leídos con el `journalctl`
  de la imagen. El permiso de lectura depende de tu
  distribución: tu journal de usuario se lee con
  `keep-id`; el del sistema puede pedir grupo.
- `/etc/localtime` comentado en solo lectura — la zona
  horaria del sistema para la comprobación periódica.
- Secretos de Podman montados como archivos en
  `/run/secrets`: el secreto OIDC y el de sesión nunca
  van en claro en el Quadlet ni por entorno fuera de
  loopback.
- Identidad propia: la tarjeta de podpot se ve como
  cualquier otra, con estado, consumo y logs, pero Stop,
  Down y borrar quedan bloqueados con el motivo, Restart
  y Update avisan del corte y piden reautenticación
  reciente, y su Quadlet se edita validada sin aplicar
  hasta el siguiente reinicio. Se reconoce también sin
  declararla: el identificador del contenedor propio
  —de `/run/.containerenv` o del cgroup del proceso— se
  cruza con el inventario de Podman y la etiqueta de
  unidad, y el Quadlet se resuelve contra los archivos
  descubiertos. Lo declarado con `PODPOT_SELF_UNIT` y
  `PODPOT_SELF_QUADLET` sigue mandando si está —el
  ejemplo lo declara como salida en despliegues raros y
  como contraste— y la zona de despliegue dice cuál
  manda. Si declaración y detección se contradicen o la
  detección es ambigua, se protege la unión de
  candidatas y el conflicto se enseña: proteger de más
  un servicio es un inconveniente, proteger de menos la
  propia es parar el panel desde el panel. Sin señal se
  dice sin adivinar por nombre bonito ni por etiqueta de
  tarjeta, y la salida es declarar las dos variables.

Una referencia fuera de HOME —un `.env` en `/srv`, un
Containerfile en `/mnt`— necesita su montaje añadido a
mano en este Quadlet, en la misma ruta dentro y fuera.
La interfaz enseña la referencia no accesible con el
montaje exacto que falta; nada fuera de HOME se monta
por defecto.

## 5. Qué degrada si falta cada pieza

Ninguna capacidad se finge: cada montaje ausente degrada
dicho con su remedio exacto, y sin copia previa no hay
guardado.

- Sin HOME completo montado: ajustes, estado y hora del
  temporizador se enseñan en solo lectura enseñando el
  montaje `Volume=%h:%h` que falta, sin fabricar una casa
  efímera dentro del contenedor que finja persistir. Los
  Quadlets y referenciados de HOME quedan no accesibles
  con su montaje enseñado.
- Sin directorio de ejecución: systemd y Podman se
  enseñan degradados y dichos; el panel sirve el modelo
  con las capas marcadas, nunca con estados inventados.
- Sin generador alcanzable —ninguna ruta conocida
  montada, la declarada ausente o el montado sin correr
  dentro por librerías—: el editor de Quadlets queda en
  solo lectura y guardar se bloquea con el error y el
  montaje exacto; no hay una segunda verdad de
  validación propia. Los archivos referenciados sí se
  guardan, con copia, huella y atomicidad.
- Sin journal montado: los logs nacen degradados y
  dichos con el montaje que falta, sin volver a otra
  fuente que duplique líneas.
- Sin zona horaria montada: la hora diaria de la
  comprobación periódica puede caer en UTC y la página
  lo dice enseñando la zona aplicada.
- Sin OIDC completo, lista permitida, hosts o secretos
  por archivo: el proceso no arranca y el error nombra
  la variable que falta, sin abrir el listener.

## 6. SELinux, sin reetiquetado por defecto

El ejemplo no lleva `:Z` ni `:z`: reetiquetar HOME entero
es destructivo para el resto del sistema y el reetiquetado
compartido cambia contextos de archivos que otros
servicios usan. En Fedora y derivados, el contexto de
HOME y de los sockets puede denegar el acceso aunque las
rutas sean correctas, y el síntoma parece un permiso de
archivo corriente: directorios que no se pueden escribir,
logs degradados o un bus que no responde con todo montado.

El diagnóstico es comprobable en la zona de despliegue
de la pantalla principal: el modo se lee de
`/sys/fs/selinux/enforce` dentro del contenedor
—enforcing, permissive, no visible o desconocido— y se
enseña con su significado. Que el modo se lea no prueba
que no haya denegaciones: en enforcing, ante el síntoma
de arriba con las rutas correctas, la denegación real
está en el journal de auditoría de tu distribución y es
lo primero que mirar antes de tocar nada.

Qué salida tiene quien lo necesite, en orden: la
denegación real del journal de auditoría primero; si
existe un booleano de SELinux para el caso, ese antes
que reetiquetar; si hace falta reetiquetar, solo el
directorio concreto que lo pida y aceptando el cambio de
contexto, nunca HOME entero a ciegas; y si nada de eso
basta, una política local mínima para la denegación
concreta. No desactives SELinux ni lo pongas permisivo
como paso de instalación: eso apaga la protección de
toda la máquina para arreglar un panel. Lo que ninguna
guía puede prometer es que un único ejemplo sirva sin
ajuste en todas partes: qué está probado por
distribución se dice tras la prueba en máquina real de
la puerta de release, y hasta entonces lo no probado se
dice como tal.

## 7. Actualizar y volver atrás

Podpot se actualiza a mano: el botón *Comprobar versión
de podpot* de la página de actualizaciones pregunta al
registro solo al pulsar —sin aviso automático ni
telemetría— y enseña versión actual, digest que corre y
si hay versión nueva. Actualizar es descargar la imagen
nueva, fijar su versión o digest en el Quadlet propio y
reiniciar la unidad sabiendo que el panel se corta;
volver atrás es fijar la versión o el digest anterior y
reiniciar, por SSH si el panel no responde. El
procedimiento entero, con qué anotar antes y qué no
borrar hasta confirmar, está en
[`docs/publicacion.md`](publicacion.md).

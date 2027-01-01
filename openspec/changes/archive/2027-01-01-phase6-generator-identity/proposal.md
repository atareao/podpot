# Proposal

## Why

El PR 1 de la fase 6 dejó el despliegue completo en el
ejemplo, pero tres piezas frágiles siguen dependiendo de
elegir bien a mano y sin decirlo: el generador comentado
por distribución sin versión enseñada, SELinux solo
documentado en síntoma y salidas, y la identidad propia
solo declarada —si las variables faltan o mienten, la
protección de la propia depende de que el despliegue las
declare bien—. Este PR 2 las gobierna: generador del
anfitrión detectado con versión dicha y aviso si difiere
de la del servidor, diagnóstico SELinux comprobable sin
reetiquetar por defecto ni desactivarlo, e identidad
propia automática que falla hacia proteger.

## What Changes

- Generador gobernado: sin variable se prueban las rutas
  conocidas por distribución y se dice cuál responde en
  el volcado de arranque, en el estado del editor y en la
  zona de despliegue; con variable manda ella. Al
  arrancar se le pide la versión sin efectos (`-version`)
  y se enseña junto a la de Podman leída por el socket,
  con aviso si difieren en mayor o menor y desconocida
  dicha si no se puede leer, sin inventar compatibilidad.
  Sin generador alcanzable o con el montado sin correr
  dentro por librerías, editor en solo lectura y guardar
  bloqueado con el montaje exacto, como desde la fase 2.
  Ningún generador se empaqueta en la imagen.
- SELinux fino: el panel enseña el modo leído de
  `/sys/fs/selinux/enforce` —enforcing, permissive, no
  presente o desconocido— con el diagnóstico en llano, y
  la guía trata síntoma, denegación en el journal de
  auditoría y salidas en orden, sin reetiquetado por
  defecto y sin recomendar desactivar SELinux. Lo no
  probado por distribución se dice y entra en la puerta.
- Identidad propia automática: el contenedor propio se
  reconoce por su identificador —`/run/.containerenv` o
  el cgroup del proceso— cruzado con el inventario de
  Podman y la etiqueta `PODMAN_SYSTEMD_UNIT`, y su
  Quadlet se resuelve contra los archivos descubiertos.
  Lo declarado sigue mandando si está; lo automático
  cubre su ausencia y la zona de despliegue dice cuál
  manda. Si declaración y detección se contradicen o la
  detección es ambigua, se protege la unión de candidatas
  y el conflicto se enseña. Sin señal, degradado dicho
  sin adivinar por nombre.
- Zona de despliegue en la pantalla principal, sin
  página de administración nueva: generador y versión,
  versión de Podman y aviso si difieren, identidad
  propia declarada o detectada con su conflicto si lo
  hay, y SELinux con su modo y diagnóstico.
- Guía de despliegue, README EN/ES y `AGENTS.md` en
  estado hecho de este PR sin vender publicación ni
  bilingüismo; plan del repo al día y guardas de
  publicación con prueba negativa.

## Capabilities

### New Capabilities

- Ninguna.

### Modified Capabilities

- `deploy`: el generador deja de elegirse a mano sin
  decirlo, SELinux gana diagnóstico comprobable y la
  identidad propia deja de depender solo de declararla.
- `editor`: el estado del generador enseña versión y
  aviso de diferencia, y el degradado nombra el montaje
  exacto también cuando el montado no corre dentro.
- `modelo`: la instantánea resuelve la identidad propia
  declarada y detectada y protege la unión en conflicto.
- `api-shell`: lectura de despliegue tras el gate con
  generador, versiones, identidad y SELinux.
- `ui`: zona de despliegue en la principal sin página
  nueva.

## Impact

- Backend: módulo de despliegue con identidad resuelta y
  SELinux, sonda de versión del generador al arrancar,
  versión de Podman por el puerto de inventario con
  caché, instantánea con identidad resuelta y ruta de
  lectura de despliegue. Frontend: tipos, cliente y zona
  en la principal con tests. Documentación y guardas.
  Sin workflows y sin tocar publicación ni bilingüismo.
- Fuera, con su PR: publicación preparada y botón de
  versión PR 3; bilingüismo PR 4 a 6; cierre PR 7.
- Puerta de release abierta, sin excepción: generador
  de su distribución e identidad automática en su
  despliegue real, SELinux en su máquina y el resto de
  la puerta —ejemplo completo, ligereza medida, tabla
  rellenada y aprobación expresa— antes de `main` o
  release.

# Design

## Contexto

El generador ya se busca en rutas conocidas si la
variable no está, pero nadie dice cuál respondió, ni su
versión, ni si casa con el Podman que generará las
unidades en la recarga real. La identidad propia vive
solo en `PODPOT_SELF_UNIT` y `PODPOT_SELF_QUADLET`. Las
decisiones 2, 3 y 4 del plan de la fase 6 fijan el
trato: generador del anfitrión montado y no empaquetado
con detección y versión dicha, SELinux documentado y
diagnosticado sin reetiquetar a ciegas, e identidad
automática que falla hacia proteger.

## Decisiones

- **Sonda de versión al arrancar, sin efectos.** Si hay
  ruta que existe, se ejecuta una vez con `-version`,
  plazo corto y salida acotada. Versión leída se enseña;
  salida sin versión legible es desconocida dicha y el
  generador sigue disponible, porque un generador viejo
  puede rechazar la bandera y juzgar bien en `--dryrun`.
  Si no se puede ejecutar o el cargador dinámico lo
  tumba por librerías, no está alcanzable: guardar se
  bloquea con el error y el montaje exacto, y la salida
  es casar distribución e imagen base, dicho en la guía.
- **La declarada manda, la detección cubre.** Con
  `PODPOT_QUADLET_GENERATOR` no se cae a otra ruta en
  silencio si falta. Sin ella, la primera ruta conocida
  que existe y corre es la que valida, y se dice cuál.
  El degradado sin ninguna nombra los montajes exactos
  de las rutas conocidas en solo lectura.
- **Versión de Podman por el socket, con caché.** El
  puerto de inventario gana una lectura de versión
  —`GET /v1.40/version`— cacheada tras el primer éxito;
  un fallo no se cachea y la versión se dice desconocida
  sin tumbar nada. El aviso salta si mayor o menor
  difieren entre generador y servidor: un generador más
  nuevo puede validar claves que la recarga real salta
  en silencio y la unidad desaparece; uno más viejo
  rechaza claves válidas y bloquea guardar. Patch
  distinto no avisa.
- **Identidad por contenedor propio, no por nombre.** El
  identificador del contenedor propio sale de
  `/run/.containerenv` y, si no, del cgroup del proceso
  —`libpod-<id>.scope`—. Con él se busca en el
  inventario el contenedor cuyo id casa —completo o
  prefijo inequívoco— y su etiqueta
  `PODMAN_SYSTEMD_UNIT` da la unidad; el Quadlet se
  resuelve contra los archivos descubiertos cuya unidad
  esperada casa. Sin identificador, sin inventario, sin
  etiqueta o sin archivo que case no hay detección: se
  dice y no se adivina por nombre bonito ni por
  etiqueta de tarjeta.
- **Declarada manda, unión en conflicto.** Coinciden:
  protección plena dicha como declarada y detectada.
  Solo declarada o solo detectada: protección plena
  dicha como tal. Se contradicen o la detección casa
  con más de un archivo: se protege la unión de
  candidatas y el conflicto se enseña en la instantánea
  y en la zona de despliegue. Proteger de más un
  servicio es un inconveniente; proteger de menos la
  propia es parar el panel desde el panel. El journal
  de últimas acciones lee la unidad declarada si está y
  si no la detectada inequívoca; en conflicto sin
  declarada no se elige en silencio.
- **La instantánea resuelve y el estado recuerda.** Cada
  construcción del modelo resuelve la identidad contra
  el inventario de esa foto y protege en consecuencia;
  el estado compartido guarda la última resuelta para
  las guardas que no construyen foto —abrir el editor,
  últimas acciones—. Sin foto todavía manda lo
  declarado, como hoy.
- **SELinux leído, no supuesto.** El modo sale de
  `/sys/fs/selinux/enforce` si existe: `1` enforcing,
  `0` permissive, ausente no presente y cualquier otra
  cosa desconocido. La zona enseña el modo con el
  diagnóstico: síntoma que parece permiso corriente,
  denegación en el journal de auditoría y salidas en
  orden —booleano si existe, reetiquetar solo el
  directorio concreto aceptando el cambio de contexto,
  política local mínima—, nunca desactivar SELinux ni
  reetiquetar HOME entero. Que el modo se lea no prueba
  que no haya denegaciones: se dice.
- **Zona en la principal, sin página nueva.** Generador,
  versiones, identidad y SELinux viven en una zona de
  la pantalla principal alimentada por una lectura de
  despliegue tras el gate, que resuelve la identidad
  contra una foto fresca. Sin sondeo: se pide al montar
  y al refrescar la principal.
- **Hueco: rutas y campos en inglés, panel en español.**
  Como el resto del cable: `GET /api/v1/deployment`,
  `self_identity`, `generator`, `podman_version`,
  `version_warning` y `selinux`; la zona y la guía en
  español hasta el bilingüismo de los PR 4 a 6.
- **Hueco: el ejemplo sigue declarando la identidad.**
  Declararla sigue siendo la salida en despliegues
  raros y el contraste que caza el conflicto; el
  ejemplo la conserva y la guía dice que ya no es la
  única vía.

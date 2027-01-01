# Tasks

## 1. Change

- [x] 1.1 Change de OpenSpec antes que el código, con
  deltas de `deploy`, `editor`, `modelo`, `api-shell`
  y `ui`.

## 2. Generador gobernado

- [x] 2.1 Sonda de versión al arrancar con `-version`,
  plazo y salida acotados; desconocida dicha sin
  bloquear y no alcanzable con montaje exacto si no
  corre dentro.
- [x] 2.2 Versión de Podman por el puerto de inventario
  con caché tras el primer éxito y aviso si mayor o
  menor difieren del generador.
- [x] 2.3 Volcado de arranque y estado del editor
  diciendo qué generador responde y con qué versión.

## 3. Identidad propia automática y SELinux

- [x] 3.1 Identificador del contenedor propio desde
  `/run/.containerenv` o el cgroup, detección contra el
  inventario y la etiqueta de unidad, y Quadlet
  resuelto contra los archivos descubiertos.
- [x] 3.2 Resolución declarada, detectada, coincidente,
  contradictoria protegiendo la unión y ausente dicha
  sin adivinar, en la instantánea y en el estado.
- [x] 3.3 SELinux leído de `/sys/fs/selinux/enforce` con
  modo y diagnóstico sin reetiquetar por defecto.

## 4. Panel y documentación

- [x] 4.1 Lectura de despliegue tras el gate y zona en
  la principal con generador, versiones, identidad y
  SELinux, con tests.
- [x] 4.2 Guía de despliegue con SELinux fino, generador
  gobernado e identidad automática; README EN/ES y
  `AGENTS.md` en estado hecho de este PR.
- [x] 4.3 Plan del repo con el PR 2 hecho en local y el
  resto pendiente.

## 5. Guardas y cierre del PR

- [x] 5.1 Guardas de publicación del estado hecho con
  prueba negativa.
- [x] 5.2 Specs fundidas y change archivado.
- [ ] 5.3 Validación estricta del change con
  `openspec validate --strict` si la herramienta existe.

## 6. Verificación

- [x] 6.1 Formato, clippy y tests de librería sin el
  bloque lento; `git diff --check`; publicación en
  verde con prueba negativa hecha y revertida; frontend
  y resto en CI.

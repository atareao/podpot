# Design

## Decisiones

- Sin base de datos: el estado se deriva de archivos Quadlet, systemd y
  Podman; los ajustes vivirán en HOME y la auditoría en el journal, según la
  especificación. Si mañana algo necesita persistencia de verdad, se
  justifica entonces.
- `DATABASE_URL` presente es error de arranque que la nombra sin publicar su
  valor. Ignorarla en silencio dejaría despliegues viejos creyendo que el
  volumen sigue importando; fallar obliga a retirar la variable y el volumen
  a conciencia.
- El registro mínimo son eventos estructurados de tracing, que en despliegue
  Quadlet acaban en el journal de la unidad: evento, actor `sub` si hay
  sesión, archivo o unidad, acción y resultado. Nunca contenido editado,
  secretos, credenciales ni email o grupos completos.
- El éxito de crear, editar y borrar depende del archivo y del daemon-reload,
  no de una tabla. Desaparece el fallo de persistencia posterior al hecho.
- Los datos viejos no se migran: solo contenían registros, una tabla de
  ajustes muerta y una tabla de acciones sin uso productivo.

## Fuera de alcance

- Cerradura de exposición, lista permitida OIDC, sesión de 7 días,
  endurecimiento HTTP, reautenticación y ejemplo Quadlet: PR 3 a 7.
- Vista de últimas acciones en el panel: fase 3.
- Modelo de tarjetas por `podpot.stack` y editor seguro: fases posteriores.

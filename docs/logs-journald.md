# Logs de journald por tarjeta

[English](logs-journald.en.md)

Los logs de una tarjeta salen de journald por unidad systemd, no de
la API de Podman: sobreviven al contenedor borrado y traen también
el ciclo de vida que escribe el gestor de usuario. La salida de
acciones de podpot entra en el mismo flujo con origen de acción
distinguible, producida por los trabajos de acción
(`docs/trabajos-de-accion.md`) y sin escribirse en el journal.

## Cómo se lee

- Un lector por tarjeta, compartido entre suscriptores, con
  `journalctl --output=json --follow`, argumentos separados y sin
  shell: un `--user-unit=` por servicio y `--directory=` por
  directorio configurado que exista.
- Cola inicial de 200 líneas, anillo de 2.000 líneas y 8 MiB por
  tarjeta, línea recortada a 8 KiB enseñando el recorte.
- Reanudación sin duplicar: cada línea lleva secuencia como `id`
  SSE y reconectar con `Last-Event-ID` repite solo lo posterior;
  si ya no enlaza, el flujo anuncia reinicio y sirve la cola
  fresca entera.
- Sin suscriptores durante 30 segundos el lector se apaga y el
  anillo se suelta. Sin nadie mirando, podpot no lee el journal.
- El visor filtra por servicio, busca sobre lo cargado y descarga
  lo visible generado en el cliente. Abrir desde un servicio abre
  el visor de su tarjeta filtrado; no hay segundo visor ni segunda
  fuente.
- Un servicio con `LogDriver=` no journald enseña su marca en el
  visor: su salida de aplicación no va al journal y no se finge
  desde otra fuente.

## Montaje y configuración

La imagen trae `journalctl` de la distribución base —vive en el
paquete `systemd` de Debian, unos 15 MB instalados con su librería
privada en bookworm amd64—. El journal del anfitrión se monta en
solo lectura y en la misma ruta, comentado en
`examples/podpot.container`:

```ini
# Volume=/run/log/journal:/run/log/journal:ro
# Volume=/var/log/journal:/var/log/journal:ro
```

Descomenta los directorios que existan en tu máquina: volátil en
`/run`, persistente en `/var`. Sin ninguno montado los logs nacen
degradados y dichos en el visor con el montaje exacto que falta,
sin volver a la API de Podman. El permiso de lectura depende de la
distribución: tu journal de usuario se lee con `keep-id`; el del
sistema puede pedir grupo o ACL.

Variables, solo si tu despliegue lee de otro sitio:

- `PODPOT_JOURNALCTL`: ruta absoluta del binario. Sin declarar, el
  `journalctl` del `PATH` —el de la imagen—.
- `PODPOT_JOURNAL_DIRS`: directorios absolutos separados por dos
  puntos. Sin declarar, `/run/log/journal` y `/var/log/journal`.

Declaradas vacías o relativas son error de arranque que nombra la
variable. Que el binario o los directorios no existan no impide
arrancar: los logs nacen degradados y dichos.

## API

`GET /api/v1/model/cards/{id}/logs/stream`, tras el gate y con las
guardas SSE de la casa. Eventos `log` por línea —secuencia, hora,
servicio, unidad, origen, prioridad, texto y marca de recorte—,
`log-state` con el estado del journal y `log-reset` cuando lo que
sigue es la cola fresca entera. Una tarjeta desconocida contesta
`404` con `unit_not_found` sin abrir el flujo. La antigua ruta por
entidad se retiró: es una ruptura de API y, mientras la mayor sea
0, sube minor en la release que la lleve.

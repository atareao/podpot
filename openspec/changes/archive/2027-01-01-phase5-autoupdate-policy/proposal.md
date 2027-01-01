# Proposal

## Why

La política por defecto ya se guarda en Ajustes, pero
ningún servicio la recibe y `AutoUpdate=` solo se
enseña en crudo. Este PR 2 de la fase 5 gobierna la
política nativa de Podman sin reinventarla: ver la
declarada y la efectiva, cambiarla por servicio y
tarjeta sin editar el Quadlet a ciegas, aplicar el
defecto al crear y aplicarlo a los existentes con
lista exacta. No gobierna todavía el temporizador,
no comprueba digests y no vuelve atrás: eso es el
resto de la fase 5.

## What Changes

- Modelo con política declarada normalizada
  —ausente, `registry`, `local` o no soportada
  enseñada sin tocarla—, efectiva desde la etiqueta
  `io.containers.autoupdate` del contenedor con el
  alias histórico `image` leído como `registry`,
  marca de declarada pendiente de aplicar y tarjeta
  mezclada dicha mezclada con detalle por servicio.
- Interruptor por servicio y tarjeta con plan exacto
  por huellas, reescritura de solo la línea
  `AutoUpdate=` dentro de `[Container]`, validación
  del conjunto con el generador, copias previas de
  todos antes de escribir ninguno, una recarga y
  ningún reinicio ni descarga.
- Bloqueos con motivo y salida: `registry` con
  referencia no totalmente cualificada, fijada por
  digest, local o resuelta por `.image` o `.build`;
  clave duplicada o sección ambigua; archivo inválido
  o bloqueado. `local` con fuente de registro sin
  paso local avisa sin bloquear.
- Plantilla de creación aplicando la política por
  defecto de Ajustes y enseñándola antes de guardar;
  fuera el aviso de que no se escribe `AutoUpdate=`.
- Botón de aplicar el defecto a existentes con lista
  exacta de Quadlets que cambiarían, exclusiones
  dichas —propia, inválidos y bloqueados—,
  confirmación, reautenticación reciente y parcial
  por elemento.
- Propia con política declarada a mano enseñada con
  aviso de corte; activarla desde el panel bloqueado
  y quitarla permitido con reautenticación.
- Aviso honesto de que el temporizador aún no se
  gobierna desde el panel cuando hay política activa,
  sin vender el PR 3.
- Guía de política de autoactualización y registro
  de cambios de política sin contenido.

## Capabilities

### New Capabilities

- `actualizaciones`: política `AutoUpdate=`
  gobernada por servicio y tarjeta, defecto al
  crear y aplicar a existentes.

### Modified Capabilities

- `modelo`: política declarada, efectiva, pendiente
  y tarjeta mezclada.
- `api-shell`: rutas de plan y ejecución de política
  y de aplicar el defecto, con sus guardas.
- `ui`: interruptor en tarjeta y ficha, plantilla
  con defecto y botón de aplicar a existentes.
- `registros`: cambios de política en el registro.
- `ajustes`: la política por defecto manda al crear
  y al aplicar a existentes.
- `editor`: reescritura conservadora de una clave
  sobre el pipeline del guardado seguro.

## Impact

Backend: normalización en el modelo, reescritor de
`AutoUpdate=` junto al de etiqueta, ejecución de
conjunto en el pipeline y API nueva de política.
Frontend: tipos y API de política, diálogo de plan
compartido, marcas en tarjeta y ficha, plantilla de
creación con defecto leído de Ajustes y botón en la
página de Ajustes. Sin dependencias nuevas. La
puerta de release sigue abierta: política cambiada
contra el Podman real de Lorenzo y etiqueta efectiva
tras recrear entran en ella.

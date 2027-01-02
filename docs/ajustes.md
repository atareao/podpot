# Ajustes en HOME

[English](ajustes.en.md)

Estado: hecho en el PR 1 de la fase 5, con la política
por defecto mandando desde el PR 2: afecta a los
servicios nuevos y se puede aplicar a los existentes
con lista exacta —ver
`docs/politica-autoactualizacion.md`—. La frecuencia y
hora de comprobación y el aviso de disponible mandan
desde el PR 5; el plazo de vuelta atrás manda desde el
PR 6 —ver `docs/vuelta-atras-manual.md`— y la ventana
automática manda desde el PR 7 —ver
`docs/vuelta-atras-automatica.md`—; el webhook manda desde
el PR 1. El idioma manda desde el PR 4 de la fase 6.

Las preferencias de funcionamiento viven en la página
*Ajustes* del panel, guardadas en
`~/.config/podpot/settings.toml` y aplicadas sin
reiniciar podpot. Arranque y cerradura no se tocan desde
ahí: puerto, hosts permitidos, OIDC y secreto siguen en
el Quadlet. Sin base de datos: ajustes en HOME, auditoría
en el journal y estado de actualizaciones en
`~/.local/state/podpot/update-state.toml`, separado de
las preferencias porque uno lo edita una persona y el
otro lo escribe podpot.

Se respetan `XDG_CONFIG_HOME` y `XDG_STATE_HOME`
absolutos; uno relativo se ignora y se dice en la página.
Cada valor enseña su origen: valor seguro por defecto,
archivo de Ajustes o variable heredada.

## Montaje de HOME

El despliegue completo monta HOME entero en escritura y
en la misma ruta dentro y fuera —`Volume=%h:%h`, ver
[`docs/despliegue.md`](despliegue.md)—, y ajustes y
estado viven dentro sin montaje propio. Sin HOME
alcanzable o escribible, Ajustes se enseña en
solo lectura con el montaje exacto que falta: no se
finge
persistencia en memoria ni dentro del contenedor.

## Qué se guarda

- Política por defecto de servicios nuevos: sin
  autoactualización, registro o local. Manda en la
  plantilla de cada servicio nuevo y se puede aplicar a
  los existentes con lista exacta y confirmación.
- Comprobación periódica: apagada, cada hora, cada 6
  horas, diaria o semanal el lunes, con hora elegida
  para la diaria y la semanal. Manda desde el guardado,
  coordinada con el temporizador nativo.
- Aviso por webhook de actualización disponible,
  apagado por defecto.
- URL del webhook de fallida y recuperación, vacía para
  apagar. Manda al guardar, sin reiniciar.
- Idioma del panel: automático, español o inglés.
  Automático sigue al navegador solo como nacimiento;
  lo expreso manda desde el guardado, al instante y sin
  reiniciar, desde el selector de la cabecera o desde
  esta página, sobre la misma preferencia. Cambiarlo no
  pide reautenticación y queda en el registro. El panel
  entero ya es bilingüe y las guías vivas también, con
  su gemela en el otro idioma.
- Ventana de vuelta atrás automática, de 1 a 60
  minutos —manda al armar la observación, sin reescribir
  ventanas abiertas—, y plazo de protección de
  la imagen anterior, de 1 a 90 días, que manda en la
  vuelta atrás manual desde el PR 6.

Valores seguros de nacimiento: sin autoactualización
por defecto, comprobación diaria a las 04:00, aviso de
disponible apagado, idioma automático, ventana de 10
minutos y plazo de 7 días.

## Guardado seguro

Guardar escribe atómicamente —temporal en el mismo
directorio, permisos `0600`, `fsync` y renombrado— en
directorio `0700`, porque el archivo lleva la URL del
webhook. Una clave desconocida se conserva y se avisa
por nombre. Un valor inválido rechaza el guardado entero
con el error por clave. Si el archivo cambió fuera
desde que se leyó, guardar bloquea y hay que recargar:
no se pisa en silencio. Un archivo corrupto no tumba el
arranque: mandan los valores seguros, el error se enseña
en Ajustes y ningún guardado lo sobrescribe sin copia
previa con marca de tiempo junto a él.

Cada guardado queda en el registro de acciones con actor
y resultado, sin la URL del webhook. Cambiar la URL
—ponerla, cambiarla o apagarla— pide reautenticación
reciente, porque es un destino de salida nuevo; guardar
el resto no.

## Mudanza del webhook

Ajustes manda. Si Ajustes declara URL o apagado
expreso, `PODPOT_WEBHOOK_URL` queda tapada y la página
lo dice. Si Ajustes no dice nada y la variable existe,
manda la variable como semilla heredada y su origen se
enseña; el primer guardado desde Ajustes escribe valor
o apagado expreso y desde entonces la variable ya no
manda. Guardar reconstruye el avisador sin reiniciar:
encenderlo siembra la foto sin avisar de lo ya fallido y
apagarlo deja de comparar, coste cero. Ver
`docs/webhook.md`.

## Puerta de release

Sigue abierta: ajustes persistidos en la máquina de
Lorenzo con el montaje del ejemplo, webhook mudado
contra su receptor real y ligereza medida allí entran
en ella antes de `main` o release.

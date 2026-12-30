# Proposal

## Why

La fase 5 gobierna las actualizaciones, y su primera
pieza es dónde viven las preferencias: hoy la única
preferencia de funcionamiento, la URL del webhook, vive
en el Quadlet y cambiarla exige editarlo y reiniciar.
Este PR 1 crea Ajustes y el estado persistente de
actualizaciones en HOME, sin base de datos, y muda el
webhook allí. No gobierna todavía ninguna
actualización: la política por defecto se guarda y se
enseña, pero no se aplica a ningún servicio hasta el
PR 2.

## What Changes

- Módulo de ajustes con lectura, validación por clave,
  guardado atómico con permisos cerrados, claves
  desconocidas conservadas y avisadas, archivo corrupto
  sin sobrescribir sin copia previa y aplicación en
  caliente sin reiniciar podpot.
- Estado de actualizaciones en archivo separado, vacío
  pero versionado y real: la casa donde vivirán última
  comprobación, imagen anterior y marca de revertida,
  con el mismo guardado atómico y conflicto por huella.
- API de Ajustes tras la cerradura: lectura con origen
  de cada valor y guardado con reautenticación solo
  cuando cambia la URL del webhook, errores por clave
  sin publicar la URL.
- Mudanza del webhook: Ajustes manda, la variable
  `PODPOT_WEBHOOK_URL` queda como semilla heredada y
  el avisador se reconstruye al guardar sin reiniciar;
  apagado sigue siendo coste cero y la semántica de
  fallida y recuperación no cambia.
- Página diferida de Ajustes con política por defecto,
  frecuencia y hora de comprobación, aviso de
  actualización disponible, URL del webhook y ventana
  y plazo de vuelta atrás, cada preferencia diciendo
  cuándo empieza a mandar. Sin selector de idioma
  muerto y sin campos de arranque ni OIDC.
- Ejemplo con montajes mínimos de configuración y
  estado, degradado de solo lectura con el montaje
  exacto si faltan, sin adelantar HOME completo.
- Registro de cambios de Ajustes sin la URL y etiqueta
  en llano en últimas acciones.
- Documentación en estado hecho sin vender el resto de
  la fase: guía de Ajustes, README EN/ES, `AGENTS.md`
  y `plans/PLAN-037.md` con el PR 1 hecho en local.

## Capabilities

### New Capabilities

- `ajustes`: preferencias persistentes en HOME con
  guardado atómico, origen enseñado, degradado dicho
  y estado de actualizaciones sin base de datos.

### Modified Capabilities

- `api-shell`: rutas de Ajustes con sus guardas.
- `ui`: página diferida de Ajustes y enlace desde la
  pantalla principal.
- `registros`: cambios de Ajustes en el registro, sin
  la URL del webhook.
- `alertas`: webhook gobernado desde Ajustes con la
  variable como semilla heredada.
- `deploy`: montajes mínimos de configuración y
  estado en el ejemplo.
- `config`: rutas de ajustes y estado resueltas al
  arrancar y variable del webhook como semilla.

## Impact

Backend: módulo nuevo de ajustes y estado, rutas de
configuración resueltas al arrancar, estado compartido
con la foto viva de ajustes y el avisador reconstruible,
fan-out que siembra o suelta la foto según el webhook
vigente y API de Ajustes. Frontend: página diferida,
tipos y API de ajustes y enlace en la principal. Sin
dependencias nuevas: la caja `toml` ya está en el
árbol. La puerta de release sigue abierta: ajustes
persistidos en la máquina de Lorenzo y webhook mudado
contra su receptor real entran en ella.

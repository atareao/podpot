import type { Texto } from '../tipos'

/** Página de Ajustes entera. */
export const settings = {
  'settings.title': 'Ajustes',
  'settings.intro':
    'Preferencias guardadas en HOME y aplicadas sin reiniciar. El puerto, los hosts permitidos y OIDC siguen en el Quadlet y no se tocan desde aquí.',
  'settings.reauthDone':
    'Reautenticación hecha: revisa los ajustes y guarda de nuevo; nada se guardó solo y el borrador anterior no sobrevivió al salto.',
  'settings.saveError': 'No se pudieron guardar los ajustes',
  'settings.reauthenticate': 'Reautenticarse',
  'settings.reload': 'Recargar',
  'settings.loading': 'Cargando los ajustes…',
  'settings.readOnly': 'Ajustes en solo lectura',
  'settings.readOnlyHint': '{reason}. Monta {mount} en el Quadlet de podpot para poder guardar.',
  'settings.fileUnreadable': 'El archivo de ajustes no se pudo leer',
  'settings.fileUnreadableHint':
    '{error}. Al guardar se conservará una copia del archivo corrupto junto a él.',
  'settings.unknownKeys': 'Claves desconocidas conservadas: {keys}',
  'settings.unknownKeysHint': 'podpot no las conoce y no las borra al guardar.',
  'settings.origin.default': 'valor seguro por defecto',
  'settings.origin.file': 'archivo de Ajustes',
  'settings.origin.legacy_env': 'variable heredada del Quadlet',
  'settings.languageCard': 'Idioma',
  'settings.language': 'Idioma del panel',
  'settings.languageHint':
    'Automático sigue al navegador solo como nacimiento; español e inglés expresos mandan desde el guardado, al instante y sin reiniciar. El resto del panel sigue en español hasta el PR siguiente.',
  'settings.languageError': 'No se pudo guardar el idioma: {error}',
  'settings.updatesCard': 'Actualizaciones',
  'settings.defaultPolicy': 'Política por defecto de servicios nuevos',
  'settings.policyNone': 'Sin autoactualización',
  'settings.policyRegistry': 'Registro (AutoUpdate=registry)',
  'settings.policyLocal': 'Local (AutoUpdate=local)',
  'settings.defaultPolicyHint':
    'Manda en la plantilla de cada servicio nuevo, enseñada en el editor antes de guardar. A los existentes solo se aplica con el botón, con la lista exacta y confirmación; nada se reinicia ni se descarga.',
  'settings.applyToExisting': 'Aplicar a existentes',
  'settings.applySavedFirst':
    'Guarda primero la política nueva: el botón aplica la guardada, no el borrador.',
  'settings.checkFrequency': 'Comprobación periódica',
  'settings.frequencyOff': 'Apagada',
  'settings.frequencyHourly': 'Cada hora',
  'settings.frequencyEvery6': 'Cada 6 horas',
  'settings.frequencyDaily': 'Diaria',
  'settings.frequencyWeekly': 'Semanal (lunes)',
  'settings.checkFrequencyHint':
    'Manda al guardar, sin reiniciar: la próxima comprobación se recalcula y la página de actualizaciones enseña cuándo cae.',
  'settings.checkTime': 'Hora de comprobación',
  'settings.checkTimeHint': 'Para la diaria y para la semanal del lunes, en hora local.',
  'settings.webhookAvailable': 'Avisar por webhook de actualización disponible',
  'settings.webhookAvailableHint':
    'Apagado por defecto; avisa una vez por digest nuevo, sin repetir en cada comprobación.',
  'settings.webhookCard': 'Webhook',
  'settings.webhookUrl': 'URL del webhook',
  'settings.webhookUrlHint':
    'Vacía apaga el webhook. Manda al guardar, sin reiniciar: avisa de unidad fallida y de recuperación. Cambiarla pide reautenticación reciente.',
  'settings.webhookLegacy':
    'Hoy manda la variable heredada del Quadlet; el primer guardado desde aquí escribe el valor o el apagado y la variable deja de mandar.',
  'settings.webhookLegacyTapped': 'La variable heredada del Quadlet queda tapada por Ajustes.',
  'settings.rollbackCard': 'Vuelta atrás',
  'settings.rollbackWindow': 'Ventana de vuelta atrás (minutos)',
  'settings.rollbackWindowHint':
    'Entre 1 y 60. Manda al armar la observación tras actualizar: si la imagen nueva rompe el servicio dentro de la ventana, podpot vuelve atrás solo. Cambiarla no reescribe ventanas abiertas.',
  'settings.rollbackRetention': 'Plazo de protección de la imagen anterior (días)',
  'settings.rollbackRetentionHint':
    'Entre 1 y 90. Manda en la protección de la anterior y en el bloqueo de la candidata revertida.',
  'settings.fileState': {
    one: 'Archivo: {path}. Estado de actualizaciones: {statePath}, {count} servicio anotado{error}.',
    other:
      'Archivo: {path}. Estado de actualizaciones: {statePath}, {count} servicios anotados{error}.',
  },
  'settings.unresolved': 'sin resolver',
  'settings.save': 'Guardar ajustes',
  'settings.saved': 'Ajustes guardados y aplicados sin reiniciar.',
  'settings.existingName': 'los existentes',
  'settings.policyNoChanges': 'Política por defecto: sin cambios en los existentes.',
  'settings.policyApplied': {
    one: 'Política por defecto aplicada en {count} archivo, recargada y sin reiniciar nada: pendiente hasta recrear cada contenedor.',
    other:
      'Política por defecto aplicada en {count} archivos, recargada y sin reiniciar nada: pendiente hasta recrear cada contenedor.',
  },
  'settings.error.default_auto_update': 'Se esperaba none, registry o local.',
  'settings.error.check_frequency': 'Se esperaba off, hourly, every_6_hours, daily o weekly.',
  'settings.error.check_time': 'Se esperaba una hora HH:MM de 24 horas.',
  'settings.error.webhook_update_available': 'Se esperaba true o false.',
  'settings.error.webhook_url': 'Se esperaba una URL http o https con host, o vacía para apagar.',
  'settings.error.rollback_window_minutes': 'Se esperaba un entero entre 1 y 60.',
  'settings.error.rollback_retention_days': 'Se esperaba un entero entre 1 y 90.',
  'settings.error.language': 'Se esperaba auto, es o en.',
  'settings.error.fingerprint': 'Huella no reconocida: recarga Ajustes.',
} satisfies Record<string, Texto>

import type { Texto } from '../tipos'

/** Shell: cabecera, sesión, portada y navegación principal. */
export const shell = {
  'shell.loading': 'Cargando…',
  'shell.logout': 'Cerrar sesión',
  'shell.themeToLight': 'Cambiar a tema claro',
  'shell.themeToDark': 'Cambiar a tema oscuro',
  'shell.language': 'Idioma',
  'shell.languageAuto': 'Automático',
  'shell.languageSpanish': 'Español',
  'shell.languageEnglish': 'English',
  'shell.languageUnavailable':
    'El idioma se guarda en Ajustes: entra con sesión y con el montaje de HOME para cambiarlo.',
  'shell.languageSaveError': 'No se pudo guardar el idioma',
  'shell.loadingEditor': 'Cargando el editor…',
  'shell.loadingCleanup': 'Cargando la limpieza…',
  'shell.loadingSettings': 'Cargando los ajustes…',
  'shell.loadingUpdates': 'Cargando las actualizaciones…',
  'shell.sessionChecking': 'Comprobando la sesión…',
  'shell.serverUnreachable': 'No se pudo contactar con el servidor',
  'shell.serverUnreachableHint': 'Revisa tu conexión y vuelve a intentarlo.',
  'shell.viewFailed': 'No se pudo mostrar esta vista. Puede volver a intentarlo.',
  'shell.retry': 'Reintentar',
  'shell.refresh': 'Actualizar',
  'shell.backToQuadlets': 'Volver a Quadlets',
  'shell.createQuadlet': 'Crear quadlet',
  'shell.protectedCleanup': 'Limpieza protegida',
  'shell.updates': 'Actualizaciones',
  'shell.settings': 'Ajustes',
  'shell.quadletsTitle': 'Quadlets',
  'shell.loadQuadletsError': 'No se pudieron cargar las quadlets',
  'shell.metricsLabel': 'Recuentos de servicios',
  'shell.metricsTotal': 'Total',
  'shell.metricsRunning': 'En ejecución',
  'shell.metricsStopped': 'Paradas',
  'shell.metricsFailed': 'Fallidas',
  'shell.coverDeniedTitle': 'Esta identidad no tiene acceso a podpot',
  'shell.coverDeniedBody':
    'Te has autenticado, pero tu usuario o tu grupo no está en la lista permitida. Si entras por grupo, concede el permiso de grupos al iniciar sesión; si no, pide acceso a quien administra podpot.',
  'shell.coverBody':
    'Gestiona tus quadlets de Podman: consulta el estado de tus contenedores y créalos desde el panel. Entra con tu proveedor de identidad para continuar.',
  'shell.coverEnter': 'Entrar',
} satisfies Record<string, Texto>

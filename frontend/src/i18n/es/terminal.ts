import type { Texto } from '../tipos'

/** Terminal de un servicio: diálogo, sesión y rechazos. */
export const terminal = {
  'terminal.title': 'Terminal de {file}',
  'terminal.close': 'Cerrar',
  'terminal.loadingLabel': 'Cargando la terminal',
  'terminal.loading': 'Cargando la terminal…',
  'terminal.statusLabel': 'Estado de la terminal de {file}',
  'terminal.opening': 'Abriendo la terminal de {file}…',
  'terminal.sessionOpen': 'Sesión abierta con {shell}. Cerrar el diálogo mata la sesión.',
  'terminal.closed': 'Terminal cerrada: {message}',
  'terminal.openFailed': 'La terminal no se pudo abrir',
  'terminal.reauthenticate': 'Reautenticarse',
  'terminal.connectionClosed': 'La conexión de terminal se cerró.',
  'terminal.diagnosticRetry':
    'La terminal no se pudo abrir. El diagnóstico dice que ahora abriría con {shell}: cierra el diálogo y vuelve a intentarlo.',
} satisfies Record<string, Texto>

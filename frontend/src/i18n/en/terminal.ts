import type { Diccionario } from '../tipos'
import type { terminal as terminalEs } from '../es/terminal'

/** Service terminal: dialog, session and rejections. */
export const terminal: Diccionario<typeof terminalEs> = {
  'terminal.title': 'Terminal for {file}',
  'terminal.close': 'Close',
  'terminal.loadingLabel': 'Loading the terminal',
  'terminal.loading': 'Loading the terminal…',
  'terminal.statusLabel': 'Terminal status for {file}',
  'terminal.opening': 'Opening the terminal for {file}…',
  'terminal.sessionOpen': 'Session open with {shell}. Closing the dialog kills the session.',
  'terminal.closed': 'Terminal closed: {message}',
  'terminal.openFailed': 'The terminal could not be opened',
  'terminal.reauthenticate': 'Re-authenticate',
  'terminal.connectionClosed': 'The terminal connection closed.',
  'terminal.diagnosticRetry':
    'The terminal could not be opened. The diagnostic says it would now open with {shell}: close the dialog and try again.',
}

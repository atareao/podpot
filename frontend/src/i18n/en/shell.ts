import type { Diccionario } from '../tipos'
import type { shell as shellEs } from '../es/shell'

/** Shell: header, session, cover and main navigation. */
export const shell: Diccionario<typeof shellEs> = {
  'shell.loading': 'Loading…',
  'shell.logout': 'Log out',
  'shell.themeToLight': 'Switch to light theme',
  'shell.themeToDark': 'Switch to dark theme',
  'shell.language': 'Language',
  'shell.languageAuto': 'Automatic',
  'shell.languageSpanish': 'Español',
  'shell.languageEnglish': 'English',
  'shell.languageUnavailable':
    'The language is saved in Settings: log in with the HOME mount in place to change it.',
  'shell.languageSaveError': 'The language could not be saved',
  'shell.loadingEditor': 'Loading the editor…',
  'shell.loadingCleanup': 'Loading cleanup…',
  'shell.loadingSettings': 'Loading settings…',
  'shell.loadingUpdates': 'Loading updates…',
  'shell.sessionChecking': 'Checking the session…',
  'shell.serverUnreachable': 'The server could not be reached',
  'shell.serverUnreachableHint': 'Check your connection and try again.',
  'shell.viewFailed': 'This view could not be shown. You can try again.',
  'shell.retry': 'Retry',
  'shell.refresh': 'Refresh',
  'shell.backToQuadlets': 'Back to Quadlets',
  'shell.createQuadlet': 'Create quadlet',
  'shell.protectedCleanup': 'Protected cleanup',
  'shell.updates': 'Updates',
  'shell.settings': 'Settings',
  'shell.quadletsTitle': 'Quadlets',
  'shell.loadQuadletsError': 'The quadlets could not be loaded',
  'shell.metricsLabel': 'Service counts',
  'shell.metricsTotal': 'Total',
  'shell.metricsRunning': 'Running',
  'shell.metricsStopped': 'Stopped',
  'shell.metricsFailed': 'Failed',
  'shell.coverDeniedTitle': 'This identity has no access to podpot',
  'shell.coverDeniedBody':
    'You are authenticated, but your user or group is not on the allowlist. If you sign in by group, grant the groups permission when logging in; otherwise, ask whoever administers podpot for access.',
  'shell.coverBody':
    'Manage your Podman quadlets: check the state of your containers and create them from the panel. Log in with your identity provider to continue.',
  'shell.coverEnter': 'Log in',
}

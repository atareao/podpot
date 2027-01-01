import type { Diccionario } from '../tipos'
import type { logs as logsEs } from '../es/logs'

/** Card log viewer: filter, search and download. */
export const logs: Diccionario<typeof logsEs> = {
  'logs.title': 'Logs for the {name} card',
  'logs.downloadVisible': 'Download what is visible',
  'logs.close': 'Close',
  'logs.filterByService': 'Filter by service',
  'logs.allServices': 'All services',
  'logs.search': 'Search the logs',
  'logs.journalUnreadable': 'The journal cannot be read',
  'logs.missingMount': 'Mount missing from the podpot Quadlet:',
  'logs.noJournalOutput':
    'No application output in the journal: {services}. Their output does not go to journald and is not faked from another source.',
  'logs.empty': 'No logs yet',
  'logs.actionOrigin': 'action · {file}',
  'logs.action': 'action',
  'logs.truncated': ' [truncated]',
  'logs.readError': 'The card logs could not be read.',
}

import type { Texto } from '../tipos'

/** Visor de registros de una tarjeta: filtro, búsqueda y descarga. */
export const logs = {
  'logs.title': 'Registros de la tarjeta {name}',
  'logs.downloadVisible': 'Descargar lo visible',
  'logs.close': 'Cerrar',
  'logs.filterByService': 'Filtrar por servicio',
  'logs.allServices': 'Todos los servicios',
  'logs.search': 'Buscar en registros',
  'logs.journalUnreadable': 'El journal no se puede leer',
  'logs.missingMount': 'Montaje que falta en el Quadlet de podpot:',
  'logs.noJournalOutput':
    'Sin salida de aplicación en el journal: {services}. Su salida no va a journald y no se finge desde otra fuente.',
  'logs.empty': 'Sin registros todavía',
  'logs.actionOrigin': 'acción · {file}',
  'logs.action': 'acción',
  'logs.truncated': ' [recortada]',
  'logs.readError': 'No se pudieron leer los registros de la tarjeta.',
} satisfies Record<string, Texto>

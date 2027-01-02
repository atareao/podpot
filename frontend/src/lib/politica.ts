/**
 * La política de autoactualización dicha en llano.
 *
 * Declarada sale del Quadlet y efectiva de la etiqueta
 * del contenedor: pueden discrepar hasta recrearlo y
 * la marca pendiente lo dice sin resumir de más.
 */

import type { Traductor } from '../i18n/traduccion'

/** Una política destino elegible en el panel. */
export type PoliticaDestino = 'none' | 'registry' | 'local'

/** La política en llano en el idioma vigente; lo desconocido se dice crudo. */
export function etiquetaDePolitica(t: Traductor, politica: string): string {
  switch (politica) {
    case 'none':
      return t('cards.policy.none')
    case 'registry':
      return 'registry'
    case 'local':
      return 'local'
    case 'unsupported':
      return t('cards.policy.unsupported')
    case 'mixed':
      return t('cards.policy.mixed')
    default:
      return politica
  }
}

/** Si la política declarada está activa. */
export function politicaActiva(politica: string): boolean {
  return politica === 'registry' || politica === 'local'
}

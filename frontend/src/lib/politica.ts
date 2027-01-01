/**
 * La política de autoactualización dicha en llano.
 *
 * Declarada sale del Quadlet y efectiva de la etiqueta
 * del contenedor: pueden discrepar hasta recrearlo y
 * la marca pendiente lo dice sin resumir de más.
 */

/** Una política destino elegible en el panel. */
export type PoliticaDestino = 'none' | 'registry' | 'local'

/** La política en llano; lo desconocido se dice crudo. */
export function etiquetaDePolitica(politica: string): string {
  switch (politica) {
    case 'none':
      return 'sin autoactualización'
    case 'registry':
      return 'registry'
    case 'local':
      return 'local'
    case 'unsupported':
      return 'no soportada'
    case 'mixed':
      return 'mezclada'
    default:
      return politica
  }
}

/** Si la política declarada está activa. */
export function politicaActiva(politica: string): boolean {
  return politica === 'registry' || politica === 'local'
}

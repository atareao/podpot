import { peticion } from './client'
import type { UltimasAcciones } from '../types/acciones'

/**
 * `GET /api/v1/actions`: las últimas 100 acciones con su
 * fuente —journal propio o ventana en memoria desde el
 * arranque— y el degradado dicho si el journal no se alcanza.
 */
export function obtenerUltimasAcciones(
  signal?: AbortSignal,
): Promise<UltimasAcciones> {
  return peticion<UltimasAcciones>('/actions', { signal })
}

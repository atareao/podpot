import type { QuadletUnit } from './types/api'

/**
 * Identidad con la que se muestra y se nombra una quadlet: su nombre
 * de archivo, que el modelo siempre publica. Sin *fallback* al nombre
 * de unidad: la identidad vacía era un resto de la API vieja.
 */
export function identidadDe(unidad: QuadletUnit): string {
  return unidad.file_name
}

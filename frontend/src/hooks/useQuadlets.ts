import { useQuery } from '@tanstack/react-query'
import { obtenerQuadlet } from '../api/quadlets'
import { claves } from './claves'
import type { QuadletDetalle } from '../types/api'

/**
 * Definición de una quadlet, para la ficha de inspección.
 *
 * Se pide al abrir la inspección (`fileName` no nulo) y nunca antes:
 * la lista no trae los campos. `staleTime` a cero porque el fichero
 * puede haber cambiado fuera del panel desde la última lectura.
 */
export function useDetalleDeQuadlet(fileName: string | null) {
  const nombre = fileName ?? ''
  return useQuery({
    queryKey: claves.quadlet(nombre),
    queryFn: ({ signal }): Promise<QuadletDetalle> => obtenerQuadlet(nombre, signal),
    enabled: nombre !== '',
    staleTime: 0,
  })
}

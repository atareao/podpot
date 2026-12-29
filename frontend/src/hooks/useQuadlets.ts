import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { borrarQuadlet, obtenerQuadlet } from '../api/quadlets'
import { claves } from './claves'
import type { QuadletAfectada, QuadletDetalle } from '../types/api'

/**
 * Borrado de una quadlet existente, por nombre de fichero. El modelo
 * se vuelve a pedir al terminar con éxito: quien lo manda es el
 * fichero, pero lo que se pinta es el estado que reporta systemd.
 */
export function useBorrarQuadlet() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: (nombre: string): Promise<QuadletAfectada> => borrarQuadlet(nombre),
    onSuccess: (_afectada, nombre) => {
      void cliente.invalidateQueries({ queryKey: claves.quadlet(nombre) })
      return cliente.invalidateQueries({ queryKey: claves.modelo })
    },
  })
}

/**
 * Verificación de la existencia del fichero antes de una operación
 * destructiva.
 *
 * La identidad del borrado es el nombre de fichero que publica la API
 * (`unit.file_name`). Aun así, el listado es una foto: entre pintarlo
 * y borrar, el fichero pudo desaparecer o cambiar fuera del panel.
 * Antes de borrar se pide la definición del fichero: si no existe, la
 * lectura da `404` y el borrado no llega a enviarse. Se hace con
 * `fetchQuery` —no con un `useQuery` montado— porque es una
 * comprobación imperativa, puntual, y así comparte caché con la
 * lectura de la inspección (`claves.quadlet`).
 */
export function useVerificarQuadlet() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: (nombre: string): Promise<QuadletDetalle> =>
      cliente.fetchQuery({
        queryKey: claves.quadlet(nombre),
        queryFn: ({ signal }): Promise<QuadletDetalle> => obtenerQuadlet(nombre, signal),
        staleTime: 0,
      }),
  })
}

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

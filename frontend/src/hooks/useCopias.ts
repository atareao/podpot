import { useQuery } from '@tanstack/react-query'
import { listarCopias, listarCopiasReferenciado } from '../api/editor'
import { claves } from './claves'
import type { CopiaPrevia, IdentidadReferencia } from '../types/editor'

/**
 * Copias previas de un archivo, para su ficha.
 *
 * `staleTime` a cero, como la definición de la quadlet: guardar o
 * restaurar crea copias nuevas y el archivo puede cambiar fuera del
 * panel, así que cada apertura de la ficha relee la lista. Tras
 * restaurar, quien restaura invalida `claves.copias(archivo)` y la
 * lista se refresca con la copia de lo sustituido ya dentro.
 */
export function useCopiasPrevias(archivo: string, referenciado?: IdentidadReferencia) {
  return useQuery({
    queryKey: claves.copias(archivo),
    queryFn: ({ signal }): Promise<CopiaPrevia[]> =>
      referenciado !== undefined
        ? listarCopiasReferenciado(referenciado, signal)
        : listarCopias(archivo, signal),
    staleTime: 0,
  })
}

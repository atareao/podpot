import { useEffect } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { RUTA_BASE } from '../api/client'
import { desenvolver } from '../api/envelope'
import { accionDeEntidad, accionDeTarjeta, obtenerModelo } from '../api/modelo'
import { claves } from './claves'
import type { AccionDeUnidad } from '../types/api'
import type { InstantaneaDelModelo, RespuestaDeAccion } from '../types/modelo'

/** Canal SSE del modelo, en el mismo origen que el resto de la API. */
export const RUTA_DEL_CANAL_DEL_MODELO = `${RUTA_BASE}/model/stream`

/**
 * Mantiene la instantánea del modelo en vivo.
 *
 * Cada evento `model` —con nombre, de ahí `addEventListener`— trae la
 * instantánea completa reconstruida y reemplaza la caché: el reemplazo
 * es idempotente y no hay deltas que reconciliar. Al reconectar, el
 * servidor empuja una instantánea nueva, así que una vieja nunca se
 * enseña como actual. Un evento ilegible se ignora y la suscripción se
 * cierra al desmontar.
 */
export function useModeloEnVivo(): void {
  const cliente = useQueryClient()

  useEffect(() => {
    const fuente = new EventSource(RUTA_DEL_CANAL_DEL_MODELO)

    const alRecibirInstantanea = (evento: MessageEvent<string>): void => {
      let instantanea: InstantaneaDelModelo
      try {
        instantanea = desenvolver<InstantaneaDelModelo>({
          http: 200,
          cuerpo: JSON.parse(evento.data) as unknown,
        })
      } catch {
        return
      }
      cliente.setQueryData(claves.modelo, instantanea)
    }

    fuente.addEventListener('model', alRecibirInstantanea as EventListener)

    return () => {
      fuente.close()
    }
  }, [cliente])
}

/**
 * La instantánea del modelo, con su canal en vivo enganchado. La carga
 * inicial la hace `GET /api/v1/model`; si el canal se corta, el panel
 * conserva la última instantánea y `EventSource` reintenta solo.
 */
export function useModelo() {
  useModeloEnVivo()
  return useQuery({
    queryKey: claves.modelo,
    queryFn: ({ signal }) => obtenerModelo(signal),
  })
}

/**
 * Acción sobre el modelo: tarjeta o entidad como trabajo. La
 * respuesta es el trabajo aceptado o el bloqueo del preflight;
 * el desenlace llega por el canal de trabajos y el estado, por
 * el del modelo.
 */
export function useAccionDelModelo() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: ({
      tipo,
      id,
      accion,
    }: {
      tipo: 'tarjeta' | 'entidad'
      id: string
      accion: AccionDeUnidad
    }): Promise<RespuestaDeAccion> =>
      tipo === 'tarjeta' ? accionDeTarjeta(id, accion) : accionDeEntidad(id, accion),
    onSuccess: () => {
      return cliente.invalidateQueries({ queryKey: claves.modelo })
    },
  })
}

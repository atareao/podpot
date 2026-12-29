import { peticion } from './client'
import type { AccionDeUnidad } from '../types/api'
import type {
  InstantaneaDelModelo,
  ResultadoDeAccionDelModelo,
} from '../types/modelo'

/** `GET /api/v1/model`: la instantánea completa, reconstruida ahora. */
export function obtenerModelo(signal?: AbortSignal): Promise<InstantaneaDelModelo> {
  return peticion<InstantaneaDelModelo>('/model', { signal })
}

/**
 * `POST /api/v1/model/cards/{id}/{action}`: la tarjeta, solo sus
 * `.container`, con resultado por servicio.
 */
export function accionDeTarjeta(
  id: string,
  accion: AccionDeUnidad,
): Promise<ResultadoDeAccionDelModelo> {
  return peticion<ResultadoDeAccionDelModelo>(
    `/model/cards/${encodeURIComponent(id)}/${accion}`,
    { method: 'POST' },
  )
}

/**
 * `POST /api/v1/model/entities/{file}/{action}`: un servicio o un
 * recurso desde su ficha, por nombre de archivo.
 */
export function accionDeEntidad(
  archivo: string,
  accion: AccionDeUnidad,
): Promise<ResultadoDeAccionDelModelo> {
  return peticion<ResultadoDeAccionDelModelo>(
    `/model/entities/${encodeURIComponent(archivo)}/${accion}`,
    { method: 'POST' },
  )
}

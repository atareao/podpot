import { peticion } from './client'
import type { AccionDeUnidad } from '../types/api'
import type {
  InstantaneaDelModelo,
  RespuestaDeAccion,
  TrabajoDeAccion,
} from '../types/modelo'

/** `GET /api/v1/model`: la instantánea completa, reconstruida ahora. */
export function obtenerModelo(signal?: AbortSignal): Promise<InstantaneaDelModelo> {
  return peticion<InstantaneaDelModelo>('/model', { signal })
}

/**
 * `POST /api/v1/model/cards/{id}/{action}`: la tarjeta, solo sus
 * `.container`, como trabajo. Contesta `202` con el trabajo o el
 * bloqueo del preflight por servicio, sin trabajo.
 */
export function accionDeTarjeta(
  id: string,
  accion: AccionDeUnidad,
): Promise<RespuestaDeAccion> {
  return peticion<RespuestaDeAccion>(
    `/model/cards/${encodeURIComponent(id)}/${accion}`,
    { method: 'POST' },
  )
}

/**
 * `POST /api/v1/model/entities/{file}/{action}`: un servicio o un
 * recurso desde su ficha, por nombre de archivo, como trabajo.
 */
export function accionDeEntidad(
  archivo: string,
  accion: AccionDeUnidad,
): Promise<RespuestaDeAccion> {
  return peticion<RespuestaDeAccion>(
    `/model/entities/${encodeURIComponent(archivo)}/${accion}`,
    { method: 'POST' },
  )
}

/** `GET /api/v1/jobs/{id}`: el trabajo entero de la ventana. */
export function obtenerTrabajo(id: string): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(`/jobs/${encodeURIComponent(id)}`)
}

/**
 * `POST /api/v1/jobs/{id}/cancel`: cancela lo encolado; lo
 * empezado termina y contesta `409`.
 */
export function cancelarTrabajo(id: string): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(`/jobs/${encodeURIComponent(id)}/cancel`, {
    method: 'POST',
  })
}

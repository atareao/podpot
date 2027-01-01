import { peticion } from './client'
import type { TrabajoDeAccion } from '../types/modelo'
import type { VistaComprobacion } from '../types/comprobacion'

/** `GET /api/v1/auto-update/check`: última comprobación anotada. */
export function vistaComprobacion(): Promise<VistaComprobacion> {
  return peticion<VistaComprobacion>('/auto-update/check')
}

/** `POST /api/v1/auto-update/check`: comprobar sin descargar. */
export function comprobarActualizaciones(): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>('/auto-update/check', {
    method: 'POST',
    cuerpo: {},
  })
}

/** `POST /api/v1/auto-update/timer/dry-run`: en seco, mismo motor. */
export function comprobacionEnSeco(): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>('/auto-update/timer/dry-run', {
    method: 'POST',
    cuerpo: {},
  })
}

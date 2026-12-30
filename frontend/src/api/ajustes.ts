import { peticion } from './client'
import type { Ajustes, GuardarAjustes } from '../types/ajustes'

/** `GET /api/v1/settings`: valores con su origen. */
export function obtenerAjustes(signal?: AbortSignal): Promise<Ajustes> {
  return peticion<Ajustes>('/settings', { signal })
}

/** `PUT /api/v1/settings`: guarda y aplica en caliente. */
export function guardarAjustes(cuerpo: GuardarAjustes): Promise<Ajustes> {
  return peticion<Ajustes>('/settings', { method: 'PUT', cuerpo })
}

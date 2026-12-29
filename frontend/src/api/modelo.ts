import { peticion } from './client'
import type { InstantaneaDelModelo } from '../types/modelo'

/** `GET /api/v1/model`: la instantánea completa, reconstruida ahora. */
export function obtenerModelo(signal?: AbortSignal): Promise<InstantaneaDelModelo> {
  return peticion<InstantaneaDelModelo>('/model', { signal })
}

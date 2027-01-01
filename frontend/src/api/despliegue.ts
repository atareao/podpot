import { peticion } from './client'
import type { Despliegue } from '../types/despliegue'

/**
 * `GET /api/v1/deployment`: generador con su versión y
 * origen, versión del servidor Podman con aviso si difieren,
 * identidad propia resuelta y SELinux leído. Sin sondeo: se
 * pide al montar la principal y al refrescarla a mano.
 */
export function obtenerDespliegue(
  signal?: AbortSignal,
): Promise<Despliegue> {
  return peticion<Despliegue>('/deployment', { signal })
}

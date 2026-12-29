import { peticion } from './client'
import type { QuadletDetalle } from '../types/api'

/**
 * `GET /api/v1/quadlets/{name}`: lee la definición de una quadlet
 * existente para la ficha de inspección.
 *
 * `nombre` es el nombre de fichero completo (`web.container`) —la
 * identidad—, no el de unidad. Crear y editar son texto entero por
 * la API de contenido del editor y borrar es el borrado por capas
 * de esa misma API. Un fichero que no
 * existe da `404` (`not_found`).
 */
export function obtenerQuadlet(nombre: string, signal?: AbortSignal): Promise<QuadletDetalle> {
  return peticion<QuadletDetalle>(`/quadlets/${encodeURIComponent(nombre)}`, { signal })
}

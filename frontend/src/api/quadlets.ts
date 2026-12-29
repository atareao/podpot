import { peticion } from './client'
import type { QuadletAfectada, QuadletDetalle } from '../types/api'

/**
 * `GET /api/v1/quadlets/{name}`: lee la definición de una quadlet
 * existente para la ficha de inspección.
 *
 * `nombre` es el nombre de fichero completo (`web.container`) —la
 * identidad—, no el de unidad. Crear y editar ya no viven aquí: son
 * texto entero por la API de contenido del editor. Un fichero que no
 * existe da `404` (`not_found`).
 */
export function obtenerQuadlet(nombre: string, signal?: AbortSignal): Promise<QuadletDetalle> {
  return peticion<QuadletDetalle>(`/quadlets/${encodeURIComponent(nombre)}`, { signal })
}

/**
 * `DELETE /api/v1/quadlets/{name}`: borra una quadlet existente.
 *
 * `nombre` es el nombre de fichero completo. La petición no lleva
 * cuerpo. El borrado por capas llega en el PR 5 de la fase 2.
 */
export function borrarQuadlet(nombre: string): Promise<QuadletAfectada> {
  return peticion<QuadletAfectada>(`/quadlets/${encodeURIComponent(nombre)}`, {
    method: 'DELETE',
  })
}

import { peticion } from './client'
import type { TrabajoDeAccion } from '../types/modelo'
import type { VistaComprobacion } from '../types/comprobacion'
import type { PlanDeUpdate, TrabajoDeAccion } from '../types/modelo'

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

/** Plan exacto de actualizar seleccionados o todo lo disponible. */
export async function planUpdateGlobal(
  mode: 'selected' | 'all_available',
  services: string[],
): Promise<PlanDeUpdate> {
  const respuesta = await fetch('/api/v1/auto-update/update/plan', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ mode, services }),
  })
  return leerSobre<PlanDeUpdate>(respuesta)
}

/** Ejecuta el plan global confirmado, listas exactas. */
export async function ejecutarUpdateGlobal(
  mode: 'selected' | 'all_available',
  requested: string[],
  plan: PlanDeUpdate,
): Promise<TrabajoDeAccion> {
  const respuesta = await fetch('/api/v1/auto-update/update', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({
      mode,
      requested_services: requested,
      confirmed_services: plan.services.map((servicio) => servicio.service_id),
      confirmed_sources: plan.sources.map((fuente) => fuente.id),
      confirmed_excluded: (plan.excluded ?? []).map((excluido) => excluido.service_id),
    }),
  })
  return leerSobre<TrabajoDeAccion>(respuesta)
}

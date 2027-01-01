import { peticion } from './client'
import type { PlanDeUpdate, TrabajoDeAccion } from '../types/modelo'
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

/** Plan exacto de actualizar seleccionados o todo lo disponible. */
export function planUpdateGlobal(
  mode: 'selected' | 'all_available',
  services: string[],
): Promise<PlanDeUpdate> {
  return peticion<PlanDeUpdate>('/auto-update/update/plan', {
    method: 'POST',
    cuerpo: { mode, services },
  })
}

/** Ejecuta el plan global confirmado, listas exactas. */
export function ejecutarUpdateGlobal(
  mode: 'selected' | 'all_available',
  requested: string[],
  plan: PlanDeUpdate,
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>('/auto-update/update', {
    method: 'POST',
    cuerpo: {
      mode,
      requested_services: requested,
      confirmed_services: plan.services.map((servicio) => servicio.service_id),
      confirmed_sources: plan.sources.map((fuente) => fuente.id),
      confirmed_excluded: (plan.excluded ?? []).map((excluido) => excluido.service_id),
    },
  })
}

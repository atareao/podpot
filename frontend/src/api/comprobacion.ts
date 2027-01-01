import { peticion } from './client'
import type { PlanDeUpdate, PlanDeVueltaAtras, TrabajoDeAccion } from '../types/modelo'
import type { VistaComprobacion, VistaVersionPodpot } from '../types/comprobacion'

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

/** Plan exacto de vuelta atrás manual de un servicio. */
export function planVueltaAtras(archivo: string): Promise<PlanDeVueltaAtras> {
  return peticion<PlanDeVueltaAtras>(
    `/model/entities/${encodeURIComponent(archivo)}/rollback/plan`,
    { method: 'POST', cuerpo: {} },
  )
}

/** Ejecuta la vuelta atrás confirmada, lista exacta. */
export function ejecutarVueltaAtras(
  archivo: string,
  plan: PlanDeVueltaAtras,
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(
    `/model/entities/${encodeURIComponent(archivo)}/rollback`,
    {
      method: 'POST',
      cuerpo: {
        confirmed_services: plan.services.map((servicio) => servicio.service_id),
      },
    },
  )
}

/** Plan exacto de descartar la vuelta atrás de un servicio. */
export function planDescarteVueltaAtras(archivo: string): Promise<PlanDeVueltaAtras> {
  return peticion<PlanDeVueltaAtras>(
    `/model/entities/${encodeURIComponent(archivo)}/rollback/discard/plan`,
    { method: 'POST', cuerpo: {} },
  )
}

/** Ejecuta el descarte confirmado, lista exacta. */
export function ejecutarDescarteVueltaAtras(
  archivo: string,
  plan: PlanDeVueltaAtras,
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(
    `/model/entities/${encodeURIComponent(archivo)}/rollback/discard`,
    {
      method: 'POST',
      cuerpo: {
        confirmed_services: plan.services.map((servicio) => servicio.service_id),
      },
    },
  )
}

/** `POST /api/v1/auto-update/self-version`: solo al pulsar. */
export function comprobarVersionPodpot(): Promise<VistaVersionPodpot> {
  return peticion<VistaVersionPodpot>('/auto-update/self-version', {
    method: 'POST',
    cuerpo: {},
  })
}

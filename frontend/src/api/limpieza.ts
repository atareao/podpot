import { peticion } from './client'
import type { PlanDeLimpieza, SeleccionDeLimpieza } from '../types/limpieza'
import type { TrabajoDeAccion } from '../types/modelo'

/** `POST /api/v1/cleanup/plan`: lista exacta, sin tocar nada. */
export function planLimpieza(): Promise<PlanDeLimpieza> {
  return peticion<PlanDeLimpieza>('/cleanup/plan', { method: 'POST', cuerpo: {} })
}

/** `POST /api/v1/cleanup`: ejecuta la selección como trabajo. */
export function ejecutarLimpieza(
  selection: SeleccionDeLimpieza[],
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>('/cleanup', {
    method: 'POST',
    cuerpo: { selection },
  })
}

import type { ActiveState, QuadletUnit } from '../types/api'

export type EstadoDelStack = 'correcto' | 'parcial' | 'parado'

export interface ResumenDelStack {
  total: number
  funcionando: number
  estado: EstadoDelStack
}

/** Unidades que cuentan como «en marcha» a efectos del indicador del stack. */
export const EN_MARCHA: ReadonlySet<ActiveState> = new Set([
  'active',
  'activating',
  'reloading',
])

/** Unidades ya paradas o bajando: su botón individual de «Parar» no procede. */
export const PARADOS: ReadonlySet<ActiveState> = new Set(['inactive', 'deactivating'])

/** Estados desde los que arrancar tiene sentido (incluye fallidas y mantenimiento). */
export const ACCIONABLES_PARA_START: ReadonlySet<ActiveState> = new Set([
  'inactive',
  'failed',
  'maintenance',
])

/** Estados desde los que parar tiene sentido. */
export const ACCIONABLES_PARA_STOP: ReadonlySet<ActiveState> = EN_MARCHA

/**
 * Estado agregado de un stack, derivado del estado autoritativo de systemd.
 * Un stack vacío está `parado`, nunca `correcto`: no hay nada que esté funcionando.
 */
export function estadoDelStack(unidades: readonly QuadletUnit[]): ResumenDelStack {
  const total = unidades.length
  const funcionando = unidades.filter((unidad) => EN_MARCHA.has(unidad.active_state)).length
  const estado: EstadoDelStack =
    total > 0 && funcionando === total
      ? 'correcto'
      : funcionando === 0
        ? 'parado'
        : 'parcial'
  return { total, funcionando, estado }
}

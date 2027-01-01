/** Espejo de la vista del temporizador nativo del backend. */

import type { Huella } from './editor'

export interface UnidadNativa {
  name: string
  exists: boolean
  load_state?: string
  active_state?: string
  sub_state?: string
  unit_file_state?: string
  fragment_path?: string
  drop_in_paths: string[]
}

export interface DegradadoNativo {
  code: string
  message: string
  remedy: string
}

export interface CalendarioNativo {
  base: string
  spec: string
  next_elapse_at_ms?: number
}

export interface BloqueoHorario {
  code: string
  message: string
  remedy: string
}

export interface HorarioPropio {
  own_time?: string
  fingerprint?: Huella
  drop_ins: string[]
  foreign_drop_ins: string[]
  read_only: boolean
  missing_mount?: string
  blockers: BloqueoHorario[]
}

export interface PoliticaActiva {
  file_name: string
  service_id: string
  card_id: string
  card_name: string
  declared: string
  effective?: string
  pending: boolean
}

export interface VistaTemporizador {
  timer: UnidadNativa
  service: UnidadNativa
  calendars: CalendarioNativo[]
  next_elapse_at_ms?: number
  last_trigger_at_ms?: number
  timer_degraded?: DegradadoNativo
  service_degraded?: DegradadoNativo
  service_command?: string[][]
  prunes_images?: boolean
  schedule: HorarioPropio
  active_policies: PoliticaActiva[]
  warning?: string
  dry_run: string
}

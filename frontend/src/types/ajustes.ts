/** Espejo de la vista de Ajustes del backend. */

export interface HuellaAjustes {
  size: number
  modified_at?: number
  digest: string
}

export interface DegradadoAjustes {
  reason: string
  missing_mount: string
}

export interface EstadoActualizaciones {
  path: string | null
  read_only: DegradadoAjustes | null
  file_error: string | null
  services: number
}

export interface Ajustes {
  default_auto_update: 'none' | 'registry' | 'local' | string
  check_frequency: 'off' | 'hourly' | 'every_6_hours' | 'daily' | 'weekly' | string
  check_time: string
  webhook_update_available: boolean
  webhook_url: string | null
  webhook_state: 'set' | 'disabled' | 'legacy' | 'unset' | string
  webhook_legacy_tapped: boolean
  rollback_window_minutes: number
  rollback_retention_days: number
  language: 'auto' | 'es' | 'en' | string
  origins: Record<string, 'default' | 'file' | 'legacy_env' | string>
  unknown_keys: string[]
  file_error: string | null
  read_only: DegradadoAjustes | null
  path_warnings: string[]
  path: string | null
  fingerprint: HuellaAjustes | null
  update_state: EstadoActualizaciones
}

export interface GuardarAjustes {
  default_auto_update: string
  check_frequency: string
  check_time: string
  webhook_update_available: boolean
  webhook_url: string | null
  rollback_window_minutes: number
  rollback_retention_days: number
  language: string
  fingerprint: HuellaAjustes | null
}

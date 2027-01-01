/** Espejo de la vista de comprobación sin descargar. */

export interface ResultadoDeComprobacion {
  service_id: string
  service_name: string
  card_id: string
  card_name: string
  unit: string
  declared_image?: string
  source_kind: string
  /** `available`, `up_to_date` o `not_checkable`. */
  status: string
  code?: string
  message: string
  remedy?: string
  remote_digest?: string
  current_image_id?: string
  current_image_digest?: string
  resolved_image_id?: string
  checked_at_ms: number
  previous_image_saved?: boolean
  reverted?: boolean
  rollback_blocked_until_ms?: number
}

export interface UltimaComprobacion {
  checked_at_ms: number
  /** `manual`, `dry_run` o `periodic`. */
  origin: string
  available: number
  up_to_date: number
  not_checkable: number
  annotated: boolean
  annotation_error?: string
  missing_mount?: string
  skipped?: number
  skipped_services?: string[]
}

export interface ImagenAnteriorGuardada {
  service_id: string
  service_name: string
  card_id: string
  card_name: string
  unit: string
  declared_image?: string
  previous_image_id?: string
  previous_image_digest?: string
  candidate_image_id?: string
  candidate_digest?: string
  updated_at_ms: number
  origin: string
  reverted?: boolean
  reverted_at_ms?: number
  rollback_blocked_until_ms?: number
  protection_until_ms?: number
}

export interface EstadoPeriodica {
  frequency: string
  time: string
  next_check_at_ms?: number
  timezone: string
  skipped_services: string[]
}

export interface VistaComprobacion {
  last_check?: UltimaComprobacion
  services: ResultadoDeComprobacion[]
  previous_images?: ImagenAnteriorGuardada[]
  periodic?: EstadoPeriodica
}

/** La versión de podpot comprobada al pulsar. */
export interface VistaVersionPodpot {
  current_version: string
  /** `available`, `up_to_date` o `not_checkable`. */
  status: string
  code?: string
  message: string
  remedy?: string
  service_id?: string
  declared_image?: string
  current_digest?: string
  available_digest?: string
  available_version?: string
  checked_at_ms: number
}

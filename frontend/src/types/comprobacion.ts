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
}

export interface UltimaComprobacion {
  checked_at_ms: number
  /** `manual` o `dry_run`. */
  origin: string
  available: number
  up_to_date: number
  not_checkable: number
  annotated: boolean
  annotation_error?: string
  missing_mount?: string
}

export interface VistaComprobacion {
  last_check?: UltimaComprobacion
  services: ResultadoDeComprobacion[]
}

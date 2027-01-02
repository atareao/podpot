/** Espejo del plan de limpieza protegida del backend. */

export interface EspacioDeLimpieza {
  kind: 'estimated' | 'unknown' | 'not_applicable' | string
  bytes?: number
}

export interface ElementoDeLimpieza {
  id: string
  category: string
  name: string
  object_id?: string
  state?: string
  image?: string
  tags: string[]
  digests: string[]
  created_at_ms?: number
  reason: string
  space: EspacioDeLimpieza
  requires_typed_name: boolean
}

export interface CategoriaDeLimpieza {
  id: string
  items: ElementoDeLimpieza[]
  estimated_bytes?: number
  unknown_count: number
  protected_count: number
}

export interface BloqueoDeLimpieza {
  code: string
  message: string
  file_name?: string
  key?: string
  argument?: string
  reason?: string
}

export interface AvisoDeLimpieza {
  code: string
  message: string
  file_name: string
  key: string
  argument: string
  reason: string
}

export interface PlanDeLimpieza {
  generated_at: number
  executable: boolean
  blockers: BloqueoDeLimpieza[]
  image_blockers?: BloqueoDeLimpieza[]
  warnings?: AvisoDeLimpieza[]
  categories: CategoriaDeLimpieza[]
}

export interface SeleccionDeLimpieza {
  category: string
  id: string
  typed_name?: string
}

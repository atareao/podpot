/**
 * Espejo de la API de contenido del editor
 * (`backend/src/editor/mod.rs`, servida en `/api/v1/editor/…`).
 *
 * Abrir devuelve el texto entero con su huella, las copias previas y
 * el estado del generador. Guardar manda texto y huella base; los
 * desenlaces que necesitan detalle lo traen en `error.details`.
 */

/** Huella de contenido: tamaño, fecha y resumen. El resumen manda. */
export interface Huella {
  size: number
  modified_at: number
  digest: string
}

/** Una copia previa restaurable. */
export interface CopiaPrevia {
  id: string
  created_at: number
  actor: string
  fingerprint: Huella
}

/** Estado del generador Quadlet que valida antes de guardar. */
export interface EstadoGenerador {
  available: boolean
  path?: string
  message?: string
  searched_paths: string[]
}

/** Un Quadlet abierto para editar. */
export interface ContenidoAbierto {
  file_name: string
  kind: string
  content: string
  fingerprint: Huella
  backups: CopiaPrevia[]
  generator: EstadoGenerador
  /** La Quadlet propia de podpot: editable sin aplicar hasta reiniciar. */
  protected: boolean
}

/** El resultado de un guardado o una creación que llegó a término. */
export interface GuardadoDeContenido {
  file_name: string
  fingerprint: Huella
  backup_id?: string
  reloaded: boolean
  unchanged: boolean
}

/** Detalle de `content_conflict`: lo que hay en disco ahora. */
export interface DetalleConflicto {
  file_name: string
  current_content: string
  current_fingerprint: Huella
}

/** Detalle de `generator_rejected`: la salida del generador. */
export interface DetalleRechazo {
  output: string
}

/** Detalle de `generator_unavailable`: motivo y rutas buscadas. */
export interface DetalleSinGenerador {
  message: string
  searched_paths: string[]
}

/** Detalle de `backup_unavailable`: el motivo. */
export interface DetalleSinCopia {
  message: string
}

/** Detalle de `reload_failed_after_save`: lo guardado y su copia. */
export interface DetalleRecargaFallida {
  file_name: string
  fingerprint: Huella
  backup_id?: string
  message: string
}

/** Detalle de `content_too_large`: tamaño y límite en bytes. */
export interface DetalleDemasiadoGrande {
  size: number
  limit: number
}

/** Identidad de un referenciado: entidad, clave y valor declarados. */
export interface IdentidadReferencia {
  entity_id: string
  key: string
  value: string
}

/** Un archivo referenciado abierto para editar. */
export interface ReferenciadoAbierto {
  entity_id: string
  key: string
  value: string
  path: string
  real_path: string
  symlink: boolean
  content: string
  fingerprint: Huella
  backups: CopiaPrevia[]
  affected_cards: string[]
  affected_services: string[]
}

/** El resultado de guardar o restaurar un referenciado. */
export interface GuardadoReferenciado {
  entity_id: string
  key: string
  value: string
  path: string
  real_path: string
  symlink: boolean
  fingerprint: Huella
  backup_id?: string
  reloaded: boolean
  unchanged: boolean
  affected_cards: string[]
  affected_services: string[]
}

/** Detalle de `reference_not_editable`: motivo, ruta y montaje. */
export interface DetalleNoEditable {
  reason: string
  path?: string
  missing_mount?: string
}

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
  /** Quién manda la ruta: `declared`, `detected` o `none`. */
  source: string
  /** La versión leída al arrancar; sin ella, desconocida. */
  version?: string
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

/** Detalle de `generator_rejected`: salida y archivo rechazado. */
export interface DetalleRechazo {
  generator_output: string
  file_name?: string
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

/** Un archivo del plan de mover o renombrar, con su huella. */
export interface ArchivoDelPlan {
  file_name: string
  fingerprint: Huella
}

/**
 * El plan exacto de mover o renombrar: origen, destino, si el
 * destino ya existe y los servicios se unen a él, la lista de
 * archivos con su huella y el estado del generador.
 */
export interface PlanDeEtiqueta {
  source_card?: string
  destination_card?: string
  destination_exists: boolean
  destination_services: string[]
  files: ArchivoDelPlan[]
  unchanged: boolean
  generator: EstadoGenerador
}

/** Un archivo ya movido o renombrado, con su copia previa. */
export interface ArchivoMovido {
  file_name: string
  fingerprint: Huella
  backup_id?: string
}

/** El resultado de mover o renombrar que llegó a término. */
export interface ResultadoEtiqueta {
  source_card?: string
  destination_card?: string
  destination_existed: boolean
  files: ArchivoMovido[]
  reloaded: boolean
  unchanged: boolean
}

/** Detalle de `card_move_blocked`: motivo y archivo que bloquea. */
export interface DetalleBloqueoEtiqueta {
  reason: string
  file_name?: string
}

/** Detalle de `partial_card_move`: lo restaurado y lo que no. */
export interface DetalleParcialEtiqueta {
  failed_file: string
  reason: string
  restored: string[]
  not_restored: string[]
  backups: { file_name: string; backup_id: string }[]
}

/** Quién usa un recurso cuyo borrado se bloquea. */
export interface UsoQueBloquea {
  entity_id: string
  card_name?: string
  by_name: boolean
}

/** Un bloqueo del preflight de borrado, con quién lo usa si es por uso. */
export interface BloqueoDeBorrado {
  code: string
  message: string
  file_name?: string
  used_by?: UsoQueBloquea[]
}

/** Un recurso que el borrado conserva, dicho como tal. */
export interface ConservadoEnBorrado {
  id: string
  kind: string
  shared: boolean
  shared_with: string[]
}

/** El objeto real de un recurso, resuelto contra el modelo. */
export interface ObjetoRealDelPlan {
  kind: string
  name: string
  present: boolean | null
  requires_typed_name: boolean
  ambiguous: boolean
}

/**
 * El plan exacto de un borrado por capas: archivos con huella,
 * unidades a parar, conservados, objeto real y bloqueos. Con algún
 * bloqueo, ejecutar no toca nada.
 */
export interface PlanDeBorrado {
  target_type: string
  target_id: string
  target_name: string
  files: ArchivoDelPlan[]
  units_to_stop: { service_id: string; unit: string }[]
  preserved: ConservadoEnBorrado[]
  real_object?: ObjetoRealDelPlan
  blockers: BloqueoDeBorrado[]
  executable: boolean
}

/** El resultado de ejecutar un borrado, por capas y sin resumir de más. */
export interface ResultadoBorrado {
  target_type: string
  target_id: string
  target_name: string
  outcome: string
  stopped: { service_id: string; unit: string; status: string; message?: string }[]
  files: { file_name: string; status: string; backup_id?: string }[]
  reloaded: boolean
  preserved: ConservadoEnBorrado[]
  real_object?: { kind: string; name: string; status: string; message?: string }
  message: string
}

/** Detalle de `delete_blocked`: motivo y quién usa el recurso. */
export interface DetalleBloqueoBorrado {
  reason: string
  file_name?: string
  used_by?: UsoQueBloquea[]
}

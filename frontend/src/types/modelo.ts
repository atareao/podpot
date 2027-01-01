import type { EstadoGenerador } from './editor'
import type { IdentidadPropiaResuelta } from './despliegue'

/**
 * Espejo de la instantánea del modelo (`backend/src/modelo/mod.rs`),
 * servida por `GET /api/v1/model` y su canal en vivo.
 *
 * Tres verdades por entidad: el archivo es la intención, systemd el
 * estado de la unidad y Podman la realidad. Cuando discrepan, la
 * discrepancia viaja explicada; cuando una capa no responde, viaja
 * degradada y sus estados son `null`, nunca inventados.
 */

/** Salud de una capa: `ok` o `degraded`, con explicación si degradó. */
export interface SaludDeCapa {
  status: string
  message?: string
}

/** Salud de las tres capas de la instantánea. */
export interface CapasDelModelo {
  files: SaludDeCapa
  systemd: SaludDeCapa
  podman: SaludDeCapa
}

/** Una discrepancia entre capas, explicada en lenguaje llano. */
export interface Discrepancia {
  code: string
  message: string
  action?: string
  subject: string
}

/** Una referencia ya resuelta contra el modelo. */
export interface ReferenciaDelModelo {
  key: string
  value: string
  kind: string
  resolution: string
  target_id?: string
  target_name?: string
  by_name: boolean
  /** Ruta de archivo ya expandida, si es referencia de archivo. */
  file_path?: string
  /** Ruta real del destino si existe, siguiendo enlaces. */
  real_path?: string
  /** Si se puede abrir en el editor de referenciados. */
  editable: boolean
  /** Por qué no es editable, si no lo es. */
  unavailable_reason?: string
  /** Montaje exacto que falta, en forma `Volume=…`, si procede. */
  missing_mount?: string
  /** Tamaño del destino regular, si existe. */
  size?: number
  /** Fecha de modificación del destino regular, en segundos. */
  modified_at?: number
}

/** La capa de archivo de un servicio o recurso. */
export interface CapaArchivo {
  file_name: string
  path: string
  kind: string
  valid: boolean
  errors: string[]
  size?: number
  modified_at?: number
}

/** La capa systemd: `loaded` es `null` cuando la capa no respondió. */
export interface CapaSystemd {
  expected_unit: string
  loaded: boolean | null
  active_state?: string
  sub_state?: string
  unit_file_state?: string
  load_state?: string
  origin_matches: boolean | null
}

/** La capa Podman: `present` es `null` cuando la capa no respondió. */
export interface CapaPodman {
  expected_name?: string
  present: boolean | null
  id?: string
  name?: string
  state?: string
  image?: string
  image_digest?: string
}

/** Cambio guardado y pendiente de aplicar, derivado sin base de datos. */
export interface CambioPendiente {
  /** `pending`, `unknown` o `none`. */
  status: string
  affected_cards: string[]
  affected_services: string[]
}

/** Política de autoactualización de un servicio. */
export interface PoliticaDeServicio {
  /** Declarada normalizada: `none`, `registry`, `local` o `unsupported`. */
  declared: string
  /** Efectiva desde la etiqueta del contenedor, o `null` sin contenedor. */
  effective: string | null
  /** Declarada aún no efectiva hasta recrear el contenedor. */
  pending: boolean
  warnings: string[]
}

/** Resumen honesto de política de una tarjeta. */
export interface PoliticaDeTarjeta {
  /** `none`, `registry`, `local`, `unsupported` o `mixed`. */
  status: string
  active_services: string[]
  pending_services: string[]
  warnings: string[]
}

/** Estado de vuelta atrás de un servicio. */
export interface EstadoVueltaAtras {
  /** `none`, `available`, `reverted`, `previous_missing`, `expired`, `state_unreadable` o `podman_unavailable`. */
  status: string
  message?: string
  previous_image_id?: string
  candidate_image_id?: string
  candidate_digest?: string
  blocked_until_ms?: number
  protection_until_ms?: number
}

/** Estado de observación automática de un servicio. */
export interface EstadoObservacion {
  /** `none`, `watching`, `cancelled`, `expired`, `reverted_auto`, `reverted` o `blocked`. */
  status: string
  message?: string
  started_at_ms?: number
  until_ms?: number
  signal?: string
  origin?: string
}

/** Un servicio: un `.container` con sus tres verdades. */
export interface ServicioDelModelo {
  /** Identidad: el nombre de archivo. */
  id: string
  name: string
  card_id: string
  card_name: string
  protected: boolean
  state: string
  blocked: boolean
  image?: string
  auto_update?: string
  auto_update_policy: PoliticaDeServicio
  /** Marca de la última comprobación anotada, si sigue vigente. */
  update_available: boolean
  /** Actualización revertida con bloqueo vigente. */
  update_reverted: boolean
  /** Vuelta atrás disponible o motivo de no ofrecerla. */
  rollback: EstadoVueltaAtras
  /** Observación automática tras actualizar. */
  observation: EstadoObservacion
  log_driver?: string
  file: CapaArchivo
  systemd: CapaSystemd
  podman: CapaPodman
  references: ReferenciaDelModelo[]
  dependencies: string[]
  pending_change: CambioPendiente
  discrepancies: Discrepancia[]
}

/** Quién usa un recurso. */
export interface UsoDeRecurso {
  service_id: string
  card_id: string
  card_name: string
}

/** Un recurso sin tarjeta dueña: volumen, red, imagen o build. */
export interface RecursoDelModelo {
  /** Identidad: el nombre de archivo. */
  id: string
  name: string
  kind: string
  state: string
  blocked: boolean
  shared: boolean
  shared_with: string[]
  used_by: UsoDeRecurso[]
  image?: string
  file: CapaArchivo
  systemd: CapaSystemd
  podman: CapaPodman
  references: ReferenciaDelModelo[]
  pending_change: CambioPendiente
  discrepancies: Discrepancia[]
}

/** Una tarjeta: servicios por etiqueta, o uno solo sin ella. */
export interface TarjetaDelModelo {
  id: string
  name: string
  own_card: boolean
  protected: boolean
  state: string
  service_ids: string[]
  resource_ids: string[]
  shared_resource_ids: string[]
  auto_update_policy: PoliticaDeTarjeta
  /** Servicios con actualización disponible vigente. */
  update_available_services: string[]
  /** Servicios revertidos con bloqueo vigente. */
  reverted_services: string[]
  /** Servicios en observación vigente. */
  observed_services: string[]
  pending_change: CambioPendiente
  discrepancies: Discrepancia[]
}

/** Un objeto de Podman sin archivo descubierto: solo lectura. */
export interface ExternoDelModelo {
  id: string
  kind: string
  name: string
  object_id?: string
  state?: string
  image?: string
  used_by: string[]
  discrepancies: Discrepancia[]
}

/** Un archivo de la raíz que podpot no gobierna, visible con motivo. */
export interface NoGobernadoDelModelo {
  file_name: string
  path: string
  reason: string
  message: string
}

/** La instantánea completa del modelo. */
export interface InstantaneaDelModelo {
  generated_at: number
  root: string
  layers: CapasDelModelo
  cards: TarjetaDelModelo[]
  services: ServicioDelModelo[]
  resources: RecursoDelModelo[]
  externals: ExternoDelModelo[]
  unsupported_files: NoGobernadoDelModelo[]
  discrepancies: Discrepancia[]
  /** La identidad propia resuelta contra esta foto. */
  self_identity: IdentidadPropiaResuelta
}

/** Resultado de accionar un elemento: servicio o recurso. */
export interface ResultadoDeElemento {
  id: string
  unit: string
  /** `ok`, `error`, `blocked` o `skipped`. */
  status: string
  active_state?: string
  code?: string
  message?: string
}

/** Resultado de una acción de tarjeta o de entidad, por elemento. */
export interface ResultadoDeAccionDelModelo {
  action: string
  target_type: string
  target_id: string
  /** `ok`, `partial`, `failed` o `blocked`: nunca resume de más. */
  outcome: string
  results: ResultadoDeElemento[]
}

/** Estado de un trabajo de acción. */
export type EstadoDeTrabajo =
  | 'queued'
  | 'running'
  | 'completed'
  | 'completed_with_failures'
  | 'failed'
  | 'cancelled'

/** Un elemento del trabajo con su progreso y resultado. */
export interface ElementoDeTrabajo {
  id: string
  unit: string
  /** `pending`, `running`, `ok`, `error`, `blocked`, `skipped` o `cancelled`. */
  status: string
  active_state?: string
  code?: string
  message?: string
}

/** Una línea de salida retenida del trabajo. */
export interface LineaDeTrabajo {
  timestamp_ms: number
  element_id?: string
  line: string
  truncated: boolean
}

/**
 * Trabajo de acción: lo que contesta accionar con `202` y lo que
 * empuja el canal de trabajos en cada cambio.
 */
export interface TrabajoDeAccion {
  id: string
  kind: string
  actor: string
  target_type: string
  target_id: string
  card_ids: string[]
  state: EstadoDeTrabajo
  outcome?: string
  elements: ElementoDeTrabajo[]
  output: LineaDeTrabajo[]
  output_truncated: boolean
  created_at_ms: number
  started_at_ms?: number
  finished_at_ms?: number
}

/**
 * Respuesta de accionar: trabajo aceptado o bloqueo dicho por el
 * preflight, sin trabajo que finja ejecutarse.
 */
export type RespuestaDeAccion = TrabajoDeAccion | ResultadoDeAccionDelModelo

/** ¿La respuesta es un trabajo aceptado y no un bloqueo? */
export function esTrabajo(respuesta: RespuestaDeAccion): respuesta is TrabajoDeAccion {
  return 'state' in respuesta
}

/** ¿El trabajo ya terminó, de cualquier manera? */
export function trabajoTerminado(trabajo: TrabajoDeAccion): boolean {
  return trabajo.state !== 'queued' && trabajo.state !== 'running'
}

/** Un servicio de la tarjeta dentro del plan de Down. */
export interface ServicioDelDown {
  service_id: string
  unit: string
  /** Si hay que pararlo: ya parado no se acciona. */
  running: boolean
  active_state?: string
}

/** Una red que Down retiraría tras parar la tarjeta. */
export interface RedARetirar {
  /** Archivo `.network` que la declara. */
  id: string
  unit: string
  /** Nombre o id real que se retiraría por Podman. */
  name: string
  present: boolean
  by_name: boolean
}

/** Una red que Down respeta, con su motivo y con quién. */
export interface RedRespetada {
  id?: string
  name: string
  shared_with: string[]
  by_name: boolean
  code: string
  message: string
}

/** Un volumen, imagen o build que Down conserva. */
export interface ConservadoEnDown {
  id: string
  kind: string
  shared: boolean
  shared_with: string[]
}

/** Un bloqueo del preflight de Down. */
export interface BloqueoDeDown {
  code: string
  message: string
  file_name?: string
}

/**
 * El plan exacto de un Down: servicios, redes que se retiran,
 * redes respetadas con motivo, conservados y bloqueos. Ejecutar
 * devuelve estas listas y el servidor bloquea si cambiaron.
 */
export interface PlanDeDown {
  target_type: string
  target_id: string
  target_name: string
  services: ServicioDelDown[]
  networks_to_remove: RedARetirar[]
  networks_preserved: RedRespetada[]
  preserved: ConservadoEnDown[]
  preserved_files: string[]
  blockers: BloqueoDeDown[]
  executable: boolean
}

/** Una tarjeta afectada por construir un `.build`. */
export interface TarjetaAfectadaPorBuild {
  id: string
  name: string
}

/** Un `.build` dentro del plan, deduplicado. */
export interface BuildDelPlan {
  id: string
  unit: string
  /** Imagen resultante declarada, si el modelo la conoce. */
  image?: string
  shared: boolean
  /** Las demás tarjetas que lo usan, por nombre. */
  shared_with: string[]
  affected_cards: TarjetaAfectadaPorBuild[]
  /** Servicios que usarán la imagen nueva en su próximo reinicio. */
  affected_services: string[]
}

/**
 * El plan ligero de un Build: `.build` a construir deduplicados,
 * compartidos con las tarjetas afectadas, avisos y bloqueos.
 * Ejecutar devuelve la lista y el servidor bloquea si cambió.
 */
export interface PlanDeBuild {
  target_type: string
  target_id: string
  target_name: string
  builds: BuildDelPlan[]
  warnings: string[]
  blockers: BloqueoDeDown[]
  executable: boolean
}

/** Un servicio dentro del plan de Update, con su vía y bloqueo. */
export interface ServicioDelPlanDeUpdate {
  service_id: string
  card_id?: string
  card_name?: string
  protected?: boolean
  previous_image_saved?: boolean
  unit: string
  /** Imagen declarada en `Image=`, si la hay. */
  image?: string
  /** Vía: `registry`, `image`, `build` o `local`. */
  source_kind: string
  source_id: string
  /** Imagen que la fuente produce o descarga, si se conoce. */
  source_image?: string
  running: boolean
  state: string
  /** Identificador de la imagen que usa su contenedor. */
  current_image_id?: string
  /** Identificador que resuelve su imagen declarada. */
  resolved_image_id?: string
  /** Bloqueo de este servicio: no detiene al resto. */
  blocker?: BloqueoDeDown
}

/** Una fuente de Update deduplicada dentro del plan. */
export interface FuenteDelPlanDeUpdate {
  id: string
  /** `registry`, `image`, `build` o `local`. */
  kind: string
  image?: string
  unit?: string
  shared: boolean
  shared_with: string[]
  affected_cards: TarjetaAfectadaPorBuild[]
  affected_services: string[]
  blocker?: BloqueoDeDown
}

/**
 * El plan de un Update manual: servicios con su vía, fuentes
 * deduplicadas con compartido y afectadas, avisos, bloqueos y
 * si la propia en marcha pide reautenticación. Ejecutar
 * devuelve las listas y el servidor bloquea si cambiaron.
 */
export interface ExcluidoDelPlanDeUpdate {
  service_id: string
  card_id: string
  card_name: string
  code: string
  message: string
}

/** Confirmación expresa que exige un servicio revertido. */
export interface ConfirmacionRevertido {
  service_id: string
  candidate_digest?: string
  message: string
}

export interface PlanDeUpdate {
  mode?: string
  excluded?: ExcluidoDelPlanDeUpdate[]
  target_type: string
  target_id: string
  target_name: string
  services: ServicioDelPlanDeUpdate[]
  sources: FuenteDelPlanDeUpdate[]
  warnings: string[]
  blockers: BloqueoDeDown[]
  executable: boolean
  requires_reauth: boolean
  rollback_acknowledgements?: ConfirmacionRevertido[]
}

/** Un servicio dentro del plan de vuelta atrás. */
export interface ServicioDeVueltaAtras {
  service_id: string
  service_name: string
  card_id: string
  card_name: string
  unit: string
  running: boolean
  protected: boolean
  state: string
  blocker?: BloqueoDeDown
}

/** El plan exacto de vuelta atrás manual o de su descarte. */
export interface PlanDeVueltaAtras {
  target_type: string
  target_id: string
  target_name: string
  /** `rollback` o `discard`. */
  mode: string
  reference?: string
  previous_image_id?: string
  candidate_image_id?: string
  candidate_digest?: string
  services: ServicioDeVueltaAtras[]
  warnings: string[]
  blockers: BloqueoDeDown[]
  executable: boolean
  requires_reauth: boolean
  protection_until_ms?: number
  blocked_until_ms?: number
}

/** Un archivo del plan de política, con su huella. */
export interface ArchivoDelPlanDePolitica {
  file_name: string
  service_id: string
  card_id: string
  card_name: string
  current_policy: string
  fingerprint: { size: number; modified_at?: number; digest: string }
  changes: boolean
}

/**
 * El plan exacto de un cambio de política: archivos con
 * huella, bloqueos, exclusiones al aplicar el defecto,
 * avisos y si pide reautenticación. Ejecutar devuelve la
 * lista confirmada.
 */
export interface PlanDePolitica {
  target_type: string
  target_id: string
  target_name: string
  policy: string
  files: ArchivoDelPlanDePolitica[]
  unchanged_services: string[]
  blockers: BloqueoDeDown[]
  exclusions: BloqueoDeDown[]
  warnings: string[]
  executable: boolean
  unchanged: boolean
  requires_reauth: boolean
  generator: EstadoGenerador
}

/** Un archivo del resultado de cambiar la política. */
export interface ArchivoDeResultadoDePolitica {
  file_name: string
  /** `changed`, `unchanged` o `failed`. */
  status: string
  fingerprint?: { size: number; modified_at?: number; digest: string }
  backup_id?: string
  message?: string
}

/** El resultado de ejecutar un plan de política. */
export interface ResultadoDePolitica {
  target_type: string
  target_id: string
  target_name: string
  policy: string
  files: ArchivoDeResultadoDePolitica[]
  reloaded: boolean
  unchanged: boolean
  partial: boolean
}

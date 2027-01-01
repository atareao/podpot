/**
 * Espejo de la lectura de despliegue
 * (`backend/src/api/despliegue.rs`, servida en
 * `/api/v1/deployment`): generador gobernado con su versión,
 * identidad propia resuelta y SELinux leído.
 */

import type { EstadoGenerador } from './editor'

/** Una candidata a unidad propia: unidad y Quadlet si se sabe. */
export interface CandidataPropia {
  unit: string
  quadlet?: string
}

/** La identidad propia resuelta contra una foto del modelo. */
export interface IdentidadPropiaResuelta {
  /** `declared`, `detected`, `declared_and_detected`, `conflict`, `ambiguous` o `none`. */
  status: string
  /** Quién manda: `declared`, `detected`, `both`, `conflict` o `none`. */
  source: string
  declared?: CandidataPropia
  detected: CandidataPropia[]
  protected: CandidataPropia[]
  message: string
}

/** El modo SELinux leído y su diagnóstico en llano. */
export interface EstadoSelinux {
  /** `enforcing`, `permissive`, `absent` o `unknown`. */
  status: string
  message: string
}

/** El despliegue tal como lo enseña la zona del panel. */
export interface Despliegue {
  generator: EstadoGenerador
  podman_version?: string
  version_warning?: string
  self_identity: IdentidadPropiaResuelta
  selinux: EstadoSelinux
}

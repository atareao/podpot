/**
 * Espejo de la instantánea de consumo (`backend/src/consumo/mod.rs`),
 * servida por el canal `GET /api/v1/usage/stream`.
 *
 * La identidad de cada muestra es la del modelo —archivo de
 * servicio, tarjeta o identidad de externo—, nunca el nombre crudo
 * del contenedor. Los huecos de la historia viajan como campos
 * ausentes: parado, fallido o degradado no pinta cero.
 */

/** Un punto de la ventana de un contenedor. */
export interface PuntoDeConsumo {
  timestamp_ms: number
  /** CPU en porcentaje de un núcleo; ausente si no se calculó. */
  cpu_percent?: number
  /** Memoria en uso en bytes; ausente si no se midió. */
  memory_bytes?: number
}

/** El consumo de un servicio o un externo contenedor. */
export interface ConsumoDeContenedor {
  id: string
  card_id?: string
  /** `valid`, `pending_cpu`, `absent` o `degraded`. */
  state: string
  reason?: string
  cpu_percent?: number
  memory_bytes?: number
  memory_limit_bytes?: number
  history: PuntoDeConsumo[]
}

/** Un punto de la ventana agregada de una tarjeta. */
export interface PuntoDeTarjeta {
  timestamp_ms: number
  cpu_percent?: number
  memory_bytes?: number
  partial: boolean
}

/** El consumo agregado de una tarjeta, solo de sus servicios. */
export interface ConsumoDeTarjeta {
  id: string
  name: string
  cpu_percent?: number
  memory_bytes?: number
  memory_limit_bytes?: number
  services_running: number
  services_with_sample: number
  services_with_cpu: number
  partial: boolean
  history: PuntoDeTarjeta[]
}

/** La instantánea entera de consumo de un ciclo. */
export interface InstantaneaDeConsumo {
  generated_at_ms: number
  /** `ok` o `degraded` cuando la capa Podman no responde. */
  status: string
  message?: string
  interval_ms: number
  window_samples: number
  cards: ConsumoDeTarjeta[]
  services: ConsumoDeContenedor[]
  externals: ConsumoDeContenedor[]
}

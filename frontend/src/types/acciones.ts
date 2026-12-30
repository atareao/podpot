/**
 * Una acción registrada, tal y como la publica
 * `GET /api/v1/actions`. Nunca lleva contenido editado ni
 * secretos: qué archivo, no qué llevaba dentro.
 */
export interface AccionRegistrada {
  /** Identificador único de la entrada. */
  id: string
  /** La hora en milisegundos desde la época. */
  timestamp_ms: number
  /** El `sub` de quien actuó, o `sin-sesion` en loopback. */
  actor: string
  /** La acción en código estable (`restart`, `login`, …). */
  action: string
  /** Tarjeta, servicio, recurso o archivo del objetivo. */
  target: string
  /** El desenlace en código estable (`ok`, `denied`, …). */
  result: string
}

/** El estado del journal propio al leer últimas acciones. */
export interface EstadoDelJournal {
  /** `ok` si se leyó; `degraded` si no se alcanzó. */
  state: string
  /** El motivo en lenguaje llano, si está degradado. */
  reason?: string
  /** El montaje exacto que falta, si falta uno. */
  missing_mount?: string
}

/** La respuesta de últimas acciones, con su fuente dicha. */
export interface UltimasAcciones {
  /** `journal` con historia, `memory` solo desde el arranque. */
  source: string
  /** El estado del journal propio. */
  journal: EstadoDelJournal
  /** Las acciones, de más reciente a más antigua. */
  actions: AccionRegistrada[]
}

/**
 * Desarrollo de la envoltura única de la API de podpot.
 *
 * - **Éxito:** `{ "data": <T|null> }`.
 * - **Error:** `{ "error": { "code": "<snake_case>", "message": "<texto>",
 *   "details": <opcional> } }`. El detalle estructurado viaja solo cuando
 *   el desenlace lo necesita: conflicto con lo que hay en disco, salida
 *   del generador, rutas buscadas sin generador, copia de la recarga
 *   fallida o tamaño que se pasó del límite.
 *
 * Un cuerpo sin envoltura (un proxy, un HTML de un `502`) no es de fiar: es un
 * error de **protocolo**, no un dato a medio leer.
 */

/** Forma de la respuesta antes de desenvolverla: el código HTTP y el cuerpo crudo. */
export interface RespuestaEnBruto {
  /** Código HTTP de la cabecera. */
  http: number
  /** Cuerpo ya parseado, tal cual (puede no ser un objeto). */
  cuerpo: unknown
}

/** La respuesta es un error de la API: `{error: {code, message}}`. */
export class ErrorDeApi extends Error {
  readonly status: number
  readonly code: string
  readonly details?: unknown

  constructor(status: number, code: string, message: string, details?: unknown) {
    super(message)
    this.name = 'ErrorDeApi'
    this.status = status
    this.code = code
    this.details = details
  }
}

/** La respuesta incumple el protocolo: le falta la envoltura. */
export class ErrorDeProtocolo extends Error {
  readonly status: number

  constructor(status: number, message: string) {
    super(message)
    this.name = 'ErrorDeProtocolo'
    this.status = status
  }
}

/** Código con el que la API dice «no hay sesión». */
export const SIN_SESION = 401

/**
 * ¿El error es un `401` de la API? Es la señal de «sin sesión»: la guarda y la
 * reacción global del cliente de consultas la usan para volver a la portada.
 *
 * Solo cuenta un `ErrorDeApi`: un `401` de la API siempre llega con la envoltura
 * `{error}` (nunca HTML ni redirección), así que un `ErrorDeProtocolo` con el
 * mismo código HTTP no es la señal de sesión.
 */
export function esErrorDeSesion(error: unknown): boolean {
  return error instanceof ErrorDeApi && error.status === SIN_SESION
}

/** Código HTTP con el que la API dice «autenticado, pero sin acceso». */
export const SIN_ACCESO = 403

/**
 * ¿El error es el `403` de lista permitida? Es «autenticado pero no
 * permitido», distinto de «sin sesión»: no se reintenta ni se confunde con
 * un fallo pasajero, y el panel lo enseña como acceso denegado sin enseñar
 * la lista.
 */
export function esErrorSinAcceso(error: unknown): boolean {
  return error instanceof ErrorDeApi && error.status === SIN_ACCESO && error.code === 'forbidden'
}

/**
 * ¿El error es el `403 reauth_required` de una acción delicada? Es
 * «autenticado, pero hace más de 15 minutos»: el panel guía a
 * reautenticarse y vuelve, sin confundirlo con sesión perdida (`401`) ni
 * con acceso denegado por lista (`403 forbidden`).
 */
export function esErrorDeReautenticacion(error: unknown): boolean {
  return (
    error instanceof ErrorDeApi && error.status === SIN_ACCESO && error.code === 'reauth_required'
  )
}

function esObjeto(valor: unknown): valor is Record<string, unknown> {
  return typeof valor === 'object' && valor !== null && !Array.isArray(valor)
}

/**
 * Quita la envoltura y devuelve el `data`.
 *
 * @throws {ErrorDeApi} si el cuerpo trae la envoltura de error, con su código y mensaje.
 * @throws {ErrorDeProtocolo} si el cuerpo no trae ninguna de las dos envolturas.
 */
export function desenvolver<T>(respuesta: RespuestaEnBruto): T {
  const { http, cuerpo } = respuesta

  if (!esObjeto(cuerpo)) {
    throw new ErrorDeProtocolo(
      http,
      `la respuesta (HTTP ${http}) no trae la envoltura de la API: se esperaba un objeto JSON`,
    )
  }

  const error = cuerpo.error
  if (esObjeto(error)) {
    const code = typeof error.code === 'string' && error.code !== '' ? error.code : 'error'
    const message =
      typeof error.message === 'string' && error.message !== ''
        ? error.message
        : `la API contestó ${http}`
    throw new ErrorDeApi(http, code, message, error.details)
  }

  if (!('data' in cuerpo)) {
    throw new ErrorDeProtocolo(
      http,
      `la respuesta (HTTP ${http}) no trae ni \`data\` ni \`error\``,
    )
  }

  return cuerpo.data as T
}

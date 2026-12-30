/**
 * Terminal de un servicio: la URL del WebSocket y el diagnóstico
 * legible de un rechazo.
 *
 * El WebSocket del navegador no expone el cuerpo de la respuesta
 * previa al upgrade: si la apertura se rechaza —sin shell, límites,
 * reautenticación— solo llega un cierre genérico. Por eso el panel,
 * cuando el socket se cierra antes del evento `ready`, pregunta al
 * diagnóstico `POST …/terminal/check`, que repite las comprobaciones
 * de apertura sin abrir sesión ni registrar y contesta el motivo
 * exacto en la envoltura habitual.
 */

import { peticion } from './client'

/** Lo que el diagnóstico contesta cuando abriría. */
export interface DiagnosticoTerminal {
  /** La primera shell de la lista que existe en el contenedor. */
  shell: string
}

/**
 * URL del WebSocket de terminal con el tamaño inicial en la query,
 * en el mismo origen y con el esquema que toca según la página.
 * Sin token: la sesión viaja en su cookie.
 */
export function urlDeTerminal(archivo: string, cols: number, rows: number): string {
  const esquema = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
  const ruta = `/api/v1/model/entities/${encodeURIComponent(archivo)}/terminal/stream`
  return `${esquema}//${window.location.host}${ruta}?cols=${cols}&rows=${rows}`
}

/**
 * `POST /api/v1/model/entities/{file}/terminal/check` — por qué no se
 * pudo abrir, o la shell que abriría si ya se puede. No abre sesión,
 * no reserva hueco y no registra.
 */
export function diagnosticarTerminal(archivo: string): Promise<DiagnosticoTerminal> {
  return peticion<DiagnosticoTerminal>(
    `/model/entities/${encodeURIComponent(archivo)}/terminal/check`,
    { method: 'POST' },
  )
}

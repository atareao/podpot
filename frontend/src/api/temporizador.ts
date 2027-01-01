import { peticion } from './client'
import type { Huella } from '../types/editor'
import type { TrabajoDeAccion } from '../types/modelo'
import type { VistaTemporizador } from '../types/temporizador'

/** `GET /api/v1/auto-update/timer`: vista del temporizador nativo. */
export function vistaTemporizador(): Promise<VistaTemporizador> {
  return peticion<VistaTemporizador>('/auto-update/timer')
}

/** `POST /api/v1/auto-update/timer/enable`: habilitar y arrancar. */
export function activarTemporizador(): Promise<VistaTemporizador> {
  return peticion<VistaTemporizador>('/auto-update/timer/enable', {
    method: 'POST',
    cuerpo: {},
  })
}

/** `POST /api/v1/auto-update/timer/disable`: parar y deshabilitar. */
export function pararTemporizador(): Promise<VistaTemporizador> {
  return peticion<VistaTemporizador>('/auto-update/timer/disable', {
    method: 'POST',
    cuerpo: {},
  })
}

/** `POST /api/v1/auto-update/timer/run`: inmediata como trabajo. */
export function lanzarInmediata(): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>('/auto-update/timer/run', {
    method: 'POST',
    cuerpo: {},
  })
}

/** `POST /api/v1/auto-update/timer/schedule`: hora con drop-in propio. */
export function cambiarHora(
  time: string,
  fingerprint: Huella | undefined,
): Promise<VistaTemporizador> {
  return peticion<VistaTemporizador>('/auto-update/timer/schedule', {
    method: 'POST',
    cuerpo: { time, fingerprint },
  })
}

/** `POST /api/v1/auto-update/timer/schedule/remove`: quitar la hora propia. */
export function quitarHora(
  fingerprint: Huella | undefined,
): Promise<VistaTemporizador> {
  return peticion<VistaTemporizador>('/auto-update/timer/schedule/remove', {
    method: 'POST',
    cuerpo: { fingerprint },
  })
}

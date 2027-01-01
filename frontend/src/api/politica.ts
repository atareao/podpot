import { peticion } from './client'
import type { PoliticaDestino } from '../lib/politica'
import type { PlanDePolitica, ResultadoDePolitica } from '../types/modelo'

/** Desde dónde se cambia la política. */
export type DestinoDePolitica = 'servicio' | 'tarjeta' | 'defecto'

function rutaDePolitica(destino: DestinoDePolitica, id: string): string {
  switch (destino) {
    case 'servicio':
      return `/model/entities/${encodeURIComponent(id)}/auto-update`
    case 'tarjeta':
      return `/model/cards/${encodeURIComponent(id)}/auto-update`
    case 'defecto':
      return '/settings/default-auto-update/apply'
  }
}

/**
 * Plan exacto de un cambio de política sin tocar nada.
 * Al aplicar el defecto la política sale de Ajustes y
 * no del cliente; pide reautenticación reciente.
 */
export function planPolitica(
  destino: DestinoDePolitica,
  id: string,
  politica?: PoliticaDestino,
): Promise<PlanDePolitica> {
  return peticion<PlanDePolitica>(`${rutaDePolitica(destino, id)}/plan`, {
    method: 'POST',
    cuerpo: destino === 'defecto' ? {} : { policy: politica },
  })
}

/**
 * Ejecuta la lista confirmada del plan: reescribe solo
 * la línea `AutoUpdate=` validando con el generador,
 * con copias previas y una recarga, sin reiniciar ni
 * descargar. En el interruptor, membresía cambiada
 * bloquea sin escribir; al aplicar el defecto el
 * parcial se dice por elemento.
 */
export function ejecutarPolitica(
  destino: DestinoDePolitica,
  id: string,
  plan: PlanDePolitica,
): Promise<ResultadoDePolitica> {
  return peticion<ResultadoDePolitica>(rutaDePolitica(destino, id), {
    method: 'POST',
    cuerpo: {
      policy: plan.policy,
      files: plan.files.map((archivo) => ({
        file_name: archivo.file_name,
        fingerprint: archivo.fingerprint,
      })),
    },
  })
}

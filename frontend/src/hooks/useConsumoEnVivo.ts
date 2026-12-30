import { useEffect, useState } from 'react'
import { RUTA_BASE } from '../api/client'
import { desenvolver } from '../api/envelope'
import type { InstantaneaDeConsumo } from '../types/consumo'

/** Canal SSE de consumo, en el mismo origen que el resto de la API. */
export const RUTA_DEL_CANAL_DE_CONSUMO = `${RUTA_BASE}/usage/stream`

/**
 * Mantiene en vivo la instantánea de consumo de podpot.
 *
 * Suscribirse es lo que despierta el colector del servidor y
 * cerrar al desmontar es lo que lo deja dormir tras su gracia:
 * montar la pantalla principal enciende el muestreo y salir
 * lo apaga, sin sondeo en el cliente. Cada evento trae la
 * instantánea entera y reemplaza a la anterior sin reconciliar
 * deltas. Nace a `null` —espera de la primera lectura— y si el
 * canal avisa de error suelta lo viejo: entre la caída y la
 * reconexión nativa de `EventSource`, guiada por el `retry`
 * del servidor, no se pintan cifras de antes como actuales.
 * Un evento ilegible se ignora, como en los demás canales.
 */
export function useConsumoEnVivo(): InstantaneaDeConsumo | null {
  const [instantanea, setInstantanea] = useState<InstantaneaDeConsumo | null>(
    null,
  )

  useEffect(() => {
    const fuente = new EventSource(RUTA_DEL_CANAL_DE_CONSUMO)

    const alRecibir = (evento: MessageEvent<string>): void => {
      let recibida: InstantaneaDeConsumo
      try {
        recibida = desenvolver<InstantaneaDeConsumo>({
          http: 200,
          cuerpo: JSON.parse(evento.data) as unknown,
        })
      } catch {
        return
      }
      setInstantanea(recibida)
    }
    const alFallar = (): void => {
      setInstantanea(null)
    }

    fuente.addEventListener('usage', alRecibir as EventListener)
    fuente.addEventListener('error', alFallar)

    return () => {
      fuente.close()
    }
  }, [])

  return instantanea
}

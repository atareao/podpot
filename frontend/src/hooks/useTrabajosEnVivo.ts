import { useEffect, useMemo, useState } from 'react'
import { RUTA_BASE } from '../api/client'
import { desenvolver } from '../api/envelope'
import type { TrabajoDeAccion } from '../types/modelo'

/** Canal SSE de trabajos, en el mismo origen que el resto de la API. */
export const RUTA_DEL_CANAL_DE_TRABAJOS = `${RUTA_BASE}/jobs/stream`

/**
 * Tipos de acción en curso por unidad: el mapa derivado que
 * alimenta el indicador de progreso de cada fila. Solo cuentan
 * los elementos en curso de trabajos en curso; lo encolado se
 * dice en su tarjeta, no como si ya estuviera accionando.
 */
export type TrabajosEnCurso = Record<string, string[]>

/** Lo que el hook expone: trabajos enteros y progreso por unidad. */
export interface TrabajosEnVivo {
  trabajos: TrabajoDeAccion[]
  porUnidad: TrabajosEnCurso
}

function porUnidadDe(trabajos: TrabajoDeAccion[]): TrabajosEnCurso {
  const porUnidad: TrabajosEnCurso = {}
  for (const trabajo of trabajos) {
    if (trabajo.state !== 'running') continue
    for (const elemento of trabajo.elements) {
      if (elemento.status !== 'running') continue
      const kinds = porUnidad[elemento.unit] ?? []
      kinds.push(trabajo.kind)
      porUnidad[elemento.unit] = kinds
    }
  }
  return porUnidad
}

/**
 * Mantiene, en vivo, los trabajos de acción de podpot.
 *
 * Al conectar llega la instantánea de activos y recientes
 * —recargar a mitad de trabajo lo reencuentra— y después el
 * trabajo entero en cada cambio, que reemplaza por identificador
 * sin reconciliar deltas. Un evento ilegible se ignora y la
 * suscripción se cierra al desmontar; la reconexión es nativa de
 * `EventSource`, guiada por el `retry` del servidor, y al
 * reconectar la instantánea pone al día sin huecos.
 */
export function useTrabajosEnVivo(): TrabajosEnVivo {
  const [porId, setPorId] = useState<Record<string, TrabajoDeAccion>>({})

  useEffect(() => {
    const fuente = new EventSource(RUTA_DEL_CANAL_DE_TRABAJOS)

    const alRecibirInstantanea = (evento: MessageEvent<string>): void => {
      let instantanea: { jobs: TrabajoDeAccion[] }
      try {
        instantanea = desenvolver<{ jobs: TrabajoDeAccion[] }>({
          http: 200,
          cuerpo: JSON.parse(evento.data) as unknown,
        })
      } catch {
        return
      }
      const siguiente: Record<string, TrabajoDeAccion> = {}
      for (const trabajo of instantanea.jobs) {
        siguiente[trabajo.id] = trabajo
      }
      setPorId(siguiente)
    }

    const alRecibirTrabajo = (evento: MessageEvent<string>): void => {
      let trabajo: TrabajoDeAccion
      try {
        trabajo = desenvolver<TrabajoDeAccion>({
          http: 200,
          cuerpo: JSON.parse(evento.data) as unknown,
        })
      } catch {
        return
      }
      setPorId((actual) =>
        actual[trabajo.id] === trabajo
          ? actual
          : { ...actual, [trabajo.id]: trabajo },
      )
    }

    fuente.addEventListener('jobs', alRecibirInstantanea as EventListener)
    fuente.addEventListener('job', alRecibirTrabajo as EventListener)

    return () => {
      fuente.close()
    }
  }, [])

  return useMemo(() => {
    const trabajos = Object.values(porId).sort(
      (a, b) => a.created_at_ms - b.created_at_ms || a.id.localeCompare(b.id),
    )
    return { trabajos, porUnidad: porUnidadDe(trabajos) }
  }, [porId])
}

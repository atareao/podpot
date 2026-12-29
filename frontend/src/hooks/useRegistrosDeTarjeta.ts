import { startTransition, useEffect, useRef, useState } from 'react'
import { RUTA_BASE } from '../api/client'
import { desenvolver } from '../api/envelope'
import type { EstadoDeJournal, LineaDeRegistro } from '../types/api'

/**
 * Canal SSE de logs de una tarjeta.
 *
 * `{id}` es la identidad de tarjeta que publica el modelo
 * (`label:atareao`, `own:web.container`): el `:` viaja codificado.
 */
export function rutaDeRegistrosDeTarjeta(id: string): string {
  return `${RUTA_BASE}/model/cards/${encodeURIComponent(id)}/logs/stream`
}

/** Tope de líneas conservadas en el visor; las más antiguas salen. */
export const MAXIMO_DE_LINEAS = 2000

/** Cada cuánto se vuelca el buffer acumulado en el estado. */
export const INTERVALO_DE_VOLCADO_MS = 150

/** Una línea tal y como la pinta el visor, con clave estable. */
export interface LineaEnVisor extends LineaDeRegistro {
  clave: number
}

/** Estado que expone el hook. */
export interface EstadoDeRegistros {
  lineas: LineaEnVisor[]
  /** Estado del journal: al día o degradado con motivo y montaje. */
  estado: EstadoDeJournal | null
  /** Aviso cuando el canal falla, o `null` si todo va bien. */
  error: string | null
}

function esLineaDeRegistro(valor: unknown): valor is LineaDeRegistro {
  if (typeof valor !== 'object' || valor === null) return false
  const linea = valor as Record<string, unknown>
  return (
    typeof linea.sequence === 'number' &&
    typeof linea.line === 'string' &&
    (linea.origin === 'journal' || linea.origin === 'action') &&
    typeof linea.truncated === 'boolean'
  )
}

function esEstadoDeJournal(valor: unknown): valor is EstadoDeJournal {
  if (typeof valor !== 'object' || valor === null) return false
  const estado = valor as Record<string, unknown>
  return estado.state === 'ok' || estado.state === 'degraded'
}

function desenvolverEvento(evento: MessageEvent<string>): unknown {
  return desenvolver<unknown>({ http: 200, cuerpo: JSON.parse(evento.data) as unknown })
}

/**
 * Mantiene los logs de una tarjeta mientras su visor está abierto.
 *
 * Con `tarjeta` no nula abre `EventSource` al canal de la tarjeta:
 * `log` encola líneas —buffer en ref, volcado por lote en
 * `startTransition`, como siempre—, `log-state` fija el estado del
 * journal y `log-reset` vacía lo acumulado antes de la cola fresca.
 * La reanudación la hace el navegador con `Last-Event-ID` y el
 * servidor repite solo lo posterior; además se descartan secuencias
 * ya vistas, para que ninguna reconexión duplique a la vista.
 *
 * Con `tarjeta` nula no hay suscripción: el canal solo existe con el
 * visor abierto, un lector por tarjeta compartido en el servidor.
 */
export function useRegistrosDeTarjeta(tarjeta: string | null): EstadoDeRegistros {
  const [lineas, setLineas] = useState<LineaEnVisor[]>([])
  const [estado, setEstado] = useState<EstadoDeJournal | null>(null)
  const [error, setError] = useState<string | null>(null)

  const pendientes = useRef<LineaEnVisor[]>([])
  const clave = useRef(0)
  const ultimaSecuencia = useRef(0)
  const volcado = useRef<number | null>(null)

  const [tarjetaActual, setTarjetaActual] = useState<string | null>(tarjeta)
  if (tarjetaActual !== tarjeta) {
    setTarjetaActual(tarjeta)
    setLineas([])
    setEstado(null)
    setError(null)
  }

  useEffect(() => {
    const cancelarVolcado = (): void => {
      if (volcado.current !== null) {
        clearTimeout(volcado.current)
        volcado.current = null
      }
    }
    pendientes.current = []
    clave.current = 0
    ultimaSecuencia.current = 0
    cancelarVolcado()

    if (tarjeta === null) return

    const volcar = (): void => {
      volcado.current = null
      const lote = pendientes.current
      if (lote.length === 0) return
      pendientes.current = []
      startTransition(() => {
        setLineas((actuales) => {
          const unidas = actuales.length === 0 ? lote : [...actuales, ...lote]
          return unidas.length > MAXIMO_DE_LINEAS ? unidas.slice(-MAXIMO_DE_LINEAS) : unidas
        })
        setError(null)
      })
    }

    const programarVolcado = (): void => {
      if (volcado.current !== null) return
      volcado.current = window.setTimeout(volcar, INTERVALO_DE_VOLCADO_MS)
    }

    const fuente = new EventSource(rutaDeRegistrosDeTarjeta(tarjeta))

    const alRecibirLinea = (evento: MessageEvent<string>): void => {
      let linea: unknown
      try {
        linea = desenvolverEvento(evento)
      } catch {
        return
      }
      if (!esLineaDeRegistro(linea)) return
      if (linea.sequence <= ultimaSecuencia.current) return
      ultimaSecuencia.current = linea.sequence
      pendientes.current.push({ ...linea, clave: clave.current++ })
      programarVolcado()
    }

    const alRecibirEstado = (evento: MessageEvent<string>): void => {
      let recibido: unknown
      try {
        recibido = desenvolverEvento(evento)
      } catch {
        return
      }
      if (esEstadoDeJournal(recibido)) setEstado(recibido)
    }

    const alReiniciar = (): void => {
      pendientes.current = []
      ultimaSecuencia.current = 0
      cancelarVolcado()
      setLineas([])
    }

    const alFallar = (): void => {
      setError('No se pudieron leer los registros de la tarjeta.')
    }

    const alAbrir = (): void => {
      setError(null)
    }

    fuente.addEventListener('log', alRecibirLinea as EventListener)
    fuente.addEventListener('log-state', alRecibirEstado as EventListener)
    fuente.addEventListener('log-reset', alReiniciar as EventListener)
    fuente.addEventListener('error', alFallar as EventListener)
    fuente.addEventListener('open', alAbrir as EventListener)

    return () => {
      fuente.close()
      cancelarVolcado()
    }
  }, [tarjeta])

  return { lineas, estado, error }
}

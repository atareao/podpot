import { act, renderHook, waitFor } from '@testing-library/react'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import type { LineaDeRegistro } from '../types/api'
import { useRegistrosDeTarjeta } from './useRegistrosDeTarjeta'

function linea(sequence: number, texto: string): LineaDeRegistro {
  return {
    sequence,
    service_file: 'web.container',
    unit: 'web.service',
    origin: 'journal',
    line: texto,
    truncated: false,
  }
}

beforeEach(() => {
  EventSourceFalso.reset()
})

describe('useRegistrosDeTarjeta', () => {
  it('sin tarjeta no se suscribe', () => {
    const { result, unmount } = renderHook(() => useRegistrosDeTarjeta(null))
    expect(EventSourceFalso.instancias).toHaveLength(0)
    expect(result.current.lineas).toEqual([])
    unmount()
  })

  it('abre el canal de la tarjeta con la identidad codificada', () => {
    const { unmount } = renderHook(() => useRegistrosDeTarjeta('label:atareao'))
    expect(EventSourceFalso.instancias[0]!.url).toBe(
      '/api/v1/model/cards/label%3Aatareao/logs/stream',
    )
    unmount()
    expect(EventSourceFalso.instancias[0]!.cerrado).toBe(true)
  })

  it('acumula líneas con su origen y descarta secuencias repetidas', async () => {
    const { result, unmount } = renderHook(() => useRegistrosDeTarjeta('label:atareao'))
    const fuente = EventSourceFalso.instancias[0]!
    act(() => {
      fuente.emitir('log-state', { data: { state: 'ok' } })
      fuente.emitir('log', { data: linea(1, 'una') })
      fuente.emitir('log', { data: linea(2, 'dos') })
      fuente.emitir('log', { data: linea(2, 'dos repetida') })
      fuente.emitir('log', { data: { line: 'sin contrato' } })
      fuente.emitir('message', { data: linea(3, 'por defecto') })
    })
    await waitFor(() => expect(result.current.lineas).toHaveLength(2))
    expect(result.current.lineas.map((l) => l.line)).toEqual(['una', 'dos'])
    expect(result.current.estado).toEqual({ state: 'ok' })
    unmount()
  })

  it('el estado degradado llega con motivo y montaje', async () => {
    const { result, unmount } = renderHook(() => useRegistrosDeTarjeta('label:atareao'))
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('log-state', {
        data: {
          state: 'degraded',
          reason: 'no se encontró ningún directorio de journal',
          missing_mount: 'Volume=/run/log/journal:/run/log/journal:ro',
        },
      })
    })
    await waitFor(() => expect(result.current.estado?.state).toBe('degraded'))
    expect(result.current.estado?.missing_mount).toContain('/run/log/journal')
    unmount()
  })

  it('el reinicio vacía lo acumulado antes de la cola fresca', async () => {
    const { result, unmount } = renderHook(() => useRegistrosDeTarjeta('label:atareao'))
    const fuente = EventSourceFalso.instancias[0]!
    act(() => {
      fuente.emitir('log', { data: linea(7, 'vieja') })
    })
    await waitFor(() => expect(result.current.lineas).toHaveLength(1))
    act(() => {
      fuente.emitir('log-reset', {})
      fuente.emitir('log', { data: linea(1, 'fresca') })
    })
    await waitFor(() =>
      expect(result.current.lineas.map((l) => l.line)).toEqual(['fresca']),
    )
    unmount()
  })

  it('el error del canal se expone y se limpia al reconectar', async () => {
    const { result, unmount } = renderHook(() => useRegistrosDeTarjeta('label:atareao'))
    const fuente = EventSourceFalso.instancias[0]!
    act(() => {
      fuente.emitir('error', {})
    })
    await waitFor(() => expect(result.current.error).not.toBeNull())
    act(() => {
      fuente.emitir('open', {})
    })
    await waitFor(() => expect(result.current.error).toBeNull())
    unmount()
  })
})

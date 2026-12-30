import { act, renderHook } from '@testing-library/react'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import type { InstantaneaDeConsumo } from '../types/consumo'
import { useConsumoEnVivo } from './useConsumoEnVivo'

function instantanea(cpu: number): InstantaneaDeConsumo {
  return {
    generated_at_ms: 1000,
    status: 'ok',
    interval_ms: 2000,
    window_samples: 60,
    cards: [],
    services: [
      {
        id: 'web.container',
        card_id: 'label:web',
        state: 'valid',
        cpu_percent: cpu,
        memory_bytes: 1024,
        history: [],
      },
    ],
    externals: [],
  }
}

beforeEach(() => {
  EventSourceFalso.reset()
})

describe('useConsumoEnVivo', () => {
  it('abre una única suscripción y nace esperando la primera lectura', () => {
    const { result, unmount } = renderHook(() => useConsumoEnVivo())

    expect(EventSourceFalso.instancias).toHaveLength(1)
    expect(EventSourceFalso.instancias[0]!.url).toBe('/api/v1/usage/stream')
    expect(result.current).toBeNull()

    unmount()
    expect(EventSourceFalso.instancias[0]!.cerrado).toBe(true)
  })

  it('cada evento reemplaza la instantánea entera', () => {
    const { result, unmount } = renderHook(() => useConsumoEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('usage', {
        data: instantanea(10),
      })
    })
    expect(result.current?.services[0]?.cpu_percent).toBe(10)

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('usage', {
        data: instantanea(20),
      })
    })
    expect(result.current?.services[0]?.cpu_percent).toBe(20)

    unmount()
  })

  it('si el canal falla suelta lo viejo y no lo pinta como actual', () => {
    const { result, unmount } = renderHook(() => useConsumoEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('usage', {
        data: instantanea(10),
      })
    })
    expect(result.current).not.toBeNull()

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('error', {})
    })
    expect(result.current).toBeNull()

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('usage', {
        data: instantanea(30),
      })
    })
    expect(result.current?.services[0]?.cpu_percent).toBe(30)

    unmount()
  })

  it('ignora eventos sin la envoltura y el mensaje por defecto', () => {
    const { result, unmount } = renderHook(() => useConsumoEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('usage', { inesperado: true })
    })
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('message', {
        data: instantanea(10),
      })
    })

    expect(result.current).toBeNull()

    unmount()
  })
})

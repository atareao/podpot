import { act, renderHook } from '@testing-library/react'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { trabajoDeAccion } from '../../tests/fixtures'
import { useTrabajosEnVivo } from './useTrabajosEnVivo'

beforeEach(() => {
  EventSourceFalso.reset()
})

describe('useTrabajosEnVivo', () => {
  it('abre una única suscripción al canal SSE de trabajos', () => {
    const { unmount } = renderHook(() => useTrabajosEnVivo())

    expect(EventSourceFalso.instancias).toHaveLength(1)
    expect(EventSourceFalso.instancias[0]!.url).toBe('/api/v1/jobs/stream')

    unmount()
  })

  it('la instantánea inicial reencuentra el trabajo en curso', () => {
    const { result, unmount } = renderHook(() => useTrabajosEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('jobs', {
        data: { jobs: [trabajoDeAccion({ id: 'job-7', kind: 'start' })] },
      })
    })

    expect(result.current.trabajos.map((trabajo) => trabajo.id)).toEqual(['job-7'])
    expect(result.current.porUnidad).toEqual({ 'web.service': ['start'] })

    unmount()
  })

  it('cada cambio reemplaza el trabajo por su identificador', () => {
    const { result, unmount } = renderHook(() => useTrabajosEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('jobs', { data: { jobs: [] } })
    })
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('job', {
        data: trabajoDeAccion({ id: 'job-1', state: 'queued', elements: [
          { id: 'web.container', unit: 'web.service', status: 'pending' },
        ] }),
      })
    })
    // En cola no acciona todavía: no hay progreso por unidad.
    expect(result.current.porUnidad).toEqual({})

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('job', {
        data: trabajoDeAccion({ id: 'job-1', state: 'running' }),
      })
    })
    expect(result.current.trabajos).toHaveLength(1)
    expect(result.current.porUnidad).toEqual({ 'web.service': ['restart'] })

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('job', {
        data: trabajoDeAccion({
          id: 'job-1',
          state: 'completed',
          outcome: 'ok',
          elements: [{ id: 'web.container', unit: 'web.service', status: 'ok' }],
        }),
      })
    })
    expect(result.current.porUnidad).toEqual({})
    expect(result.current.trabajos[0]?.state).toBe('completed')

    unmount()
  })

  it('una instantánea nueva sustituye la anterior entera', () => {
    const { result, unmount } = renderHook(() => useTrabajosEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('jobs', {
        data: { jobs: [trabajoDeAccion({ id: 'job-1' })] },
      })
    })
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('jobs', {
        data: {
          jobs: [
            trabajoDeAccion({
              id: 'job-2',
              target_id: 'label:db',
              elements: [{ id: 'db.container', unit: 'db.service', status: 'running' }],
            }),
          ],
        },
      })
    })

    expect(result.current.trabajos.map((trabajo) => trabajo.id)).toEqual(['job-2'])
    expect(result.current.porUnidad).toEqual({ 'db.service': ['restart'] })

    unmount()
  })

  it('ignora eventos sin la envoltura y el mensaje por defecto', () => {
    const { result, unmount } = renderHook(() => useTrabajosEnVivo())

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('job', { inesperado: true })
    })
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('message', {
        data: trabajoDeAccion(),
      })
    })

    expect(result.current.trabajos).toEqual([])
    expect(result.current.porUnidad).toEqual({})

    unmount()
  })

  it('cierra la suscripción al desmontar', () => {
    const { unmount } = renderHook(() => useTrabajosEnVivo())
    const fuente = EventSourceFalso.instancias[0]!

    expect(fuente.cerrado).toBe(false)

    unmount()

    expect(fuente.cerrado).toBe(true)
  })
})

import { modeloDelPanel, trabajoDeAccion } from '../../tests/fixtures'
import {
  accionDeEntidad,
  accionDeTarjeta,
  cancelarTrabajo,
  obtenerModelo,
  obtenerTrabajo,
} from './modelo'

describe('cliente del modelo', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('obtenerModelo pide /api/v1/model y devuelve la instantánea de `data`', async () => {
    const instantanea = modeloDelPanel()
    const fetch = vi.fn().mockResolvedValue({
      status: 200,
      ok: true,
      text: async () => JSON.stringify({ data: instantanea }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(obtenerModelo()).resolves.toEqual(instantanea)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/model')
  })

  it('accionDeTarjeta y accionDeEntidad hacen POST y devuelven el trabajo del 202', async () => {
    const trabajo = trabajoDeAccion({
      kind: 'stop',
      target_id: 'label:atareao',
      state: 'queued',
    })
    const fetch = vi.fn().mockResolvedValue({
      status: 202,
      ok: true,
      text: async () => JSON.stringify({ data: trabajo }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(accionDeTarjeta('label:atareao', 'stop')).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/model/cards/label%3Aatareao/stop')

    await accionDeEntidad('datos.volume', 'restart')
    expect(String(fetch.mock.calls[1]?.[0])).toBe(
      '/api/v1/model/entities/datos.volume/restart',
    )
  })

  it('obtenerTrabajo y cancelarTrabajo hablan con las rutas de trabajos', async () => {
    const trabajo = trabajoDeAccion({ id: 'job-3', state: 'cancelled', outcome: 'cancelled' })
    const fetch = vi.fn().mockResolvedValue({
      status: 200,
      ok: true,
      text: async () => JSON.stringify({ data: trabajo }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(obtenerTrabajo('job-3')).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/jobs/job-3')

    await expect(cancelarTrabajo('job-3')).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[1]?.[0])).toBe('/api/v1/jobs/job-3/cancel')
    expect(fetch.mock.calls[1]?.[1]).toMatchObject({ method: 'POST' })
  })
})

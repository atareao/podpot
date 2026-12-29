import { modeloDelPanel } from '../../tests/fixtures'
import { accionDeEntidad, accionDeTarjeta, obtenerModelo } from './modelo'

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

  it('accionDeTarjeta y accionDeEntidad hacen POST a las rutas del modelo', async () => {
    const resultado = {
      action: 'stop',
      target_type: 'card',
      target_id: 'label:atareao',
      outcome: 'ok',
      results: [],
    }
    const fetch = vi.fn().mockResolvedValue({
      status: 200,
      ok: true,
      text: async () => JSON.stringify({ data: resultado }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(accionDeTarjeta('label:atareao', 'stop')).resolves.toEqual(resultado)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/model/cards/label%3Aatareao/stop')

    await accionDeEntidad('datos.volume', 'restart')
    expect(String(fetch.mock.calls[1]?.[0])).toBe(
      '/api/v1/model/entities/datos.volume/restart',
    )
  })
})

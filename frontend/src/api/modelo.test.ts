import { modeloDelPanel } from '../../tests/fixtures'
import { obtenerModelo } from './modelo'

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
})

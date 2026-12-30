import { obtenerUltimasAcciones } from './acciones'
import type { UltimasAcciones } from '../types/acciones'

describe('cliente de últimas acciones', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('obtenerUltimasAcciones pide /api/v1/actions y devuelve data', async () => {
    const respuesta: UltimasAcciones = {
      source: 'journal',
      journal: { state: 'ok' },
      actions: [
        {
          id: '1',
          timestamp_ms: 1_767_139_200_000,
          actor: 'sub-1',
          action: 'restart',
          target: 'label:web/web.container',
          result: 'ok',
        },
      ],
    }
    const fetch = vi.fn().mockResolvedValue({
      status: 200,
      ok: true,
      text: async () => JSON.stringify({ data: respuesta }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(obtenerUltimasAcciones()).resolves.toEqual(respuesta)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/actions')
  })
})

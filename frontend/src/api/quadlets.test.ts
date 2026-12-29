import { ErrorDeApi } from './envelope'
import { borrarQuadlet, obtenerQuadlet } from './quadlets'

function respuesta(cuerpo: unknown, status = 201): Response {
  return {
    status,
    text: async () => JSON.stringify(cuerpo),
  } as unknown as Response
}

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('api de lectura y borrado de quadlets', () => {
  it('obtenerQuadlet pide GET a /api/v1/quadlets/{fichero} y devuelve su definición', async () => {
    const fetch = vi.fn().mockResolvedValue(
      respuesta({
        data: {
          name: 'web',
          kind: 'container',
          image: 'docker.io/library/nginx',
          publish_ports: ['8080:80'],
        },
      }),
    )
    vi.stubGlobal('fetch', fetch)

    const detalle = await obtenerQuadlet('web.container')

    expect(detalle.kind).toBe('container')
    expect(detalle.image).toBe('docker.io/library/nginx')
    expect(detalle.publish_ports).toEqual(['8080:80'])
    const [url, init] = fetch.mock.calls[0] as [string, RequestInit]
    expect(url).toBe('/api/v1/quadlets/web.container')
    expect(init.method).toBe('GET')
  })

  it('una consulta de inexistente (404) llega desenvuelta como ErrorDeApi', async () => {
    const fetch = vi.fn().mockResolvedValue(
      respuesta(
        { error: { code: 'not_found', message: 'no existe la quadlet «x.container»' } },
        404,
      ),
    )
    vi.stubGlobal('fetch', fetch)

    await expect(obtenerQuadlet('x.container')).rejects.toMatchObject({
      status: 404,
      code: 'not_found',
      message: 'no existe la quadlet «x.container»',
    })
  })

  it('borrarQuadlet hace DELETE a /api/v1/quadlets/{fichero} sin cuerpo ni content-type', async () => {
    const fetch = vi
      .fn()
      .mockResolvedValue(
        respuesta({
          data: { file_name: 'web.container', unit_name: 'web.service', kind: 'container' },
        }),
      )
    vi.stubGlobal('fetch', fetch)

    const afectada = await borrarQuadlet('web.container')

    expect(afectada.file_name).toBe('web.container')
    const [url, init] = fetch.mock.calls[0] as [string, RequestInit]
    expect(url).toBe('/api/v1/quadlets/web.container')
    expect(init.method).toBe('DELETE')
    expect(init.body).toBeUndefined()
    expect((init.headers as Record<string, string>)['content-type']).toBeUndefined()
  })

  it('un fallo de borrado (404) llega desenvuelto como ErrorDeApi', async () => {
    const fetch = vi.fn().mockResolvedValue(
      respuesta({ error: { code: 'not_found', message: 'no existe la quadlet «x.volume»' } }, 404),
    )
    vi.stubGlobal('fetch', fetch)

    await expect(borrarQuadlet('x.volume')).rejects.toMatchObject({
      status: 404,
      code: 'not_found',
      message: 'no existe la quadlet «x.volume»',
    })
  })
})

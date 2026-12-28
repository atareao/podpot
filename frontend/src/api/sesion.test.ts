import { cerrarLaSesion, obtenerSalud, obtenerSesion, urlDeReautenticacion } from './sesion'

function respuesta(cuerpo: unknown, status = 200): Response {
  return {
    status,
    ok: status >= 200 && status < 300,
    text: async () => JSON.stringify(cuerpo),
  } as unknown as Response
}

beforeEach(() => {
  vi.unstubAllGlobals()
})

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('api de sesión', () => {
  it('obtenerSalud pide /api/v1/health y devuelve el modo de autenticación', async () => {
    const fetch = vi
      .fn()
      .mockResolvedValue(respuesta({ data: { status: 'ok', auth_mode: 'oidc' } }))
    vi.stubGlobal('fetch', fetch)

    const salud = await obtenerSalud()

    expect(salud.auth_mode).toBe('oidc')
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/health')
    const [, init] = fetch.mock.calls[0] as [string, RequestInit]
    expect(init.headers).not.toHaveProperty('x-podpot-request')
  })

  it('obtenerSesion pide /api/v1/auth/session y devuelve la identidad', async () => {
    const fetch = vi
      .fn()
      .mockResolvedValue(respuesta({ data: { sub: 'ana', email: 'ana@example.org' } }))
    vi.stubGlobal('fetch', fetch)

    const sesion = await obtenerSesion()

    expect(sesion.sub).toBe('ana')
    expect(sesion.email).toBe('ana@example.org')
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/auth/session')
  })

  it('cerrarLaSesion hace POST a /api/v1/auth/logout', async () => {
    const fetch = vi.fn().mockResolvedValue(respuesta({ data: null }))
    vi.stubGlobal('fetch', fetch)

    await cerrarLaSesion()

    const [url, init] = fetch.mock.calls[0] as [string, RequestInit]
    expect(url).toBe('/api/v1/auth/logout')
    expect(init.method).toBe('POST')
    expect(init.headers).toMatchObject({ 'x-podpot-request': '1' })
  })
  it('urlDeReautenticacion lleva reauth y el retorno local codificado', () => {
    expect(urlDeReautenticacion('/?editar=web.container')).toBe(
      '/api/v1/auth/login?reauth=1&return_to=%2F%3Feditar%3Dweb.container',
    )
    expect(urlDeReautenticacion('/?reautenticado=1')).toBe(
      '/api/v1/auth/login?reauth=1&return_to=%2F%3Freautenticado%3D1',
    )
  })
})

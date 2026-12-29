import {
  ErrorDeApi,
  ErrorDeProtocolo,
  SIN_ACCESO,
  SIN_SESION,
  esErrorDeReautenticacion,
  esErrorDeSesion,
  desenvolver,
  esErrorSinAcceso,
} from './envelope'

describe('esErrorDeSesion', () => {
  it('un ErrorDeApi 401 es un error de sesión', () => {
    expect(esErrorDeSesion(new ErrorDeApi(401, 'unauthorized', 'sin sesión'))).toBe(true)
  })

  it('un ErrorDeApi de otro estado no lo es', () => {
    expect(esErrorDeSesion(new ErrorDeApi(500, 'boom', 'fallo'))).toBe(false)
    expect(esErrorDeSesion(new ErrorDeApi(404, 'not_found', 'no existe'))).toBe(false)
  })

  it('un ErrorDeProtocolo no lo es, aunque su status sea 401', () => {
    expect(esErrorDeSesion(new ErrorDeProtocolo(401, 'protocolo'))).toBe(false)
  })

  it('un valor que no es de la API no lo es', () => {
    expect(esErrorDeSesion(null)).toBe(false)
    expect(esErrorDeSesion(new Error('genérico'))).toBe(false)
    expect(esErrorDeSesion(undefined)).toBe(false)
  })

  it('SIN_SESION es 401', () => {
    expect(SIN_SESION).toBe(401)
  })
})

describe('esErrorSinAcceso', () => {
  it('un ErrorDeApi 403 forbidden es acceso denegado', () => {
    expect(esErrorSinAcceso(new ErrorDeApi(403, 'forbidden', 'sin acceso'))).toBe(true)
  })

  it('otro 403 u otro estado no lo es', () => {
    expect(esErrorSinAcceso(new ErrorDeApi(403, 'otro', 'sin acceso'))).toBe(false)
    // Un rechazo CSRF, de host o de origen no es pérdida de sesión ni
    // acceso denegado por lista: no descarta la sesión.
    for (const codigo of ['csrf_rejected', 'host_not_allowed', 'origin_not_allowed']) {
      const error = new ErrorDeApi(403, codigo, 'rechazado')
      expect(esErrorSinAcceso(error)).toBe(false)
      expect(esErrorDeSesion(error)).toBe(false)
    }
    expect(esErrorSinAcceso(new ErrorDeApi(401, 'unauthorized', 'sin sesión'))).toBe(false)
  })

  it('SIN_ACCESO es 403', () => {
    expect(SIN_ACCESO).toBe(403)
  })
})

describe('esErrorDeReautenticacion', () => {
  it('un 403 reauth_required pide reautenticarse', () => {
    expect(
      esErrorDeReautenticacion(new ErrorDeApi(403, 'reauth_required', 'reautentícate')),
    ).toBe(true)
  })

  it('no se confunde con sesión perdida ni con acceso denegado', () => {
    const reauth = new ErrorDeApi(403, 'reauth_required', 'reautentícate')
    expect(esErrorDeSesion(reauth)).toBe(false)
    expect(esErrorSinAcceso(reauth)).toBe(false)
    expect(esErrorDeReautenticacion(new ErrorDeApi(403, 'forbidden', 'sin acceso'))).toBe(false)
    expect(esErrorDeReautenticacion(new ErrorDeApi(401, 'unauthorized', 'sin sesión'))).toBe(false)
    expect(esErrorDeReautenticacion(null)).toBe(false)
  })
})

describe('detalle estructurado del error', () => {
  it('desenvolver conserva details cuando el desenlace lo trae', () => {
    try {
      desenvolver({
        http: 409,
        cuerpo: {
          error: {
            code: 'content_conflict',
            message: 'cambió en disco',
            details: { current_content: '[Container]\n' },
          },
        },
      })
      expect.unreachable('tenía que lanzar')
    } catch (error) {
      expect(error).toBeInstanceOf(ErrorDeApi)
      expect((error as ErrorDeApi).details).toEqual({ current_content: '[Container]\n' })
    }
  })

  it('sin details el error no inventa detalle', () => {
    try {
      desenvolver({ http: 404, cuerpo: { error: { code: 'not_found', message: 'no' } } })
      expect.unreachable('tenía que lanzar')
    } catch (error) {
      expect((error as ErrorDeApi).details).toBeUndefined()
    }
  })
})

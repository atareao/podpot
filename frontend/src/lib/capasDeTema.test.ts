import { theme } from 'antd'
import { capasDeTema } from './capasDeTema'

/** Luminancia WCAG relativa, calculada aquí para no depender de la implementación. */
function luminancia(hex: string): number {
  const sinAlmohadilla = hex.replace('#', '')
  const hexadecimal =
    sinAlmohadilla.length === 3
      ? [...sinAlmohadilla].map((c) => c + c).join('')
      : sinAlmohadilla
  const canales = hexadecimal.match(/.{2}/g)?.map((par) => parseInt(par, 16) / 255)
  if (canales === undefined || canales.length !== 3) {
    throw new Error(`Color no hexadecimal: ${hex}`)
  }
  const [rojo, verde, azul] = canales.map((valor) =>
    valor <= 0.03928 ? valor / 12.92 : ((valor + 0.055) / 1.055) ** 2.4,
  )
  return 0.2126 * rojo + 0.7152 * verde + 0.0722 * azul
}

function contraste(uno: string, otro: string): number {
  const claro = Math.max(luminancia(uno), luminancia(otro))
  const oscuro = Math.min(luminancia(uno), luminancia(otro))
  return (claro + 0.05) / (oscuro + 0.05)
}

describe('capasDeTema', () => {
  it('en oscuro deriva los tokens de Ant Design con luminancia estrictamente creciente', () => {
    const tokens = theme.getDesignToken({ algorithm: theme.darkAlgorithm })
    const capas = capasDeTema('dark')

    expect(Object.keys(capas).sort()).toEqual(['elemento', 'pagina', 'tarjeta'])
    expect([capas.pagina, capas.tarjeta, capas.elemento]).toEqual([
      tokens.colorBgLayout,
      tokens.colorBgContainer,
      tokens.colorBgElevated,
    ])

    const valores = [capas.pagina, capas.tarjeta, capas.elemento].map(luminancia)
    expect(valores[0]).toBeLessThan(valores[1]!)
    expect(valores[1]).toBeLessThan(valores[2]!)
  })

  it('en claro define las tres capas sin alterar los tokens de fondo', () => {
    const tokens = theme.getDesignToken({ algorithm: theme.defaultAlgorithm })
    const capas = capasDeTema('light')

    expect(capas.pagina).toBe(tokens.colorBgLayout)
    expect(capas.tarjeta).toBeDefined()
    expect(capas.elemento).toBeDefined()
    expect(luminancia(capas.tarjeta)).toBeGreaterThanOrEqual(luminancia(capas.pagina))
    expect(luminancia(capas.elemento)).toBeGreaterThanOrEqual(luminancia(capas.tarjeta))
  })

  it('el texto del indicador conserva contraste AA sobre el fondo de la tarjeta', () => {
    for (const modo of ['light', 'dark'] as const) {
      const tokens = theme.getDesignToken({
        algorithm: modo === 'dark' ? theme.darkAlgorithm : theme.defaultAlgorithm,
      })
      expect(contraste(tokens.colorTextBase, capasDeTema(modo).tarjeta)).toBeGreaterThanOrEqual(4.5)
    }
  })
})

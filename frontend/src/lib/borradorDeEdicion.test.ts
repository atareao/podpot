import { borrarBorrador, guardarBorrador, leerBorrador } from './borradorDeEdicion'

const VALORES = { name: 'web', kind: 'container' as const, image: 'nginx:nueva' }

beforeEach(() => {
  sessionStorage.clear()
})

describe('borrador de edición', () => {
  it('se guarda y se restaura para la misma Quadlet', () => {
    guardarBorrador('web.container', VALORES)
    expect(leerBorrador('web.container')).toEqual(VALORES)
  })

  it('uno de otra Quadlet no se restaura en la equivocada y se descarta', () => {
    guardarBorrador('web.container', VALORES)
    expect(leerBorrador('db.container')).toBeNull()
    expect(leerBorrador('web.container')).toBeNull()
  })

  it('borrarlo lo deja sin rastro', () => {
    guardarBorrador('web.container', VALORES)
    borrarBorrador()
    expect(leerBorrador('web.container')).toBeNull()
  })

  it('sin borrador no inventa valores', () => {
    expect(leerBorrador('web.container')).toBeNull()
  })
})

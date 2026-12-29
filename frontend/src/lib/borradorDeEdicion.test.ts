import { borrarBorrador, guardarBorrador, leerBorrador } from './borradorDeEdicion'

const BORRADOR = {
  file_name: 'web.container',
  modo: 'editar' as const,
  texto: '[Container]\nImage=nginx:nueva\n',
  huella_base: { size: 10, modified_at: 1, digest: 'abc' },
}

beforeEach(() => {
  sessionStorage.clear()
})

describe('borrador del editor', () => {
  it('se guarda y se restaura para el mismo archivo y modo', () => {
    expect(guardarBorrador(BORRADOR)).toBe(true)
    expect(leerBorrador('web.container', 'editar')).toEqual(BORRADOR)
  })

  it('uno de otro archivo no se restaura en el equivocado y se descarta', () => {
    guardarBorrador(BORRADOR)
    expect(leerBorrador('db.container', 'editar')).toBeNull()
    expect(leerBorrador('web.container', 'editar')).toBeNull()
  })

  it('uno de crear no se restaura editando', () => {
    guardarBorrador({ ...BORRADOR, modo: 'crear' })
    expect(leerBorrador('web.container', 'editar')).toBeNull()
  })

  it('borrarlo lo deja sin rastro', () => {
    guardarBorrador(BORRADOR)
    borrarBorrador()
    expect(leerBorrador('web.container', 'editar')).toBeNull()
  })

  it('sin borrador no inventa texto', () => {
    expect(leerBorrador('web.container', 'editar')).toBeNull()
  })
})

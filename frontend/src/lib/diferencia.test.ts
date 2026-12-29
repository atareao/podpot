import { diferenciaPorLineas } from './diferencia'

describe('diferencia por líneas', () => {
  it('marca quitadas de disco y añadidas del texto propio', () => {
    const diferencia = diferenciaPorLineas(
      '[Container]\nImage=vieja\nPublishPort=8080:80\n',
      '[Container]\nImage=nueva\nPublishPort=8080:80\n',
    )
    expect(diferencia.acotada).toBe(false)
    expect(diferencia.lineas).toEqual([
      { tipo: 'igual', texto: '[Container]' },
      { tipo: 'quitada', texto: 'Image=vieja' },
      { tipo: 'añadida', texto: 'Image=nueva' },
      { tipo: 'igual', texto: 'PublishPort=8080:80' },
    ])
  })

  it('textos iguales no marcan nada', () => {
    const diferencia = diferenciaPorLineas('a\nb\n', 'a\nb\n')
    expect(diferencia.lineas.every((linea) => linea.tipo === 'igual')).toBe(true)
  })

  it('un centro enorme va acotado y se dice', () => {
    const antes = Array.from({ length: 600 }, (_, i) => `vieja-${i}`).join('\n')
    const despues = Array.from({ length: 600 }, (_, i) => `nueva-${i}`).join('\n')
    const diferencia = diferenciaPorLineas(antes, despues)
    expect(diferencia.acotada).toBe(true)
    expect(diferencia.lineas.filter((linea) => linea.tipo === 'quitada')).toHaveLength(600)
    expect(diferencia.lineas.filter((linea) => linea.tipo === 'añadida')).toHaveLength(600)
  })
})

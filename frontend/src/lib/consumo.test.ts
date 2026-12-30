import { dibujarSerie, formatearCpu, formatearMemoria } from './consumo'

describe('formato de cifras de consumo', () => {
  it('CPU con un decimal y coma, y puede pasar de 100', () => {
    expect(formatearCpu(0)).toBe('0,0 %')
    expect(formatearCpu(12.34)).toBe('12,3 %')
    expect(formatearCpu(250)).toBe('250,0 %')
  })

  it('memoria en la unidad binaria que toca', () => {
    expect(formatearMemoria(0)).toBe('0 B')
    expect(formatearMemoria(512)).toBe('512 B')
    expect(formatearMemoria(1536)).toBe('1,5 KiB')
    expect(formatearMemoria(26 * 1024 * 1024)).toBe('26,0 MiB')
    expect(formatearMemoria(3 * 1024 * 1024 * 1024)).toBe('3,0 GiB')
  })
})

describe('geometría de la gráfica de consumo', () => {
  const lienzo = { ancho: 100, alto: 50, margen: 5 }

  it('sin valores no hay máximo ni trazo', () => {
    const serie = dibujarSerie([null, undefined, null], lienzo, 10)
    expect(serie.maximo).toBeNull()
    expect(serie.segmentos).toEqual([])
    expect(serie.sueltos).toEqual([])
  })

  it('el hueco corta el segmento y el punto suelto no se une', () => {
    const serie = dibujarSerie([10, 20, null, 30, null, 40, 50], lienzo, 10)
    expect(serie.maximo).toBe(50)
    expect(serie.segmentos).toHaveLength(2)
    expect(serie.segmentos[0]).toHaveLength(2)
    expect(serie.segmentos[1]).toHaveLength(2)
    expect(serie.sueltos).toHaveLength(1)
  })

  it('el máximo toca el margen superior y el cero el inferior', () => {
    const serie = dibujarSerie([0, 100], lienzo, 10)
    expect(serie.segmentos[0]![0]!.y).toBe(45)
    expect(serie.segmentos[0]![1]!.y).toBe(5)
  })

  it('una serie plana en cero se dibuja abajo, no a media altura', () => {
    const serie = dibujarSerie([0, 0, 0], lienzo, 10)
    expect(serie.maximo).toBe(0)
    for (const punto of serie.segmentos[0]!) {
      expect(punto.y).toBe(45)
    }
  })
})

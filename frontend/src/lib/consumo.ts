/**
 * Formato de cifras de consumo y geometría de su gráfica.
 *
 * Cálculo puro, sin pintar: es la parte que puede mentir en
 * silencio —un cero donde había ausencia, una línea que
 * atraviesa un parado— y se prueba como cálculo.
 */

const UNIDADES = ['B', 'KiB', 'MiB', 'GiB', 'TiB'] as const

/**
 * CPU en porcentaje de un núcleo con un decimal: 100 es un
 * núcleo entero y una tarjeta puede pasar de 100 sin mentir.
 * La coma decimal es la de la casa en español.
 */
export function formatearCpu(cpuPercent: number, idioma: 'es' | 'en' = 'es'): string {
  const cifra = cpuPercent.toFixed(1)
  return `${idioma === 'es' ? cifra.replace('.', ',') : cifra} %`
}

/**
 * Memoria en la unidad binaria que toque, con un decimal
 * salvo bytes enteros: 512 B, 1,5 KiB, 26,0 MiB.
 */
export function formatearMemoria(bytes: number, idioma: 'es' | 'en' = 'es'): string {
  let valor = bytes
  let unidad = 0
  while (valor >= 1024 && unidad < UNIDADES.length - 1) {
    valor /= 1024
    unidad += 1
  }
  if (unidad === 0) return `${Math.round(valor)} B`
  const cifra = valor.toFixed(1)
  return `${idioma === 'es' ? cifra.replace('.', ',') : cifra} ${UNIDADES[unidad]}`
}

/** Un punto ya colocado en el lienzo de la gráfica. */
export interface PuntoDibujado {
  x: number
  y: number
}

/** Una serie lista para dibujar: segmentos y puntos sueltos. */
export interface SerieDibujada {
  /** Máximo de la ventana, la escala de la serie. */
  maximo: number | null
  /** Tramos continuos de dos o más puntos, sin cruzar huecos. */
  segmentos: PuntoDibujado[][]
  /** Puntos con valor rodeados de huecos: se marcan, no se unen. */
  sueltos: PuntoDibujado[]
}

export interface Lienzo {
  ancho: number
  alto: number
  /** Margen interior para que el trazo no se pegue al borde. */
  margen: number
}

/**
 * Coloca una serie de valores —con huecos `null` o ausentes—
 * en el lienzo. La escala es el máximo de la ventana con un
 * suelo: una serie plana en cero se dibuja abajo, no a media
 * altura fingiendo actividad. Donde falta el valor, el
 * segmento se corta; un valor suelto entre huecos queda como
 * punto, sin línea que lo una a nada.
 */
export function dibujarSerie(
  valores: (number | null | undefined)[],
  lienzo: Lienzo,
  sueloDeEscala: number,
): SerieDibujada {
  const presentes = valores.filter(
    (valor): valor is number => valor !== null && valor !== undefined,
  )
  if (presentes.length === 0) {
    return { maximo: null, segmentos: [], sueltos: [] }
  }
  const maximo = Math.max(...presentes)
  const escala = Math.max(maximo, sueloDeEscala)
  const anchoUtil = lienzo.ancho - lienzo.margen * 2
  const altoUtil = lienzo.alto - lienzo.margen * 2
  const paso = valores.length > 1 ? anchoUtil / (valores.length - 1) : 0

  const segmentos: PuntoDibujado[][] = []
  const sueltos: PuntoDibujado[] = []
  let tramo: PuntoDibujado[] = []
  const cerrarTramo = (): void => {
    if (tramo.length >= 2) segmentos.push(tramo)
    else if (tramo.length === 1) sueltos.push(tramo[0]!)
    tramo = []
  }
  valores.forEach((valor, indice) => {
    if (valor === null || valor === undefined) {
      cerrarTramo()
      return
    }
    tramo.push({
      x: lienzo.margen + paso * indice,
      y: lienzo.margen + altoUtil * (1 - valor / escala),
    })
  })
  cerrarTramo()
  return { maximo, segmentos, sueltos }
}

/** El atributo `points` de una polilínea SVG, con un decimal. */
export function puntosDeSegmento(segmento: PuntoDibujado[]): string {
  return segmento
    .map((punto) => `${punto.x.toFixed(1)},${punto.y.toFixed(1)}`)
    .join(' ')
}

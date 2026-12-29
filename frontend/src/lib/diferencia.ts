/**
 * Diferencia por líneas entre lo que hay en disco y lo que se
 * intentaba guardar, calculada en el panel sin dependencia nueva.
 *
 * LCS clásico acotado: si el producto de líneas supera el tope, se
 * recorta el prefijo y el sufijo comunes y el resto se enseña como
 * bloque quitado y bloque añadido, diciendo que va acotada. Nunca
 * se finge una diferencia exacta que no se calculó.
 */

export type TipoDeLinea = 'igual' | 'quitada' | 'añadida'

export interface LineaDeDiferencia {
  tipo: TipoDeLinea
  texto: string
}

export interface Diferencia {
  lineas: LineaDeDiferencia[]
  /** La diferencia va acotada por tamaño: el centro no se alineó. */
  acotada: boolean
}

/** Tope del producto de líneas para alinear con LCS. */
const TOPE_LCS = 250_000

function partir(texto: string): string[] {
  if (texto === '') return []
  const lineas = texto.split('\n')
  if (lineas.at(-1) === '') lineas.pop()
  return lineas
}

/**
 * Diferencia entre `antes` (lo que hay en disco) y `despues` (lo que
 * se intentaba guardar). Las líneas quitadas son de disco y las
 * añadidas, del texto propio.
 */
export function diferenciaPorLineas(antes: string, despues: string): Diferencia {
  const a = partir(antes)
  const b = partir(despues)

  let inicio = 0
  while (inicio < a.length && inicio < b.length && a[inicio] === b[inicio]) inicio += 1
  let finA = a.length
  let finB = b.length
  while (finA > inicio && finB > inicio && a[finA - 1] === b[finB - 1]) {
    finA -= 1
    finB -= 1
  }

  const centroA = a.slice(inicio, finA)
  const centroB = b.slice(inicio, finB)
  const lineas: LineaDeDiferencia[] = a
    .slice(0, inicio)
    .map((texto) => ({ tipo: 'igual' as const, texto }))

  if (centroA.length * centroB.length > TOPE_LCS) {
    for (const texto of centroA) lineas.push({ tipo: 'quitada', texto })
    for (const texto of centroB) lineas.push({ tipo: 'añadida', texto })
    for (const texto of a.slice(finA)) lineas.push({ tipo: 'igual', texto })
    return { lineas, acotada: true }
  }

  // LCS del centro con tabla de longitudes.
  const filas = centroA.length + 1
  const columnas = centroB.length + 1
  const tabla = new Array<number>(filas * columnas).fill(0)
  const en = (i: number, j: number) => tabla[i * columnas + j] ?? 0
  for (let i = centroA.length - 1; i >= 0; i -= 1) {
    for (let j = centroB.length - 1; j >= 0; j -= 1) {
      tabla[i * columnas + j] =
        centroA[i] === centroB[j]
          ? en(i + 1, j + 1) + 1
          : Math.max(en(i + 1, j), en(i, j + 1))
    }
  }

  let i = 0
  let j = 0
  while (i < centroA.length && j < centroB.length) {
    if (centroA[i] === centroB[j]) {
      lineas.push({ tipo: 'igual', texto: centroA[i] ?? '' })
      i += 1
      j += 1
    } else if (en(i + 1, j) >= en(i, j + 1)) {
      lineas.push({ tipo: 'quitada', texto: centroA[i] ?? '' })
      i += 1
    } else {
      lineas.push({ tipo: 'añadida', texto: centroB[j] ?? '' })
      j += 1
    }
  }
  while (i < centroA.length) {
    lineas.push({ tipo: 'quitada', texto: centroA[i] ?? '' })
    i += 1
  }
  while (j < centroB.length) {
    lineas.push({ tipo: 'añadida', texto: centroB[j] ?? '' })
    j += 1
  }
  for (const texto of a.slice(finA)) lineas.push({ tipo: 'igual', texto })

  return { lineas, acotada: false }
}

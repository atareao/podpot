/**
 * Borrador del editor que sobrevive al salto de reautenticación.
 *
 * Solo se guarda en el momento de saltar a reautenticarse —cuando
 * guardar contestó `reauth_required`— y solo en `sessionStorage`:
 * muere con la pestaña, se restaura al volver a la misma ruta y se
 * borra al guardar o cancelar. No es un autoguardado: editar sin
 * step-up no deja rastro. Si no cabe, quien salta lo sabe antes de
 * saltar y avisa; el salto no se hace a ciegas perdiendo el texto.
 */

import type { Huella, IdentidadReferencia } from '../types/editor'

/** Clave única: hay como mucho un borrador, el del editor en curso. */
const CLAVE = 'podpot:borrador-de-edicion'

export interface BorradorDeEditor {
  /** Archivo que se estaba editando o creando. */
  file_name: string
  /** Editar uno existente, crear uno nuevo o editar un referenciado. */
  modo: 'editar' | 'crear' | 'referenciado'
  /** El texto entero tal como se intentó guardar. */
  texto: string
  /** Huella base de la apertura, si editaba. */
  huella_base?: Huella
  /** Identidad declarada, si es un referenciado. */
  identidad?: IdentidadReferencia
}

/**
 * Guarda el borrador antes de saltar a reautenticarse. Devuelve si
 * cupo: si no, quien llama avisa antes de saltar.
 */
export function guardarBorrador(borrador: BorradorDeEditor): boolean {
  try {
    sessionStorage.setItem(CLAVE, JSON.stringify(borrador))
    return true
  } catch {
    return false
  }
}

/**
 * Lee el borrador si es de `fileName` y del mismo modo. Uno de otro
 * archivo no se restaura en el equivocado: se descarta.
 */
export function leerBorrador(
  fileName: string,
  modo: 'editar' | 'crear' | 'referenciado',
): BorradorDeEditor | null {
  try {
    const crudo = sessionStorage.getItem(CLAVE)
    if (crudo === null) return null
    const borrador = JSON.parse(crudo) as Partial<BorradorDeEditor>
    if (
      borrador.file_name !== fileName ||
      borrador.modo !== modo ||
      typeof borrador.texto !== 'string'
    ) {
      borrarBorrador()
      return null
    }
    return borrador as BorradorDeEditor
  } catch {
    return null
  }
}

/** Borra el borrador: al guardar, al cancelar o al descartarlo. */
export function borrarBorrador(): void {
  try {
    sessionStorage.removeItem(CLAVE)
  } catch {
    // Nada que borrar si no hay almacenamiento.
  }
}

/**
 * Borrador de edición que sobrevive al salto de reautenticación.
 *
 * Solo se guarda en el momento de saltar a reautenticarse —cuando guardar
 * contestó `reauth_required`— y solo en `sessionStorage`: muere con la
 * pestaña, se restaura al volver a la misma Quadlet y se borra al guardar
 * o cancelar. No es un autoguardado: editar sin step-up no deja rastro.
 */

import type { PeticionDeCreacion } from '../types/api'

/** Clave única: hay como mucho un borrador, el de la edición en curso. */
const CLAVE = 'podpot:borrador-de-edicion'

interface Borrador {
  /** Fichero de la Quadlet que se estaba editando. */
  file_name: string
  /** Valores del formulario tal como se intentaron guardar. */
  valores: PeticionDeCreacion
}

/** Guarda el borrador de `fileName` antes de saltar a reautenticarse. */
export function guardarBorrador(fileName: string, valores: PeticionDeCreacion): void {
  try {
    const borrador: Borrador = { file_name: fileName, valores }
    sessionStorage.setItem(CLAVE, JSON.stringify(borrador))
  } catch {
    // Sin almacenamiento (modo privado, cuota): se pierde el borrador,
    // no la reautenticación. El salto sigue igual.
  }
}

/**
 * Lee el borrador si es de `fileName`. Uno de otra Quadlet no se restaura
 * en la equivocada: se descarta.
 */
export function leerBorrador(fileName: string): PeticionDeCreacion | null {
  try {
    const crudo = sessionStorage.getItem(CLAVE)
    if (crudo === null) return null
    const borrador = JSON.parse(crudo) as Partial<Borrador>
    if (borrador.file_name !== fileName || borrador.valores === undefined) {
      borrarBorrador()
      return null
    }
    return borrador.valores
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

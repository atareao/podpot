import type { ReactNode } from 'react'
import { ProveedorDeIdioma } from '../src/i18n/Idioma'
import { diccionario as diccionarioEs } from '../src/i18n/es'
import { diccionario as diccionarioEn } from '../src/i18n/en'
import type { Idioma } from '../src/i18n/tipos'

/**
 * Envuelve una prueba en un idioma fijo con su diccionario
 * ya cargado: sin servidor y sin carga diferida, para que
 * las aserciones por texto exacto sean deterministas.
 */
export function ConIdioma({
  children,
  idioma = 'es',
}: {
  children: ReactNode
  idioma?: Idioma
}) {
  return (
    <ProveedorDeIdioma
      fijo={{
        idioma,
        diccionario: idioma === 'es' ? diccionarioEs : diccionarioEn,
      }}
    >
      {children}
    </ProveedorDeIdioma>
  )
}

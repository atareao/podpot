import type { Clave, DiccionarioCompleto, Idioma, PreferenciaIdioma } from './tipos'

/** Parámetros nombrados de una frase; `count` elige el plural. */
export type Parametros = Record<string, string | number>

/** Función de traducción de un diccionario cargado. */
export type Traductor = (clave: Clave, parametros?: Parametros) => string

/**
 * Traduce una clave interpolando parámetros nombrados
 * entre llaves y eligiendo la forma de plural por
 * `Intl.PluralRules` del idioma. Sin motor de mensajes:
 * dos idiomas y textos de la casa no piden más.
 */
export function crearTraductor(
  diccionario: DiccionarioCompleto,
  idioma: Idioma,
): Traductor {
  const plurales = new Intl.PluralRules(idioma === 'es' ? 'es-ES' : 'en-GB')
  return (clave, parametros = {}) => {
    const texto = diccionario[clave]
    const frase =
      typeof texto === 'string'
        ? texto
        : plurales.select(Number(parametros.count ?? 0)) === 'one'
          ? texto.one
          : texto.other
    return frase.replace(/\{([a-zA-Z]+)\}/g, (entero, nombre: string) =>
      nombre in parametros ? String(parametros[nombre]) : entero,
    )
  }
}

/** ¿El diccionario trae esta clave cruda? Para errores por código. */
export function tieneClave(diccionario: DiccionarioCompleto, clave: string): clave is Clave {
  return clave in diccionario
}

/** Idioma efectivo: el expreso, o el del navegador en automático. */
export function idiomaEfectivo(
  preferencia: PreferenciaIdioma,
  idiomaNavegador: string,
): Idioma {
  if (preferencia !== 'auto') return preferencia
  return idiomaNavegador.toLowerCase().startsWith('es') ? 'es' : 'en'
}

/** Locale de fechas y números del idioma, sin cambiar el dato. */
export function localeDe(idioma: Idioma): string {
  return idioma === 'es' ? 'es-ES' : 'en-GB'
}

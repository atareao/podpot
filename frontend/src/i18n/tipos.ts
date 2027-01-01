import type { shell } from './es/shell'
import type { home } from './es/home'
import type { settings } from './es/settings'
import type { errors } from './es/errors'

/** Un texto: frase con parámetros o formas de plural por clave. */
export type Texto = string | { one: string; other: string }

/** La forma de un diccionario: las claves del español, textos en el idioma que sea. */
export type Diccionario<T> = { [K in keyof T]: Texto }

/** El diccionario entero de un idioma, por zonas. */
export type DiccionarioCompleto = Diccionario<
  typeof shell & typeof home & typeof settings & typeof errors
>

/** Clave de traducción conocida: una que falta no compila. */
export type Clave = keyof DiccionarioCompleto

/** Idioma efectivo del panel. */
export type Idioma = 'es' | 'en'

/** Preferencia guardada: automática según el navegador, o expresa. */
export type PreferenciaIdioma = 'auto' | Idioma

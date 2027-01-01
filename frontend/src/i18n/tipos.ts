import type { shell } from './es/shell'
import type { home } from './es/home'
import type { settings } from './es/settings'
import type { errors } from './es/errors'
import type { cards } from './es/cards'
import type { dialogs } from './es/dialogs'
import type { editor } from './es/editor'
import type { updates } from './es/updates'
import type { cleanup } from './es/cleanup'
import type { terminal } from './es/terminal'
import type { logs } from './es/logs'

/** Un texto: frase con parámetros o formas de plural por clave. */
export type Texto = string | { one: string; other: string }

/** La forma de un diccionario: las claves del español, textos en el idioma que sea. */
export type Diccionario<T> = { [K in keyof T]: Texto }

/** El diccionario entero de un idioma, por zonas. */
export type DiccionarioCompleto = Diccionario<
  typeof shell & typeof home & typeof settings & typeof errors & typeof cards & typeof dialogs & typeof editor & typeof updates & typeof cleanup & typeof terminal & typeof logs
>

/** Clave de traducción conocida: una que falta no compila. */
export type Clave = keyof DiccionarioCompleto

/** Idioma efectivo del panel. */
export type Idioma = 'es' | 'en'

/** Preferencia guardada: automática según el navegador, o expresa. */
export type PreferenciaIdioma = 'auto' | Idioma

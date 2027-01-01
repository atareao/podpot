import { shell } from './shell'
import { home } from './home'
import { settings } from './settings'
import { errors } from './errors'
import type { DiccionarioCompleto } from '../tipos'

/** Diccionario español entero, cargado en diferido por idioma. */
export const diccionario: DiccionarioCompleto = { ...shell, ...home, ...settings, ...errors }

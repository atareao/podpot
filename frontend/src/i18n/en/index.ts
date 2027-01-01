import { shell } from './shell'
import { home } from './home'
import { settings } from './settings'
import { errors } from './errors'
import type { DiccionarioCompleto } from '../tipos'

/** Whole English dictionary, loaded deferred by language. */
export const diccionario: DiccionarioCompleto = { ...shell, ...home, ...settings, ...errors }

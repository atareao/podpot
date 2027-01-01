import { shell } from './shell'
import { home } from './home'
import { settings } from './settings'
import { errors } from './errors'
import { cards } from './cards'
import { dialogs } from './dialogs'
import { editor } from './editor'
import { updates } from './updates'
import { cleanup } from './cleanup'
import { terminal } from './terminal'
import { logs } from './logs'
import type { DiccionarioCompleto } from '../tipos'

/** Diccionario español entero, cargado en diferido por idioma. */
export const diccionario: DiccionarioCompleto = { ...shell, ...home, ...settings, ...errors, ...cards, ...dialogs, ...editor, ...updates, ...cleanup, ...terminal, ...logs }

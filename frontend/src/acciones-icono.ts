import { createElement } from 'react'
import type { ReactNode } from 'react'
import { PlayCircleOutlined, StopOutlined, ReloadOutlined, EditOutlined, FileTextOutlined, DeleteOutlined, CodeOutlined } from '@ant-design/icons'
import type { Traductor } from './i18n/traduccion'
import type { Clave } from './i18n/tipos'

export type AccionNombre = 'start' | 'stop' | 'restart' | 'edit' | 'logs' | 'borrar' | 'terminal'

export interface AccionIcono {
  icono: ReactNode
  nombre: (identidad: string) => string
}

/**
 * Etiqueta visible de cada acción por clave de traducción: única
 * fuente de las palabras que aparecen en los tooltips y en los
 * nombres accesibles de los botones, en ambos idiomas.
 */
const ETIQUETAS: Record<AccionNombre, Clave> = {
  start: 'cards.action.start',
  stop: 'cards.action.stop',
  restart: 'cards.action.restart',
  edit: 'cards.action.edit',
  logs: 'cards.action.logs',
  borrar: 'cards.action.delete',
  terminal: 'cards.action.terminal',
}

const ICONOS: Record<AccionNombre, ReactNode> = {
  start: createElement(PlayCircleOutlined),
  stop: createElement(StopOutlined),
  restart: createElement(ReloadOutlined),
  edit: createElement(EditOutlined),
  logs: createElement(FileTextOutlined),
  borrar: createElement(DeleteOutlined),
  terminal: createElement(CodeOutlined),
}

/** Etiqueta del tooltip de una acción, sin la identidad de la fila. */
export function etiquetaDeAccion(t: Traductor, accion: AccionNombre): string {
  return t(ETIQUETAS[accion])
}

export function iconoYAccion(t: Traductor, accion: AccionNombre): AccionIcono {
  const etiqueta = t(ETIQUETAS[accion])
  return {
    icono: ICONOS[accion],
    nombre: (identidad) => `${etiqueta} ${identidad}`,
  }
}

import type { Traductor } from './i18n/traduccion'
import type { Clave } from './i18n/tipos'
import type { AccionDeUnidad } from './types/api'

/**
 * Participio de cada acción de control, para los avisos del panel,
 * por clave de traducción: es la fuente única de las etiquetas de
 * las acciones en ambos idiomas; la usan tanto la notificación al
 * accionar como el indicador de progreso (ver
 * `etiquetaDeAccionEnCurso`).
 */
export const VERBOS: Record<
  | AccionDeUnidad
  | 'down'
  | 'build'
  | 'update'
  | 'cleanup'
  | 'auto-update-run'
  | 'update-check'
  | 'rollback'
  | 'rollback-discard'
  | 'rollback-auto',
  Clave
> = {
  start: 'cards.verb.start',
  stop: 'cards.verb.stop',
  restart: 'cards.verb.restart',
  down: 'cards.verb.down',
  build: 'cards.verb.build',
  update: 'cards.verb.update',
  cleanup: 'cards.verb.cleanup',
  'auto-update-run': 'cards.verb.autoUpdateRun',
  'update-check': 'cards.verb.updateCheck',
  rollback: 'cards.verb.rollback',
  'rollback-discard': 'cards.verb.rollbackDiscard',
  'rollback-auto': 'cards.verb.rollbackAuto',
}

/**
 * Etiqueta legible del tipo de job en curso, en el idioma vigente.
 *
 * Traduce las acciones conocidas con `VERBOS` y cae al `kind` crudo de systemd
 * (`reload`, `verify`, …) si no está en el mapa: mejor un texto sin traducir que
 * un hueco en blanco.
 */
export function etiquetaDeAccionEnCurso(t: Traductor, kind: string): string {
  const clave = VERBOS[kind as keyof typeof VERBOS]
  return clave === undefined ? kind : t(clave)
}

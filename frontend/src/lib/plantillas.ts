/**
 * Plantillas mínimas de creación como texto.
 *
 * Cada camino de creación termina en el editor con la plantilla
 * precargada y la etiqueta ya puesta donde toca; el contenido final
 * es texto libre que juzga el generador al guardar. La plantilla de
 * servicio lleva la política por defecto de Ajustes, enseñada en el
 * editor antes de guardar.
 */

export type TipoDeRecurso = 'volume' | 'network' | 'image' | 'build'

export const TIPOS_DE_RECURSO: TipoDeRecurso[] = ['volume', 'network', 'image', 'build']

/** El charset del stem y del nombre de tarjeta, espejo del backend. */
export function nombreValido(nombre: string): boolean {
  return /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(nombre) && nombre.length <= 200
}

/**
 * Plantilla de servicio: imagen de ejemplo, política por
 * defecto de Ajustes tras la imagen si no es `none` y
 * etiqueta si hay tarjeta.
 */
export function plantillaDeServicio(tarjeta?: string, politica = 'none'): string {
  const etiqueta = tarjeta ? `Label=podpot.stack=${tarjeta}\n` : ''
  const autoUpdate =
    politica === 'registry' || politica === 'local' ? `AutoUpdate=${politica}\n` : ''
  return `[Container]\nImage=docker.io/library/nginx:latest\n${autoUpdate}${etiqueta}`
}

/** Plantilla mínima válida de cada recurso, sin etiqueta: no tiene dueña. */
export function plantillaDeRecurso(tipo: TipoDeRecurso, nombre: string): string {
  switch (tipo) {
    case 'volume':
      return '[Volume]\n'
    case 'network':
      return '[Network]\n'
    case 'image':
      return '[Image]\nImage=docker.io/library/nginx:latest\n'
    case 'build':
      return `[Build]\nFile=Containerfile\nImageTag=localhost/${nombre}:latest\n`
  }
}

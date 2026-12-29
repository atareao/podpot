/**
 * Plantillas mínimas de creación como texto.
 *
 * Cada camino de creación termina en el editor con la plantilla
 * precargada y la etiqueta ya puesta donde toca; el contenido final
 * es texto libre que juzga el generador al guardar. La plantilla no
 * escribe `AutoUpdate=`: la política de actualización llega en la
 * fase 5 y se dice en la página de creación.
 */

export type TipoDeRecurso = 'volume' | 'network' | 'image' | 'build'

export const TIPOS_DE_RECURSO: TipoDeRecurso[] = ['volume', 'network', 'image', 'build']

/** El charset del stem y del nombre de tarjeta, espejo del backend. */
export function nombreValido(nombre: string): boolean {
  return /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(nombre) && nombre.length <= 200
}

/** Plantilla de servicio: imagen de ejemplo y etiqueta si hay tarjeta. */
export function plantillaDeServicio(tarjeta?: string): string {
  const etiqueta = tarjeta ? `Label=podpot.stack=${tarjeta}\n` : ''
  return `[Container]\nImage=docker.io/library/nginx:latest\n${etiqueta}`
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

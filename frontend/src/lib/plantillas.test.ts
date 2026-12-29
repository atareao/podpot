import { nombreValido, plantillaDeRecurso, plantillaDeServicio } from './plantillas'

describe('plantillas de creación', () => {
  it('el servicio lleva la etiqueta de su tarjeta y sin AutoUpdate', () => {
    const plantilla = plantillaDeServicio('atareao')
    expect(plantilla).toContain('Label=podpot.stack=atareao')
    expect(plantilla).not.toContain('AutoUpdate=')
  })

  it('el recurso nace sin etiqueta', () => {
    for (const tipo of ['volume', 'network', 'image', 'build'] as const) {
      expect(plantillaDeRecurso(tipo, 'web')).not.toContain('podpot.stack')
    }
    expect(plantillaDeRecurso('build', 'web')).toContain('ImageTag=localhost/web:latest')
  })

  it('el nombre se valida con el charset del stem', () => {
    expect(nombreValido('web-1.prod')).toBe(true)
    expect(nombreValido('con espacio')).toBe(false)
    expect(nombreValido('../fuera')).toBe(false)
    expect(nombreValido('')).toBe(false)
  })
})

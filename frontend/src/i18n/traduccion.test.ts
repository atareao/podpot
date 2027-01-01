import { diccionario as es } from './es'
import { diccionario as en } from './en'
import { crearTraductor, idiomaEfectivo } from './traduccion'

function parametrosDe(texto: string): string[] {
  return [...texto.matchAll(/\{([a-zA-Z]+)\}/g)].map((m) => m[1]!).sort()
}

describe('diccionarios por idioma', () => {
  it('paridad de claves, textos no vacíos y parámetros que casan', () => {
    expect(Object.keys(en).sort()).toEqual(Object.keys(es).sort())
    for (const clave of Object.keys(es) as Array<keyof typeof es>) {
      const a = es[clave]
      const b = en[clave]
      const textosA = typeof a === 'string' ? [a] : [a.one, a.other]
      const textosB = typeof b === 'string' ? [b] : [b.one, b.other]
      expect(textosA.every((t) => t.trim() !== ''), clave).toBe(true)
      expect(textosB.every((t) => t.trim() !== ''), clave).toBe(true)
      expect(
        textosB.map(parametrosDe),
        clave,
      ).toEqual(textosA.map(parametrosDe))
    }
  })

  it('interpola parámetros y resuelve plurales en ambos idiomas', () => {
    const tEs = crearTraductor(es, 'es')
    const tEn = crearTraductor(en, 'en')
    expect(tEs('home.cardName', { name: 'web' })).toBe('Tarjeta web')
    expect(tEn('home.cardName', { name: 'web' })).toBe('Card web')
    expect(tEs('settings.policyApplied', { count: 1 })).toContain('en 1 archivo,')
    expect(tEs('settings.policyApplied', { count: 3 })).toContain('en 3 archivos,')
    expect(tEn('settings.policyApplied', { count: 1 })).toContain('to 1 file,')
    expect(tEn('settings.policyApplied', { count: 3 })).toContain('to 3 files,')
  })

  it('automático sigue al navegador y lo expreso manda', () => {
    expect(idiomaEfectivo('auto', 'es-ES')).toBe('es')
    expect(idiomaEfectivo('auto', 'en-US')).toBe('en')
    expect(idiomaEfectivo('auto', 'fr-FR')).toBe('en')
    expect(idiomaEfectivo('es', 'en-US')).toBe('es')
    expect(idiomaEfectivo('en', 'es-ES')).toBe('en')
  })
})

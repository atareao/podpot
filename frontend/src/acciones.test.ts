import { etiquetaDeAccionEnCurso, VERBOS } from './acciones'
import { crearTraductor } from './i18n/traduccion'
import { diccionario as es } from './i18n/es'
import { diccionario as en } from './i18n/en'

const tEs = crearTraductor(es, 'es')
const tEn = crearTraductor(en, 'en')

describe('etiquetaDeAccionEnCurso', () => {
  it('traduce las acciones conocidas a su participio en español', () => {
    expect(etiquetaDeAccionEnCurso(tEs, 'start')).toBe('arrancada')
    expect(etiquetaDeAccionEnCurso(tEs, 'stop')).toBe('parada')
    expect(etiquetaDeAccionEnCurso(tEs, 'restart')).toBe('reiniciada')
    expect(etiquetaDeAccionEnCurso(tEs, 'down')).toBe('bajada')
    expect(etiquetaDeAccionEnCurso(tEs, 'build')).toBe('construida')
    expect(etiquetaDeAccionEnCurso(tEs, 'update')).toBe('actualizada')
  })

  it('cae al tipo crudo de systemd si no lo conoce', () => {
    expect(etiquetaDeAccionEnCurso(tEs, 'reload')).toBe('reload')
  })

  it('traduce las acciones conocidas a su participio en inglés', () => {
    expect(etiquetaDeAccionEnCurso(tEn, 'start')).toBe('started')
    expect(etiquetaDeAccionEnCurso(tEn, 'rollback-auto')).toBe('rolled back automatically')
  })

  it('los participios salen del mapa compartido `VERBOS`', () => {
    for (const [accion, verbo] of Object.entries(VERBOS)) {
      expect(etiquetaDeAccionEnCurso(tEs, accion)).toBe(tEs(verbo))
    }
  })
})

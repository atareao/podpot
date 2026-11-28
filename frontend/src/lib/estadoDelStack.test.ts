import { unidad } from '../../tests/fixtures'
import { estadoDelStack } from './estadoDelStack'
import type { ResumenDelStack } from './estadoDelStack'

function enMarcha(estados: Parameters<typeof unidad>[0]['active_state'][]) {
  return estados.map((active_state, indice) =>
    unidad({ name: `db-${indice}.service`, file_name: `db-${indice}.container`, stack: 'db', active_state }),
  )
}

describe('estadoDelStack', () => {
  it('devuelve correcto cuando todas las unidades están en marcha', () => {
    const resumen: ResumenDelStack = estadoDelStack(
      enMarcha(['active', 'active', 'active', 'active', 'active']),
    )

    expect(resumen).toEqual({ total: 5, funcionando: 5, estado: 'correcto' })
  })

  it('devuelve parcial con el contador (4/5) cuando falta una unidad', () => {
    expect(estadoDelStack(enMarcha(['active', 'active', 'active', 'active', 'inactive']))).toEqual({
      total: 5,
      funcionando: 4,
      estado: 'parcial',
    })
  })

  it('devuelve parado con cero en marcha aunque haya unidades fallidas', () => {
    expect(estadoDelStack(enMarcha(['inactive', 'failed', 'maintenance', 'inactive']))).toEqual({
      total: 4,
      funcionando: 0,
      estado: 'parado',
    })
  })

  it('un stack vacío está parado y no es correcto', () => {
    expect(estadoDelStack([])).toEqual({ total: 0, funcionando: 0, estado: 'parado' })
  })

  it('cuenta activating y reloading como unidades en marcha', () => {
    expect(
      estadoDelStack(enMarcha(['activating', 'reloading', 'active', 'inactive'])),
    ).toEqual({ total: 4, funcionando: 3, estado: 'parcial' })
    expect(estadoDelStack(enMarcha(['activating', 'reloading', 'active']))).toEqual({
      total: 3,
      funcionando: 3,
      estado: 'correcto',
    })
  })
})

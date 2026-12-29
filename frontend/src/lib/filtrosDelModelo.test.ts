import {
  externoDelModelo,
  modeloDelPanel,
  recursoDelModelo,
  servicioDelModelo,
} from '../../tests/fixtures'
import { estadosDelModelo, filtrarModelo, tiposDelModelo } from './filtrosDelModelo'

function modelo() {
  const web = servicioDelModelo({
    id: 'web.container',
    card_id: 'label:atareao',
    card_name: 'atareao',
    references: [
      {
        key: 'Volume',
        value: 'datos.volume:/data',
        kind: 'resource',
        resolution: 'file',
        target_id: 'datos.volume',
        by_name: false,
        editable: false,
      },
    ],
  })
  const db = servicioDelModelo({
    id: 'db.container',
    card_id: 'label:atareao',
    card_name: 'atareao',
    state: 'failed',
  })
  const solo = servicioDelModelo({ id: 'solo.container', state: 'stopped' })
  const datos = recursoDelModelo({
    id: 'datos.volume',
    used_by: [{ service_id: 'web.container', card_id: 'label:atareao', card_name: 'atareao' }],
  })
  const red = recursoDelModelo({ id: 'app.network', state: 'not_created' })
  return modeloDelPanel({
    services: [web, db, solo],
    resources: [datos, red],
    externals: [externoDelModelo({ id: 'container:ajeno', name: 'ajeno' })],
    unsupported_files: [
      {
        file_name: 'viejo.pod',
        path: '/raiz/viejo.pod',
        reason: 'unsupported',
        message: 'los .pod no se gobiernan',
      },
    ],
  })
}

describe('filtrarModelo', () => {
  it('sin filtros enseña tarjetas, recursos, externos y no gobernados', () => {
    const filtrado = filtrarModelo(modelo(), { busqueda: '', tipo: null, estado: null })
    expect(filtrado.tarjetas.map(({ tarjeta }) => tarjeta.name)).toEqual(['atareao', 'solo'])
    expect(filtrado.recursos.map((recurso) => recurso.id)).toEqual([
      'datos.volume',
      'app.network',
    ])
    expect(filtrado.externos).toHaveLength(1)
    expect(filtrado.noGobernados).toHaveLength(1)
  })

  it('buscar una tarjeta enseña sus servicios y los recursos que referencia', () => {
    const filtrado = filtrarModelo(modelo(), { busqueda: 'atareao', tipo: null, estado: null })
    expect(filtrado.tarjetas).toHaveLength(1)
    expect(filtrado.tarjetas[0]!.servicios.map((servicio) => servicio.id)).toEqual([
      'web.container',
      'db.container',
    ])
    expect(filtrado.recursos.map((recurso) => recurso.id)).toEqual(['datos.volume'])
    expect(filtrado.externos).toHaveLength(0)
  })

  it('buscar un recurso enseña la tarjeta donde vive', () => {
    const filtrado = filtrarModelo(modelo(), { busqueda: 'datos', tipo: null, estado: null })
    expect(filtrado.tarjetas.map(({ tarjeta }) => tarjeta.name)).toEqual(['atareao'])
    expect(filtrado.recursos.map((recurso) => recurso.id)).toEqual(['datos.volume'])
  })

  it('el tipo acota la zona y el estado se combina', () => {
    const porTipo = filtrarModelo(modelo(), { busqueda: '', tipo: 'network', estado: null })
    expect(porTipo.tarjetas).toHaveLength(0)
    expect(porTipo.recursos.map((recurso) => recurso.id)).toEqual(['app.network'])

    const combinado = filtrarModelo(modelo(), {
      busqueda: '',
      tipo: 'container',
      estado: 'failed',
    })
    expect(combinado.tarjetas).toHaveLength(1)
    expect(combinado.tarjetas[0]!.servicios.map((servicio) => servicio.id)).toEqual([
      'db.container',
    ])
    expect(combinado.recursos).toHaveLength(0)
  })

  it('tipos y estados salen de la instantánea', () => {
    expect(tiposDelModelo(modelo())).toEqual([
      'container',
      'external',
      'network',
      'unsupported',
      'volume',
    ])
    expect(estadosDelModelo(modelo())).toContain('failed')
    expect(estadosDelModelo(modelo())).toContain('not_created')
  })
})

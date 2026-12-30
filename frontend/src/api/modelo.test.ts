import { modeloDelPanel, trabajoDeAccion } from '../../tests/fixtures'
import {
  accionDeEntidad,
  accionDeTarjeta,
  cancelarTrabajo,
  ejecutarBuild,
  ejecutarUpdate,
  obtenerModelo,
  obtenerTrabajo,
  planBuild,
  planUpdate,
} from './modelo'
import type { PlanDeBuild, PlanDeUpdate } from '../types/modelo'

describe('cliente del modelo', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('obtenerModelo pide /api/v1/model y devuelve la instantánea de `data`', async () => {
    const instantanea = modeloDelPanel()
    const fetch = vi.fn().mockResolvedValue({
      status: 200,
      ok: true,
      text: async () => JSON.stringify({ data: instantanea }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(obtenerModelo()).resolves.toEqual(instantanea)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/model')
  })

  it('accionDeTarjeta y accionDeEntidad hacen POST y devuelven el trabajo del 202', async () => {
    const trabajo = trabajoDeAccion({
      kind: 'stop',
      target_id: 'label:atareao',
      state: 'queued',
    })
    const fetch = vi.fn().mockResolvedValue({
      status: 202,
      ok: true,
      text: async () => JSON.stringify({ data: trabajo }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(accionDeTarjeta('label:atareao', 'stop')).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/model/cards/label%3Aatareao/stop')

    await accionDeEntidad('datos.volume', 'restart')
    expect(String(fetch.mock.calls[1]?.[0])).toBe(
      '/api/v1/model/entities/datos.volume/restart',
    )
  })

  it('obtenerTrabajo y cancelarTrabajo hablan con las rutas de trabajos', async () => {
    const trabajo = trabajoDeAccion({ id: 'job-3', state: 'cancelled', outcome: 'cancelled' })
    const fetch = vi.fn().mockResolvedValue({
      status: 200,
      ok: true,
      text: async () => JSON.stringify({ data: trabajo }),
    } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(obtenerTrabajo('job-3')).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[0]?.[0])).toBe('/api/v1/jobs/job-3')

    await expect(cancelarTrabajo('job-3')).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[1]?.[0])).toBe('/api/v1/jobs/job-3/cancel')
    expect(fetch.mock.calls[1]?.[1]).toMatchObject({ method: 'POST' })
  })

  it('planBuild y ejecutarBuild hablan con tarjeta y ficha', async () => {
    const plan: PlanDeBuild = {
      target_type: 'card',
      target_id: 'label:atareao',
      target_name: 'atareao',
      builds: [
        {
          id: 'app.build',
          unit: 'app-build.service',
          shared: false,
          shared_with: [],
          affected_cards: [{ id: 'label:atareao', name: 'atareao' }],
          affected_services: ['web.container'],
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
    }
    const trabajo = trabajoDeAccion({
      kind: 'build',
      target_id: 'label:atareao',
      state: 'queued',
    })
    const fetch = vi
      .fn()
      .mockResolvedValueOnce({
        status: 200,
        ok: true,
        text: async () => JSON.stringify({ data: plan }),
      } as unknown as Response)
      .mockResolvedValueOnce({
        status: 202,
        ok: true,
        text: async () => JSON.stringify({ data: trabajo }),
      } as unknown as Response)
      .mockResolvedValueOnce({
        status: 200,
        ok: true,
        text: async () => JSON.stringify({ data: plan }),
      } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(planBuild('tarjeta', 'label:atareao')).resolves.toEqual(plan)
    expect(String(fetch.mock.calls[0]?.[0])).toBe(
      '/api/v1/model/cards/label%3Aatareao/build/plan',
    )

    await expect(
      ejecutarBuild('tarjeta', 'label:atareao', plan),
    ).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[1]?.[0])).toBe(
      '/api/v1/model/cards/label%3Aatareao/build',
    )
    expect(fetch.mock.calls[1]?.[1]).toMatchObject({ method: 'POST' })

    await planBuild('entidad', 'app.build')
    expect(String(fetch.mock.calls[2]?.[0])).toBe(
      '/api/v1/model/entities/app.build/build/plan',
    )
  })
  it('planUpdate y ejecutarUpdate hablan con tarjeta y ficha', async () => {
    const plan: PlanDeUpdate = {
      target_type: 'card',
      target_id: 'label:atareao',
      target_name: 'atareao',
      services: [
        {
          service_id: 'web.container',
          unit: 'web.service',
          image: 'nginx',
          source_kind: 'registry',
          source_id: 'registry:docker.io/library/nginx:latest',
          source_image: 'nginx',
          running: true,
          state: 'running',
        },
      ],
      sources: [
        {
          id: 'registry:docker.io/library/nginx:latest',
          kind: 'registry',
          image: 'nginx',
          shared: false,
          shared_with: [],
          affected_cards: [{ id: 'label:atareao', name: 'atareao' }],
          affected_services: ['web.container'],
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
      requires_reauth: false,
    }
    const trabajo = trabajoDeAccion({
      kind: 'update',
      target_id: 'label:atareao',
      state: 'queued',
    })
    const fetch = vi
      .fn()
      .mockResolvedValueOnce({
        status: 200,
        ok: true,
        text: async () => JSON.stringify({ data: plan }),
      } as unknown as Response)
      .mockResolvedValueOnce({
        status: 202,
        ok: true,
        text: async () => JSON.stringify({ data: trabajo }),
      } as unknown as Response)
      .mockResolvedValueOnce({
        status: 200,
        ok: true,
        text: async () => JSON.stringify({ data: plan }),
      } as unknown as Response)
    vi.stubGlobal('fetch', fetch)

    await expect(planUpdate('tarjeta', 'label:atareao')).resolves.toEqual(plan)
    expect(String(fetch.mock.calls[0]?.[0])).toBe(
      '/api/v1/model/cards/label%3Aatareao/update/plan',
    )

    await expect(
      ejecutarUpdate('tarjeta', 'label:atareao', plan),
    ).resolves.toEqual(trabajo)
    expect(String(fetch.mock.calls[1]?.[0])).toBe(
      '/api/v1/model/cards/label%3Aatareao/update',
    )
    expect(fetch.mock.calls[1]?.[1]).toMatchObject({ method: 'POST' })

    await planUpdate('entidad', 'app.image')
    expect(String(fetch.mock.calls[2]?.[0])).toBe(
      '/api/v1/model/entities/app.image/update/plan',
    )
  })
})

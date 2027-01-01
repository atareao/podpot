import { act, render, screen, waitFor } from '@testing-library/react'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { modeloDesdeUnidades, trabajoDeAccion, unidad } from '../../tests/fixtures'
import { cancelarTrabajo, obtenerModelo } from '../api/modelo'
import type { UnidadDePrueba } from '../../tests/fixtures'
import Unidades from './unidades'
import { ConIdioma } from '../../tests/idioma'

// La capa de red se dobla entera: esta prueba solo ejercita el canal de trabajos.
vi.mock('../api/modelo', () => ({
  obtenerModelo: vi.fn(),
  accionDeTarjeta: vi.fn(),
  accionDeEntidad: vi.fn(),
  obtenerTrabajo: vi.fn(),
  cancelarTrabajo: vi.fn(),
  planDownTarjeta: vi.fn(),
  ejecutarDownTarjeta: vi.fn(),
  planBuild: vi.fn(),
  ejecutarBuild: vi.fn(),
  planUpdate: vi.fn(),
  ejecutarUpdate: vi.fn(),
}))

vi.mock('../api/acciones', () => ({
  obtenerUltimasAcciones: vi.fn().mockResolvedValue({
    source: 'memory',
    journal: { state: 'degraded', reason: 'sin journal en la prueba' },
    actions: [],
  }),
}))

vi.mock('../api/despliegue', () => ({
  obtenerDespliegue: vi.fn().mockResolvedValue({
    generator: {
      available: true,
      path: '/usr/lib/systemd/user-generators/podman-user-generator',
      searched_paths: [],
      source: 'detected',
      version: '5.4.2',
    },
    podman_version: '5.4.2',
    self_identity: {
      status: 'detected',
      source: 'detected',
      detected: [{ unit: 'podpot.service', quadlet: 'podpot.container' }],
      protected: [{ unit: 'podpot.service', quadlet: 'podpot.container' }],
      message: 'identidad propia detectada en la prueba',
    },
    selinux: { status: 'absent', message: 'sin SELinux en la prueba' },
  }),
}))

vi.mock('../api/quadlets', () => ({
  obtenerQuadlet: vi.fn(),
}))

// Las copias previas de la ficha hablan con la API del editor.
vi.mock('../api/editor', () => ({
  abrirContenido: vi.fn(),
  guardarContenido: vi.fn(),
  crearContenido: vi.fn(),
  estadoDelGenerador: vi.fn(),
  listarCopias: vi.fn().mockResolvedValue([]),
  abrirReferenciado: vi.fn(),
  guardarReferenciado: vi.fn(),
  listarCopiasReferenciado: vi.fn().mockResolvedValue([]),
  restaurarCopiaReferenciado: vi.fn(),
  restaurarCopia: vi.fn(),
  planMoverServicio: vi.fn(),
  moverServicio: vi.fn(),
  planRenombrarTarjeta: vi.fn(),
  renombrarTarjeta: vi.fn(),
  planBorrarEntidad: vi.fn(),
  borrarEntidad: vi.fn(),
  planBorrarTarjeta: vi.fn(),
  borrarTarjeta: vi.fn(),
}))

/**
 * Doble de la carga inicial: las pruebas escriben unidades y aquí se
 * convierten a la instantánea del modelo que la página consume ahora.
 */
const cargarUnidades = {
  mockResolvedValue(unidades: UnidadDePrueba[]) {
    vi.mocked(obtenerModelo).mockResolvedValue(modeloDesdeUnidades(unidades))
    return cargarUnidades
  },
  mockResolvedValueOnce(unidades: UnidadDePrueba[]) {
    vi.mocked(obtenerModelo).mockResolvedValueOnce(modeloDesdeUnidades(unidades))
    return cargarUnidades
  },
  mockRejectedValueOnce(error: unknown) {
    vi.mocked(obtenerModelo).mockRejectedValueOnce(error)
    return cargarUnidades
  },
}

function montar() {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <ConIdioma>
          <MemoryRouter>
            <Unidades />
          </MemoryRouter>
        </ConIdioma>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

/** La suscripción al canal de trabajos entre las abiertas por la pantalla. */
function canalDeTrabajos(): EventSourceFalso {
  return EventSourceFalso.instancias.find((fuente) => fuente.url === '/api/v1/jobs/stream')!
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
})

describe('progreso de acciones por trabajo', () => {
  it('marca la unidad y la tarjeta en curso con el trabajo de la instantánea', async () => {
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', active_state: 'inactive', sub_state: 'dead' }),
    ])

    montar()
    expect(await screen.findByText('web.service')).toBeInTheDocument()

    act(() => {
      canalDeTrabajos().emitir('jobs', {
        data: { jobs: [trabajoDeAccion({ id: 'job-7', kind: 'start' })] },
      })
    })

    expect(await screen.findByText('arrancada')).toBeInTheDocument()
    expect(screen.getByText('En curso: arrancada')).toBeInTheDocument()
  })

  it('deja de marcar al terminar el trabajo', async () => {
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])

    montar()
    expect(await screen.findByText('web.service')).toBeInTheDocument()

    act(() => {
      canalDeTrabajos().emitir('job', {
        data: trabajoDeAccion({ id: 'job-7', kind: 'restart' }),
      })
    })
    expect(await screen.findByText('reiniciada')).toBeInTheDocument()

    act(() => {
      canalDeTrabajos().emitir('job', {
        data: trabajoDeAccion({
          id: 'job-7',
          kind: 'restart',
          state: 'completed',
          outcome: 'ok',
          elements: [{ id: 'web.container', unit: 'web.service', status: 'ok' }],
        }),
      })
    })

    await waitFor(() => expect(screen.queryByText('reiniciada')).not.toBeInTheDocument())
    expect(screen.queryByText('En curso: reiniciada')).not.toBeInTheDocument()
  })

  it('el trabajo en cola se dice en cola y se cancela desde la tarjeta', async () => {
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])
    vi.mocked(cancelarTrabajo).mockResolvedValue(
      trabajoDeAccion({ id: 'job-9', kind: 'stop', state: 'cancelled', outcome: 'cancelled' }),
    )

    montar()
    expect(await screen.findByText('web.service')).toBeInTheDocument()

    act(() => {
      canalDeTrabajos().emitir('job', {
        data: trabajoDeAccion({
          id: 'job-9',
          kind: 'stop',
          state: 'queued',
          elements: [{ id: 'web.container', unit: 'web.service', status: 'pending' }],
        }),
      })
    })

    expect(await screen.findByText('En cola: parada')).toBeInTheDocument()
    // En cola no acciona: la unidad no lleva indicador en curso.
    expect(screen.queryByText('parada')).not.toBeInTheDocument()

    act(() => {
      screen
        .getByRole('button', { name: 'Cancelar el trabajo en cola de la tarjeta web' })
        .click()
    })
    await waitFor(() => expect(cancelarTrabajo).toHaveBeenCalledWith('job-9'))
  })

  it('sigue funcionando sin el canal de trabajos', async () => {
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])

    montar()

    expect(await screen.findByText('web.service')).toBeInTheDocument()
    expect(screen.queryByLabelText(/Acción en curso/)).not.toBeInTheDocument()
  })

  it('cierra la suscripción al canal de trabajos al desmontar', async () => {
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])

    const { unmount } = montar()
    expect(await screen.findByText('web.service')).toBeInTheDocument()

    const fuente = canalDeTrabajos()
    expect(fuente.cerrado).toBe(false)

    unmount()

    expect(fuente.cerrado).toBe(true)
  })
})

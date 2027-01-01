import { act, render, screen } from '@testing-library/react'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { modeloDesdeUnidades, unidad } from '../../tests/fixtures'
import { obtenerModelo } from '../api/modelo'
import type { UnidadDePrueba } from '../../tests/fixtures'
import Unidades from './unidades'
import { ConIdioma } from '../../tests/idioma'

// La capa de red se dobla entera: esta prueba solo ejercita el canal SSE.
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

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
})

describe('panel en vivo', () => {
  it('refleja el cambio de estado de una quadlet sin acción del usuario', async () => {
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', active_state: 'inactive', sub_state: 'dead' }),
    ])

    montar()

    expect(await screen.findByText('Parada')).toBeInTheDocument()

    // Un cambio hecho fuera del panel llega como instantánea por el canal.
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('model', {
        data: modeloDesdeUnidades([
          unidad({ name: 'web.service', active_state: 'active', sub_state: 'running' }),
        ]),
      })
    })

    expect(await screen.findByText('En ejecución')).toBeInTheDocument()
    expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(1)
  })

  it('con un evento ilegible conserva el listado de la carga inicial', async () => {
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])

    montar()

    expect(await screen.findByText('web.service')).toBeInTheDocument()

    // Un evento que no cumple el contrato del canal no debe tumbar la vista: la
    // lista de la carga inicial se queda como está y no se repite la petición.
    act(() => {
      EventSourceFalso.instancias[0]!.emitir('model', { inesperado: true })
    })

    expect(screen.getByText('web.service')).toBeInTheDocument()
    expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(1)
  })
})

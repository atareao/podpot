import { render, screen, within } from '@testing-library/react'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { obtenerDespliegue } from '../../api/despliegue'
import type { Despliegue } from '../../types/despliegue'
import { ZonaDeDespliegue } from './ZonaDeDespliegue'
import { ConIdioma } from '../../../tests/idioma'

vi.mock('../../api/despliegue', () => ({
  obtenerDespliegue: vi.fn(),
}))

function montar(respuesta: Despliegue) {
  vi.mocked(obtenerDespliegue).mockResolvedValue(respuesta)
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <ConIdioma>
          <ZonaDeDespliegue />
        </ConIdioma>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

describe('zona de despliegue', () => {
  beforeEach(() => {
    vi.resetAllMocks()
  })

  it('enseña generador detectado con versión, identidad y SELinux', async () => {
    montar({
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
        message: 'identidad propia detectada por el contenedor propio',
      },
      selinux: {
        status: 'enforcing',
        message: 'SELinux está en enforcing: mira la denegación real',
      },
    })

    const zona = await screen.findByRole('region', { name: 'Despliegue' })
    expect(
      await within(zona).findByText(
        '/usr/lib/systemd/user-generators/podman-user-generator',
      ),
    ).toBeTruthy()
    expect(within(zona).getByText('detectado en una ruta conocida')).toBeTruthy()
    expect(within(zona).getByText('manda la detectada')).toBeTruthy()
    expect(
      within(zona).getByText(/SELinux: enforcing/),
    ).toBeTruthy()
  })

  it('avisa si las versiones difieren y si no hay generador', async () => {
    montar({
      generator: {
        available: false,
        message:
          'monta Volume=/usr/libexec/podman/quadlet:/usr/libexec/podman/quadlet:ro',
        searched_paths: ['/usr/libexec/podman/quadlet'],
        source: 'none',
      },
      podman_version: '5.4.2',
      version_warning: 'difieren en mayor o menor',
      self_identity: {
        status: 'none',
        source: 'none',
        detected: [],
        protected: [],
        message: 'la unidad propia no está identificada',
      },
      selinux: { status: 'absent', message: 'no se ve desde el contenedor' },
    })

    const zona = await screen.findByRole('region', { name: 'Despliegue' })
    expect(
      await within(zona).findByText('El editor queda en solo lectura'),
    ).toBeTruthy()
    expect(
      within(zona).getByText(
        'monta Volume=/usr/libexec/podman/quadlet:/usr/libexec/podman/quadlet:ro',
      ),
    ).toBeTruthy()
    expect(
      within(zona).getByText('El generador y el servidor difieren de versión'),
    ).toBeTruthy()
    expect(within(zona).getByText('sin identificar')).toBeTruthy()
  })
})

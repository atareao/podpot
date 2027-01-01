import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { guardarIdioma, obtenerAjustes } from '../api/ajustes'
import { obtenerUltimasAcciones } from '../api/acciones'
import { obtenerDespliegue } from '../api/despliegue'
import { SelectorDeIdioma } from '../components/SelectorDeIdioma'
import { MetricasDelPanel } from '../components/MetricasDelPanel/MetricasDelPanel'
import { UltimasAcciones } from '../components/UltimasAcciones/UltimasAcciones'
import { ZonaDeDespliegue } from '../components/ZonaDeDespliegue/ZonaDeDespliegue'
import type { Ajustes } from '../types/ajustes'
import { ConIdioma } from '../../tests/idioma'
import { ProveedorDeIdioma, useIdioma } from './Idioma'

vi.mock('../api/ajustes', () => ({
  obtenerAjustes: vi.fn(),
  guardarAjustes: vi.fn(),
  guardarIdioma: vi.fn(),
}))

vi.mock('../hooks/useSesion', () => ({
  useSesion: () => ({
    modo: 'disabled',
    sesion: null,
    cargando: false,
    sinSesion: false,
    noPermitido: false,
    error: null,
    refrescar: vi.fn(),
  }),
}))

vi.mock('../api/acciones', () => ({
  obtenerUltimasAcciones: vi.fn(),
}))

vi.mock('../api/despliegue', () => ({
  obtenerDespliegue: vi.fn(),
}))

function vista(extra: Partial<Ajustes> = {}): Ajustes {
  return {
    default_auto_update: 'none',
    check_frequency: 'daily',
    check_time: '04:00',
    webhook_update_available: false,
    webhook_url: null,
    webhook_state: 'off',
    webhook_legacy_tapped: false,
    rollback_window_minutes: 10,
    rollback_retention_days: 7,
    language: 'auto',
    origins: { language: 'default' },
    unknown_keys: [],
    file_error: null,
    read_only: null,
    path_warnings: [],
    path: '/home/tester/.config/podpot/settings.toml',
    fingerprint: null,
    update_state: {
      path: '/home/tester/.local/state/podpot/update-state.toml',
      read_only: null,
      file_error: null,
      services: 0,
    },
    ...extra,
  }
}

function Sonda() {
  const { t } = useIdioma()
  return <p>{t('shell.settings')}</p>
}

function montarProveedor() {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <ProveedorDeIdioma>
          <SelectorDeIdioma />
          <Sonda />
        </ProveedorDeIdioma>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
})

describe('proveedor de idioma', () => {
  it('automático nace del navegador y el selector guarda al instante', async () => {
    const usuario = userEvent.setup()
    vi.mocked(obtenerAjustes).mockResolvedValue(vista())
    vi.mocked(guardarIdioma).mockResolvedValue(
      vista({ language: 'en', origins: { language: 'file' } }),
    )
    montarProveedor()

    expect(await screen.findByText('Ajustes')).toBeInTheDocument()
    await usuario.click(screen.getByRole('combobox', { name: 'Idioma' }))
    // La lista virtual de Ant Design no pinta la tercera opción
    // con rol en jsdom: se pulsa el elemento por su título exacto.
    await usuario.click(await screen.findByTitle('English'))

    expect(guardarIdioma).toHaveBeenCalledWith('en')
    expect(await screen.findByText('Settings')).toBeInTheDocument()
    expect(screen.getByRole('combobox', { name: 'Language' })).toBeInTheDocument()
  })

  it('en solo lectura el selector se desactiva con el motivo', async () => {
    vi.mocked(obtenerAjustes).mockResolvedValue(
      vista({
        read_only: {
          reason: 'HOME no alcanzable',
          missing_mount: 'Volume=%h:%h',
        },
      }),
    )
    montarProveedor()

    expect(await screen.findByText('Ajustes')).toBeInTheDocument()
    const selector = screen.getByRole('combobox', { name: 'Idioma' })
    expect(selector).toBeDisabled()
    expect(
      screen.getByTitle(
        'El idioma se guarda en Ajustes: entra con sesión y con el montaje de HOME para cambiarlo.',
      ),
    ).toBeInTheDocument()
  })

  it('las zonas de la principal se enseñan en inglés', async () => {
    vi.mocked(obtenerUltimasAcciones).mockResolvedValue({
      source: 'journal',
      journal: { state: 'ok' },
      actions: [
        {
          id: '1',
          timestamp_ms: 1_767_139_200_000,
          actor: 'sin-sesion',
          action: 'settings-language',
          target: 'settings',
          result: 'ok',
        },
      ],
    })
    vi.mocked(obtenerDespliegue).mockResolvedValue({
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
        message: 'identidad propia detectada',
      },
      selinux: { status: 'absent', message: 'sin SELinux' },
    })
    const cliente = new QueryClient({
      defaultOptions: { queries: { retry: false, gcTime: 0, staleTime: 0 } },
    })
    render(
      <QueryClientProvider client={cliente}>
        <AppDeAntd>
          <ConIdioma idioma="en">
            <MetricasDelPanel unidades={[]} />
            <UltimasAcciones />
            <ZonaDeDespliegue />
          </ConIdioma>
        </AppDeAntd>
      </QueryClientProvider>,
    )

    expect(screen.getByRole('group', { name: 'Running' })).toBeInTheDocument()
    expect(screen.getByRole('group', { name: 'Failed' })).toBeInTheDocument()
    const acciones = await screen.findByRole('region', { name: 'Last actions' })
    expect(await within(acciones).findByText('Change language')).toBeInTheDocument()
    expect(within(acciones).getByText('no session')).toBeInTheDocument()
    expect(within(acciones).getByText('ok')).toBeInTheDocument()
    const despliegue = await screen.findByRole('region', { name: 'Deployment' })
    expect(
      await within(despliegue).findByText('detected at a known path'),
    ).toBeInTheDocument()
    expect(within(despliegue).getByText('the detected one rules')).toBeInTheDocument()
  })
})

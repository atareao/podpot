import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes } from 'react-router-dom'
import { guardarAjustes, obtenerAjustes } from '../api/ajustes'
import { ErrorDeApi } from '../api/envelope'
import type { Ajustes } from '../types/ajustes'
import PaginaAjustes from './ajustes'
import { ConIdioma } from '../../tests/idioma'

vi.mock('../api/ajustes', () => ({
  obtenerAjustes: vi.fn(),
  guardarAjustes: vi.fn(),
  guardarIdioma: vi.fn(),
}))

function vista(): Ajustes {
  return {
    default_auto_update: 'none',
    check_frequency: 'daily',
    check_time: '04:00',
    webhook_update_available: false,
    webhook_url: 'https://example.test/heredado',
    webhook_state: 'legacy',
    webhook_legacy_tapped: false,
    rollback_window_minutes: 10,
    rollback_retention_days: 7,
    language: 'auto',
    origins: {
      default_auto_update: 'default',
      check_frequency: 'default',
      check_time: 'default',
      webhook_update_available: 'default',
      webhook_url: 'legacy_env',
      rollback_window_minutes: 'default',
      rollback_retention_days: 'default',
      language: 'default',
    },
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
  }
}

function montar(idioma: 'es' | 'en' = 'es') {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <ConIdioma idioma={idioma}>
          <MemoryRouter initialEntries={['/ajustes']}>
            <Routes>
              <Route path="/ajustes" element={<PaginaAjustes />} />
            </Routes>
          </MemoryRouter>
        </ConIdioma>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
  vi.mocked(obtenerAjustes).mockResolvedValue(vista())
  vi.mocked(guardarAjustes).mockResolvedValue({
    ...vista(),
    webhook_state: 'set',
    origins: { ...vista().origins, webhook_url: 'file' },
  })
})

describe('página de Ajustes', () => {
  it('enseña el origen heredado y guarda el conjunto entero', async () => {
    const usuario = userEvent.setup()
    montar()

    expect(await screen.findByRole('heading', { name: 'Ajustes' })).toBeInTheDocument()
    // El título se pinta sin esperar la consulta: la etiqueta de origen
    // solo existe cuando los ajustes llegan, así que se espera por ella.
    expect(await screen.findByText('variable heredada del Quadlet')).toBeInTheDocument()
    expect(
      screen.getByText(
        'Hoy manda la variable heredada del Quadlet; el primer guardado desde aquí escribe el valor o el apagado y la variable deja de mandar.',
      ),
    ).toBeInTheDocument()
    expect(
      screen.getByText(
        'Manda en la plantilla de cada servicio nuevo, enseñada en el editor antes de guardar. A los existentes solo se aplica con el botón, con la lista exacta y confirmación; nada se reinicia ni se descarga.',
      ),
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Aplicar a existentes' }),
    ).toBeInTheDocument()

    const hora = screen.getByLabelText('Hora de comprobación')
    await usuario.clear(hora)
    await usuario.type(hora, '05:30')
    await usuario.click(screen.getByRole('button', { name: 'Guardar ajustes' }))

    expect(guardarAjustes).toHaveBeenCalledWith({
      default_auto_update: 'none',
      check_frequency: 'daily',
      check_time: '05:30',
      webhook_update_available: false,
      webhook_url: 'https://example.test/heredado',
      rollback_window_minutes: 10,
      rollback_retention_days: 7,
      language: 'auto',
      fingerprint: null,
    })
    expect(
      await screen.findByText('Ajustes guardados y aplicados sin reiniciar.'),
    ).toBeInTheDocument()
  })

  it('enseña el error por clave y la reautenticación', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarAjustes).mockRejectedValue(
      new ErrorDeApi(422, 'settings_invalid', 'ajustes inválidos: no se guardó nada', {
        fields: { check_time: 'se esperaba una hora HH:MM de 24 horas' },
      }),
    )
    montar()

    await screen.findByRole('heading', { name: 'Ajustes' })
    // Igual que arriba: el botón solo existe con los ajustes cargados.
    await usuario.click(await screen.findByRole('button', { name: 'Guardar ajustes' }))
    expect(
      await screen.findByText('Se esperaba una hora HH:MM de 24 horas.'),
    ).toBeInTheDocument()

    vi.mocked(guardarAjustes).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'hace falta reautenticarse'),
    )
    await usuario.click(screen.getByRole('button', { name: 'Guardar ajustes' }))
    expect(await screen.findByRole('button', { name: 'Reautenticarse' })).toBeInTheDocument()
  })

  it('en solo lectura enseña el montaje y no deja guardar', async () => {
    vi.mocked(obtenerAjustes).mockResolvedValue({
      ...vista(),
      read_only: {
        reason: 'el directorio de ajustes no es alcanzable',
        missing_mount: 'Volume=%h:%h',
      },
    })
    montar()

    const aviso = await screen.findByText('Ajustes en solo lectura')
    expect(aviso).toBeInTheDocument()
    expect(
      screen.getByText(
        'el directorio de ajustes no es alcanzable. Monta Volume=%h:%h en el Quadlet de podpot para poder guardar.',
      ),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Guardar ajustes' })).toBeDisabled()
    const webhook = screen.getByLabelText('URL del webhook')
    expect(webhook).toHaveValue('https://example.test/heredado')
  })
  it('la página entera se enseña en inglés con su campo de idioma', async () => {
    montar('en')

    expect(await screen.findByRole('heading', { name: 'Settings' })).toBeInTheDocument()
    expect(await screen.findByText('legacy Quadlet variable')).toBeInTheDocument()
    expect(screen.getByRole('combobox', { name: 'Panel language' })).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Apply to existing' }),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Save settings' })).toBeInTheDocument()
    expect(screen.getByLabelText('Webhook URL')).toBeInTheDocument()
    expect(screen.getByLabelText('Rollback window (minutes)')).toBeInTheDocument()
  })
})

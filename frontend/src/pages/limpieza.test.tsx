import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes } from 'react-router-dom'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { ConIdioma } from '../../tests/idioma'
import type { Idioma } from '../i18n/tipos'
import { ejecutarLimpieza, planLimpieza } from '../api/limpieza'
import type { PlanDeLimpieza } from '../types/limpieza'
import Limpieza from './limpieza'

vi.mock('../api/limpieza', () => ({
  planLimpieza: vi.fn(),
  ejecutarLimpieza: vi.fn(),
}))

function plan(): PlanDeLimpieza {
  return {
    generated_at: 1700000000,
    executable: true,
    blockers: [],
    categories: [
      { id: 'containers', items: [], unknown_count: 0, protected_count: 1 },
      {
        id: 'images',
        items: [
          {
            id: 'sha256:vieja',
            category: 'images',
            name: 'nginx:1.26',
            tags: ['nginx:1.26'],
            digests: [],
            reason: 'imagen etiquetada que ningún archivo referencia ni contenedor usa',
            space: { kind: 'estimated', bytes: 1048576 },
            requires_typed_name: false,
          },
        ],
        estimated_bytes: 1048576,
        unknown_count: 0,
        protected_count: 1,
      },
      { id: 'build_cache', items: [], unknown_count: 0, protected_count: 0 },
      { id: 'networks', items: [], unknown_count: 0, protected_count: 1 },
      {
        id: 'volumes',
        items: [
          {
            id: 'huerfano',
            category: 'volumes',
            name: 'huerfano',
            tags: [],
            digests: [],
            reason: 'volumen que ningún archivo menciona ni contenedor usa',
            space: { kind: 'unknown' },
            requires_typed_name: true,
          },
        ],
        unknown_count: 1,
        protected_count: 1,
      },
    ],
  }
}

function montar(idioma: Idioma = 'es') {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <ConIdioma idioma={idioma}>
      <QueryClientProvider client={cliente}>
        <AppDeAntd>
          <MemoryRouter initialEntries={['/limpieza']}>
            <Routes>
              <Route path="/limpieza" element={<Limpieza />} />
            </Routes>
          </MemoryRouter>
        </AppDeAntd>
      </QueryClientProvider>
    </ConIdioma>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  vi.mocked(planLimpieza).mockResolvedValue(plan())
  vi.mocked(ejecutarLimpieza).mockResolvedValue({
    id: 'job-1',
    kind: 'cleanup',
    actor: 'lorenzo',
    target_type: 'cleanup',
    target_id: 'cleanup',
    card_ids: [],
    state: 'queued',
    elements: [],
    output: [],
    output_truncated: false,
    created_at_ms: 1700000000000,
  })
})

describe('página de limpieza protegida', () => {
  it('lista huérfanos por categoría y exige nombre de volumen', async () => {
    const usuario = userEvent.setup()
    montar()

    expect(await screen.findByText('nginx:1.26')).toBeInTheDocument()
    const volumenes = screen.getByRole('region', { name: 'Volúmenes' })
    await usuario.click(within(volumenes).getByRole('checkbox', { name: 'huerfano' }))
    expect(screen.getByText('Borrar el volumen huerfano pierde sus datos.')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Limpiar lo seleccionado' })).toBeDisabled()

    await usuario.type(
      within(volumenes).getByLabelText('Escribe el nombre del volumen huerfano'),
      'huerfano',
    )
    expect(screen.getByRole('button', { name: 'Limpiar lo seleccionado' })).toBeEnabled()
    await usuario.click(screen.getByRole('button', { name: 'Limpiar lo seleccionado' }))

    const dialogo = await screen.findByRole('dialog')
    expect(within(dialogo).getByText('Confirmar la limpieza')).toBeInTheDocument()
    expect(within(dialogo).getByText('Volúmenes: huerfano')).toBeInTheDocument()
    await usuario.click(within(dialogo).getByRole('button', { name: 'Borrar lo seleccionado' }))
    expect(ejecutarLimpieza).toHaveBeenCalledWith([
      { category: 'volumes', id: 'huerfano', typed_name: 'huerfano' },
    ])
  })

  it('bloqueo de PodmanArgs nombra el argumento en el idioma del panel', async () => {
    const bloqueado = plan()
    bloqueado.executable = false
    bloqueado.blockers = [
      {
        code: 'unmodelled_podman_arg',
        message: 'mensaje compuesto del servidor',
        file_name: 'centinela-app.container',
        key: 'PodmanArgs',
        argument: '--volume',
        reason: 'argument_not_allowed',
      },
    ]
    vi.mocked(planLimpieza).mockResolvedValue(bloqueado)
    montar('en')

    expect(
      await screen.findByText(
        'centinela-app.container declares PodmanArgs= with --volume, which is not on the closed allowlist of reference-free arguments: cleanup blocks, stated as such.',
      ),
    ).toBeInTheDocument()
    expect(screen.queryByText('mensaje compuesto del servidor')).not.toBeInTheDocument()
  })

  it('aviso de SYS_ADMIN se enseña sin bloquear el plan', async () => {
    const conAviso = plan()
    conAviso.warnings = [
      {
        code: 'podman_args_sys_admin',
        message: 'mensaje compuesto del servidor',
        file_name: 'web.container',
        key: 'PodmanArgs',
        argument: '--cap-add',
        reason: 'sys_admin_capability',
      },
    ]
    vi.mocked(planLimpieza).mockResolvedValue(conAviso)
    montar()

    expect(await screen.findByText('Capacidad amplia declarada')).toBeInTheDocument()
    expect(
      screen.getByText(
        'web.container declara PodmanArgs= con --cap-add=SYS_ADMIN: capacidad amplia enseñada como aviso, sin bloquear la limpieza.',
      ),
    ).toBeInTheDocument()
    expect(await screen.findByText('nginx:1.26')).toBeInTheDocument()
  })

  it('en inglés enseña categorías, espacio y confirmación traducidos', async () => {
    const usuario = userEvent.setup()
    montar('en')

    expect(await screen.findByText('nginx:1.26')).toBeInTheDocument()
    expect(
      screen.getByRole('heading', { name: 'Protected cleanup' }),
    ).toBeInTheDocument()
    const imagenes = screen.getByRole('region', { name: 'Unreferenced images' })
    expect(within(imagenes).getByText('1.0 MiB estimated')).toBeInTheDocument()
    const volumenes = screen.getByRole('region', { name: 'Volumes' })
    expect(within(volumenes).getByText('unknown space')).toBeInTheDocument()
    await usuario.click(within(volumenes).getByRole('checkbox', { name: 'huerfano' }))
    expect(
      screen.getByText('Deleting the volume huerfano loses its data.'),
    ).toBeInTheDocument()
    await usuario.type(
      within(volumenes).getByLabelText('Type the name of the volume huerfano'),
      'huerfano',
    )
    await usuario.click(screen.getByRole('button', { name: 'Clean the selection' }))

    const dialogo = await screen.findByRole('dialog')
    expect(within(dialogo).getByText('Confirm the cleanup')).toBeInTheDocument()
    expect(within(dialogo).getByText('Volumes: huerfano')).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('button', { name: 'Delete the selection' }),
    ).toBeInTheDocument()
  })
})

import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes } from 'react-router-dom'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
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
        <MemoryRouter initialEntries={['/limpieza']}>
          <Routes>
            <Route path="/limpieza" element={<Limpieza />} />
          </Routes>
        </MemoryRouter>
      </AppDeAntd>
    </QueryClientProvider>,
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
})

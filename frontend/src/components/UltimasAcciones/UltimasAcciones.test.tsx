import { render, screen, within } from '@testing-library/react'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { obtenerUltimasAcciones } from '../../api/acciones'
import type { UltimasAcciones as Respuesta } from '../../types/acciones'
import { UltimasAcciones } from './UltimasAcciones'
import { ConIdioma } from '../../../tests/idioma'

vi.mock('../../api/acciones', () => ({
  obtenerUltimasAcciones: vi.fn(),
}))

function montar(respuesta: Respuesta) {
  vi.mocked(obtenerUltimasAcciones).mockResolvedValue(respuesta)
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
          <UltimasAcciones />
        </ConIdioma>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

describe('últimas acciones', () => {
  beforeEach(() => {
    vi.resetAllMocks()
  })

  it('enseña la lista con actor, acción, objetivo y resultado', async () => {
    montar({
      source: 'journal',
      journal: { state: 'ok' },
      actions: [
        {
          id: '2',
          timestamp_ms: 1_767_139_200_000,
          actor: 'sub-1',
          action: 'login',
          target: 'sesion',
          result: 'denied',
        },
        {
          id: '1',
          timestamp_ms: 1_767_139_140_000,
          actor: 'sin-sesion',
          action: 'restart',
          target: 'label:web/web.container',
          result: 'ok',
        },
      ],
    })

    const zona = await screen.findByRole('region', { name: 'Últimas acciones' })
    expect(
      await within(zona).findByText('Desde el journal de podpot.'),
    ).toBeTruthy()
    const elementos = within(zona).getAllByRole('listitem')
    expect(elementos).toHaveLength(2)
    expect(within(elementos[0]).getByText('Inicio de sesión')).toBeTruthy()
    expect(within(elementos[0]).getByText('sesion')).toBeTruthy()
    expect(within(elementos[0]).getByText('sub-1')).toBeTruthy()
    expect(within(elementos[0]).getByText('denegada')).toBeTruthy()
    expect(within(elementos[1]).getByText('Reinicio')).toBeTruthy()
    expect(within(elementos[1]).getByText('label:web/web.container')).toBeTruthy()
    expect(within(elementos[1]).getByText('sin sesión')).toBeTruthy()
    expect(within(elementos[1]).getByText('bien')).toBeTruthy()
  })

  it('sin journal dice que solo enseña desde el arranque y el montaje', async () => {
    montar({
      source: 'memory',
      journal: {
        state: 'degraded',
        reason: 'no se encontró ningún directorio de journal',
        missing_mount: 'Volume=/run/log/journal:/run/log/journal:ro',
      },
      actions: [],
    })

    const zona = await screen.findByRole('region', { name: 'Últimas acciones' })
    expect(
      await within(zona).findByText(
        'Solo desde el arranque de podpot: el journal no se alcanza.',
      ),
    ).toBeTruthy()
    expect(within(zona).getByText('Journal no alcanzable')).toBeTruthy()
    expect(
      within(zona).getByText('Volume=/run/log/journal:/run/log/journal:ro'),
    ).toBeTruthy()
    expect(
      within(zona).getByText(
        'Sin acciones registradas en esta ventana. Antes del arranque puede haber historia que aquí no se ve.',
      ),
    ).toBeTruthy()
  })
})

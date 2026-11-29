import { render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import NuevaQuadlet from './nuevaQuadlet'

const { mutateAsync } = vi.hoisted(() => ({ mutateAsync: vi.fn() }))

vi.mock('../hooks/useUnits', () => ({
  useCrearQuadlet: () => ({ isPending: false, mutateAsync }),
}))

function montar() {
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <MemoryRouter>
          <NuevaQuadlet />
        </MemoryRouter>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

describe('página nueva quadlet', () => {
  beforeEach(() => {
    mutateAsync.mockReset()
    mutateAsync.mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })
  })

  it('muestra el card «Nueva quadlet» y el formulario de creación', () => {
    montar()
    expect(screen.getByText('Nueva quadlet')).toBeInTheDocument()
    expect(screen.getByLabelText('Nombre')).toBeInTheDocument()
    expect(screen.getByLabelText('Imagen')).toBeInTheDocument()
  })

  it('envía la creación con el nombre y la imagen al pulsar Crear', async () => {
    const usuario = userEvent.setup()
    montar()
    await usuario.type(screen.getByLabelText('Nombre'), 'web')
    await usuario.type(screen.getByLabelText('Imagen'), 'docker.io/library/nginx')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    await waitFor(() =>
      expect(mutateAsync).toHaveBeenCalledWith({
        name: 'web',
        kind: 'container',
        image: 'docker.io/library/nginx',
      }),
    )
  })
})

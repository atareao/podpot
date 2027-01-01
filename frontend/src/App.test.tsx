/**
 * Contrato que fijan estos tests para GREEN:
 * - `App` pinta una cabecera fija con la marca «podpot», el usuario de la sesión
 *   (`Sesion.email`/`sub`) y un control «Cerrar sesión».
 * - La cabecera no lleva aparejada una barra lateral (`aside`/`complementary`).
 */

import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import App from './App'

const { cerrarSesion } = vi.hoisted(() => ({ cerrarSesion: vi.fn() }))

vi.mock('./hooks/useSesion', () => ({
  useSesion: () => ({
    modo: 'oidc',
    sesion: { sub: 'ana', email: 'ana@example.com', auth_time: null, recent_auth_until: null },
    cargando: false,
    sinSesion: false,
    noPermitido: false,
    error: null,
    refrescar: vi.fn(),
  }),
  useCerrarSesion: () => ({ mutate: cerrarSesion }),
}))

// Las pantallas se doblan: estos tests son de cabecera y rutas, no de
// datos ni de SSE.
vi.mock('./api/ajustes', () => ({
  obtenerAjustes: vi.fn().mockResolvedValue({ language: 'auto', read_only: null }),
  guardarAjustes: vi.fn(),
  guardarIdioma: vi.fn(),
}))
vi.mock('./pages/unidades', () => ({ default: () => 'Panel de quadlets' }))
vi.mock('./pages/crear', () => ({ default: () => 'Página de creación' }))
vi.mock('./pages/editor', () => ({ default: () => 'Editor de texto' }))
vi.mock('./pages/ajustes', () => ({ default: () => 'Página de ajustes' }))

function montar(entrada = '/') {
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <MemoryRouter initialEntries={[entrada]}>
          <App />
        </MemoryRouter>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  cerrarSesion.mockClear()
})

describe('App — cabecera del panel', () => {
  it('muestra la marca, el usuario autenticado y el control de salida', async () => {
    const usuario = userEvent.setup()
    montar()

    const salida = await screen.findByRole('button', { name: 'Cerrar sesión' })
    const marca = screen.getByText('podpot')
    expect(marca.closest('header')).not.toBeNull()
    expect(screen.getByText('ana@example.com')).toBeInTheDocument()
    expect(
      screen.getByRole('combobox', { name: 'Idioma' }),
    ).toBeInTheDocument()

    const salidas = [salida]
    await usuario.click(salidas[0]!)
    expect(cerrarSesion).toHaveBeenCalled()
  })

  it('la creación vive en su propia ruta /crear', async () => {
    montar('/crear')

    expect(await screen.findByText('Página de creación')).toBeInTheDocument()
    expect(screen.queryByText('Panel de quadlets')).not.toBeInTheDocument()
  })

  it('el editor vive en su ruta diferida', async () => {
    montar('/editar/web.container')

    expect(await screen.findByText('Editor de texto')).toBeInTheDocument()
    expect(screen.queryByText('Panel de quadlets')).not.toBeInTheDocument()
  })

  it('ajustes vive en su ruta diferida', async () => {
    montar('/ajustes')

    expect(await screen.findByText('Página de ajustes')).toBeInTheDocument()
    expect(screen.queryByText('Panel de quadlets')).not.toBeInTheDocument()
  })

  it('no muestra barra lateral', async () => {
    montar()

    expect(await screen.findByText('Panel de quadlets')).toBeInTheDocument()
    expect(screen.queryByRole('complementary')).not.toBeInTheDocument()
    expect(document.querySelector('aside')).toBeNull()
  })
})

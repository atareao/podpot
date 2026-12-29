import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes, useLocation } from 'react-router-dom'
import { modeloDelPanel, recursoDelModelo, servicioDelModelo } from '../../tests/fixtures'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { ErrorDeApi } from '../api/envelope'
import { obtenerModelo } from '../api/modelo'
import { crearQuadlet } from '../api/quadlets'
import type { InstantaneaDelModelo } from '../types/modelo'
import Crear from './crear'

// La capa de red se dobla entera: las pruebas de pantalla no hablan con la API.
vi.mock('../api/units', () => ({
  listarUnidades: vi.fn(),
  accionDeUnidad: vi.fn(),
}))

vi.mock('../api/modelo', () => ({
  obtenerModelo: vi.fn(),
  accionDeTarjeta: vi.fn(),
  accionDeEntidad: vi.fn(),
}))

vi.mock('../api/quadlets', () => ({
  crearQuadlet: vi.fn(),
  editarQuadlet: vi.fn(),
  borrarQuadlet: vi.fn(),
  obtenerQuadlet: vi.fn(),
}))

/**
 * Modelo con una tarjeta por etiqueta (`atareao`), una propia sin etiqueta
 * (`solo`) y un recurso: lo mínimo para distinguir los tres caminos.
 */
function modeloConTarjetas(): InstantaneaDelModelo {
  return modeloDelPanel({
    services: [
      servicioDelModelo({ id: 'web.container', card_id: 'label:atareao', card_name: 'atareao' }),
      servicioDelModelo({ id: 'solo.container' }),
    ],
    resources: [recursoDelModelo({ id: 'datos.volume' })],
  })
}

/** Panel de mentira: enseña a dónde volvió la navegación tras crear. */
function PanelFalso() {
  const ubicacion = useLocation()
  return <p>{`Panel ${ubicacion.pathname}${ubicacion.search}`}</p>
}

function montar(entrada = '/crear') {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <MemoryRouter initialEntries={[entrada]}>
          <Routes>
            <Route path="/crear" element={<Crear />} />
            <Route path="/" element={<PanelFalso />} />
          </Routes>
        </MemoryRouter>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  vi.mocked(obtenerModelo).mockResolvedValue(modeloConTarjetas())
})

describe('página de creación', () => {
  it('dice que es el formulario tipado provisional y no el editor', () => {
    montar()

    // El aviso lo dice en el título y lo repite en la descripción: se busca
    // el título exacto dentro del alert, que una regex suelta casaría dos
    // veces y `getByText` exige un único elemento.
    const aviso = screen.getByRole('alert')
    expect(
      within(aviso).getByText('Formulario tipado provisional, no el editor'),
    ).toBeInTheDocument()
    expect(within(aviso).getByText(/editor seguro llega en la fase 2/i)).toBeInTheDocument()
    expect(within(aviso).getByText(/crear no arranca nada/i)).toBeInTheDocument()
    expect(
      within(aviso).getByText(/no escribe AutoUpdate= hasta la fase 5/i),
    ).toBeInTheDocument()
  })

  it('tarjeta nueva: el primer servicio nace con la etiqueta de la tarjeta', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })
    montar()

    // Sin nombre de tarjeta no se puede crear: la etiqueta saldría vacía.
    expect(screen.getByRole('button', { name: 'Crear' })).toBeDisabled()

    await usuario.type(screen.getByLabelText('Nombre de la tarjeta'), 'blog')
    await usuario.type(screen.getByLabelText('Nombre del primer servicio'), 'web')

    // Plantilla mínima precargada y etiqueta ya puesta, sin mano libre.
    expect(screen.getByLabelText('Imagen')).toHaveValue('docker.io/library/nginx:latest')
    expect(screen.getByLabelText('Etiqueta de tarjeta')).toHaveValue(
      'Label=podpot.stack=blog',
    )

    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    await waitFor(() =>
      expect(vi.mocked(crearQuadlet)).toHaveBeenCalledWith({
        name: 'web',
        kind: 'container',
        image: 'docker.io/library/nginx:latest',
        stack: 'blog',
      }),
    )
    // Vuelta al panel enseñando lo creado por la búsqueda precargada.
    expect(await screen.findByText('Panel /?creada=web.container')).toBeInTheDocument()
  })

  it('tarjeta nueva con nombre ya descubierto avisa de que entrará en la existente', async () => {
    const usuario = userEvent.setup()
    montar()

    await usuario.type(screen.getByLabelText('Nombre de la tarjeta'), 'atareao')

    expect(await screen.findByText('Esa tarjeta ya existe')).toBeInTheDocument()
  })

  it('servicio en tarjeta existente preseleccionada por el atajo', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearQuadlet).mockResolvedValue({
      file_name: 'api.container',
      unit_name: 'api.service',
      kind: 'container',
    })
    montar('/crear?camino=servicio&tarjeta=atareao')

    // La etiqueta de la tarjeta elegida ya viene puesta.
    expect(await screen.findByDisplayValue('Label=podpot.stack=atareao')).toBeInTheDocument()

    await usuario.type(screen.getByLabelText('Nombre del servicio'), 'api')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    await waitFor(() =>
      expect(vi.mocked(crearQuadlet)).toHaveBeenCalledWith({
        name: 'api',
        kind: 'container',
        image: 'docker.io/library/nginx:latest',
        stack: 'atareao',
      }),
    )
    expect(await screen.findByText('Panel /?creada=api.container')).toBeInTheDocument()
  })

  it('servicio en tarjeta existente elegida de las descubiertas por etiqueta', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearQuadlet).mockResolvedValue({
      file_name: 'api.container',
      unit_name: 'api.service',
      kind: 'container',
    })
    montar('/crear?camino=servicio')

    // Sin tarjeta elegida no se crea nada.
    expect(await screen.findByRole('combobox', { name: 'Tarjeta existente' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Crear' })).toBeDisabled()

    await usuario.click(screen.getByRole('combobox', { name: 'Tarjeta existente' }))
    // Solo tarjetas por etiqueta: la propia sin etiqueta no se ofrece.
    expect(await screen.findByTitle('atareao')).toBeInTheDocument()
    expect(screen.queryByTitle('solo')).not.toBeInTheDocument()
    await usuario.click(screen.getByTitle('atareao'))

    await usuario.type(screen.getByLabelText('Nombre del servicio'), 'api')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    await waitFor(() =>
      expect(vi.mocked(crearQuadlet)).toHaveBeenCalledWith(
        expect.objectContaining({ name: 'api', kind: 'container', stack: 'atareao' }),
      ),
    )
  })

  it('sin tarjetas por etiqueta lo dice y no deja crear el servicio', async () => {
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({ services: [servicioDelModelo({ id: 'solo.container' })] }),
    )
    montar('/crear?camino=servicio')

    expect(
      await screen.findByText('No hay tarjetas por etiqueta todavía'),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Crear' })).toBeDisabled()
  })

  it('recurso nuevo: nace sin etiqueta y vuelve enseñándolo', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearQuadlet).mockResolvedValue({
      file_name: 'cache.volume',
      unit_name: 'cache-volume.service',
      kind: 'volume',
    })
    montar('/crear?camino=recurso')

    await usuario.type(screen.getByLabelText('Nombre del recurso'), 'cache')
    // Un volumen no tiene campos obligatorios ni etiqueta.
    expect(screen.queryByLabelText('Imagen')).not.toBeInTheDocument()
    expect(screen.queryByLabelText('Etiqueta de tarjeta')).not.toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    await waitFor(() =>
      expect(vi.mocked(crearQuadlet)).toHaveBeenCalledWith({ name: 'cache', kind: 'volume' }),
    )
    expect(await screen.findByText('Panel /?creada=cache.volume')).toBeInTheDocument()
  })

  it('recurso build: plantilla con Containerfile y etiqueta derivada, sin stack', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearQuadlet).mockResolvedValue({
      file_name: 'app.build',
      unit_name: 'app-build.service',
      kind: 'build',
    })
    montar('/crear?camino=recurso')

    await usuario.click(screen.getByLabelText('Tipo de quadlet'))
    await usuario.click(await screen.findByText('Construcción (.build)'))
    await usuario.type(screen.getByLabelText('Nombre del recurso'), 'app')

    expect(screen.getByLabelText('Archivo de construcción (File)')).toHaveValue('Containerfile')
    expect(screen.getByLabelText('Etiqueta de la imagen resultante (ImageTag)')).toHaveValue(
      'localhost/app:latest',
    )

    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    await waitFor(() =>
      expect(vi.mocked(crearQuadlet)).toHaveBeenCalledWith({
        name: 'app',
        kind: 'build',
        image_tag: 'localhost/app:latest',
        file: 'Containerfile',
      }),
    )
    expect(await screen.findByText('Panel /?creada=app.build')).toBeInTheDocument()
  })

  it('un conflicto de nombre (409) enseña el error.message y no da nada por creado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearQuadlet).mockRejectedValue(
      new ErrorDeApi(409, 'duplicate', 'ya existe una quadlet «web.container»'),
    )
    montar()

    await usuario.type(screen.getByLabelText('Nombre de la tarjeta'), 'blog')
    await usuario.type(screen.getByLabelText('Nombre del primer servicio'), 'web')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    expect(await screen.findByText('ya existe una quadlet «web.container»')).toBeInTheDocument()
    // Sigue en la página de creación, con lo escrito para corregirlo.
    expect(screen.getByRole('heading', { name: 'Crear quadlet' })).toBeInTheDocument()
    expect(screen.getByLabelText('Nombre del primer servicio')).toHaveValue('web')
    expect(screen.queryByText(/Panel \//)).not.toBeInTheDocument()
  })
})

import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes, useLocation } from 'react-router-dom'
import { modeloDelPanel, recursoDelModelo, servicioDelModelo } from '../../tests/fixtures'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { obtenerModelo } from '../api/modelo'
import type { InstantaneaDelModelo } from '../types/modelo'
import { ConIdioma } from '../../tests/idioma'
import type { Idioma } from '../i18n/tipos'
import Crear from './crear'

// La capa de red se dobla entera: las pruebas de pantalla no hablan con la API.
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

/** Editor de mentira: enseña a dónde navegó el camino elegido. */
function EditorFalso() {
  const ubicacion = useLocation()
  return <p>{`Editor ${ubicacion.pathname}${ubicacion.search}`}</p>
}

function montar(entrada = '/crear', idioma: Idioma = 'es') {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <ConIdioma idioma={idioma}>
        <AppDeAntd>
          <MemoryRouter initialEntries={[entrada]}>
            <Routes>
              <Route path="/crear" element={<Crear />} />
              <Route path="/crear/editor" element={<EditorFalso />} />
            </Routes>
          </MemoryRouter>
        </AppDeAntd>
      </ConIdioma>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  vi.mocked(obtenerModelo).mockResolvedValue(modeloConTarjetas())
})

describe('página de creación', () => {
  it('dice que cada camino termina en el editor, sin aviso provisional', () => {
    montar()

    const aviso = screen.getByRole('alert')
    expect(within(aviso).getByText('Cada camino termina en el editor')).toBeInTheDocument()
    expect(within(aviso).getByText(/sin arrancar nada/i)).toBeInTheDocument()
    expect(
      within(aviso).getByText(
        'La plantilla mínima va precargada como texto, con la etiqueta ya puesta donde toca. Guardar en el editor valida con el generador, escribe el archivo y recarga systemd sin arrancar nada: arrancar sigue siendo decisión tuya. La plantilla de servicio lleva la política por defecto de Ajustes, enseñada en el editor antes de guardar.',
      ),
    ).toBeInTheDocument()
    expect(screen.queryByText(/formulario tipado provisional/i)).not.toBeInTheDocument()
  })

  it('tarjeta nueva: termina en el editor con la etiqueta de la tarjeta', async () => {
    const usuario = userEvent.setup()
    montar()

    // Sin nombres válidos no se abre el editor.
    expect(screen.getByRole('button', { name: 'Abrir en el editor' })).toBeDisabled()

    await usuario.type(screen.getByLabelText('Nombre de la tarjeta'), 'blog')
    await usuario.type(screen.getByLabelText('Nombre del primer servicio'), 'web')
    await usuario.click(screen.getByRole('button', { name: 'Abrir en el editor' }))

    expect(
      await screen.findByText('Editor /crear/editor?archivo=web.container&tarjeta=blog'),
    ).toBeInTheDocument()
  })

  it('tarjeta nueva con nombre ya descubierto avisa de que entrará en la existente', async () => {
    const usuario = userEvent.setup()
    montar()

    await usuario.type(screen.getByLabelText('Nombre de la tarjeta'), 'atareao')

    expect(await screen.findByText('Esa tarjeta ya existe')).toBeInTheDocument()
  })

  it('servicio en tarjeta existente preseleccionada por el atajo', async () => {
    const usuario = userEvent.setup()
    montar('/crear?camino=servicio&tarjeta=atareao')

    // La preseleccionada solo vale cuando el modelo la descubre: sin
    // esperar a que cargue, el botón aún está desactivado y el clic
    // se pierde.
    expect(
      await screen.findByRole('combobox', { name: 'Tarjeta existente' }),
    ).toBeInTheDocument()
    await usuario.type(screen.getByLabelText('Nombre del servicio'), 'api')
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Abrir en el editor' })).not.toBeDisabled(),
    )
    await usuario.click(screen.getByRole('button', { name: 'Abrir en el editor' }))

    expect(
      await screen.findByText('Editor /crear/editor?archivo=api.container&tarjeta=atareao'),
    ).toBeInTheDocument()
  })

  it('servicio en tarjeta existente elegida de las descubiertas por etiqueta', async () => {
    const usuario = userEvent.setup()
    montar('/crear?camino=servicio')

    // Sin tarjeta elegida no se abre el editor.
    expect(await screen.findByRole('combobox', { name: 'Tarjeta existente' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Abrir en el editor' })).toBeDisabled()

    await usuario.click(screen.getByRole('combobox', { name: 'Tarjeta existente' }))
    // Solo tarjetas por etiqueta: la propia sin etiqueta no se ofrece.
    expect(await screen.findByTitle('atareao')).toBeInTheDocument()
    expect(screen.queryByTitle('solo')).not.toBeInTheDocument()
    await usuario.click(screen.getByTitle('atareao'))

    await usuario.type(screen.getByLabelText('Nombre del servicio'), 'api')
    await usuario.click(screen.getByRole('button', { name: 'Abrir en el editor' }))

    expect(
      await screen.findByText('Editor /crear/editor?archivo=api.container&tarjeta=atareao'),
    ).toBeInTheDocument()
  })

  it('sin tarjetas por etiqueta lo dice y no deja crear el servicio', async () => {
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({ services: [servicioDelModelo({ id: 'solo.container' })] }),
    )
    montar('/crear?camino=servicio')

    expect(
      await screen.findByText('No hay tarjetas por etiqueta todavía'),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Abrir en el editor' })).toBeDisabled()
  })

  it('recurso nuevo: termina en el editor sin tarjeta', async () => {
    const usuario = userEvent.setup()
    montar('/crear?camino=recurso')

    await usuario.type(screen.getByLabelText('Nombre del recurso'), 'cache')
    await usuario.click(screen.getByRole('button', { name: 'Abrir en el editor' }))

    expect(
      await screen.findByText('Editor /crear/editor?archivo=cache.volume&tipo=volume'),
    ).toBeInTheDocument()
  })

  it('recurso build: el tipo viaja al editor', async () => {
    const usuario = userEvent.setup()
    montar('/crear?camino=recurso&tipo=build')

    await usuario.type(screen.getByLabelText('Nombre del recurso'), 'app')
    await usuario.click(screen.getByRole('button', { name: 'Abrir en el editor' }))

    expect(
      await screen.findByText('Editor /crear/editor?archivo=app.build&tipo=build'),
    ).toBeInTheDocument()
  })

  it('un nombre con caracteres no válidos no abre el editor', async () => {
    const usuario = userEvent.setup()
    montar()

    await usuario.type(screen.getByLabelText('Nombre de la tarjeta'), 'con espacio')
    await usuario.type(screen.getByLabelText('Nombre del primer servicio'), 'web')

    expect(screen.getByRole('button', { name: 'Abrir en el editor' })).toBeDisabled()
  })

  it('in English: the three paths and the new-card form', () => {
    montar('/crear', 'en')

    expect(
      screen.getByRole('heading', { name: 'Create quadlet' }),
    ).toBeInTheDocument()
    const aviso = screen.getByRole('alert')
    expect(
      within(aviso).getByText('Every path ends in the editor'),
    ).toBeInTheDocument()
    expect(screen.getByRole('radio', { name: 'New card' })).toBeInTheDocument()
    expect(
      screen.getByRole('radio', { name: 'Service in an existing card' }),
    ).toBeInTheDocument()
    expect(screen.getByRole('radio', { name: 'New resource' })).toBeInTheDocument()
    expect(screen.getByLabelText('Card name')).toBeInTheDocument()
    expect(screen.getByLabelText('First service name')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Open in the editor' })).toBeDisabled()
    expect(
      screen.getByRole('link', { name: 'Back to the panel' }),
    ).toBeInTheDocument()
  })
})

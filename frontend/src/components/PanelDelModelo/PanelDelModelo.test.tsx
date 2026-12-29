import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import {
  externoDelModelo,
  modeloDelPanel,
  recursoDelModelo,
  servicioDelModelo,
} from '../../../tests/fixtures'
import type { InstantaneaDelModelo } from '../../types/modelo'
import { listarCopias } from '../../api/editor'
import { PanelDelModelo } from './PanelDelModelo'

// Las copias previas de la ficha hablan con la API del editor.
vi.mock('../../api/editor', () => ({
  abrirContenido: vi.fn(),
  guardarContenido: vi.fn(),
  crearContenido: vi.fn(),
  estadoDelGenerador: vi.fn(),
  listarCopias: vi.fn(),
  abrirReferenciado: vi.fn(),
  guardarReferenciado: vi.fn(),
  listarCopiasReferenciado: vi.fn().mockResolvedValue([]),
  restaurarCopiaReferenciado: vi.fn(),
  restaurarCopia: vi.fn(),
}))

beforeEach(() => {
  vi.mocked(listarCopias).mockResolvedValue([])
})

const referenciaADatos = {
  key: 'Volume',
  value: 'datos.volume:/data',
  kind: 'resource',
  resolution: 'file',
  target_id: 'datos.volume',
  by_name: false,
  editable: false,
}

function modeloCompleto(): InstantaneaDelModelo {
  const web = servicioDelModelo({
    id: 'web.container',
    card_id: 'label:atareao',
    card_name: 'atareao',
    image: 'docker.io/library/nginx:latest',
    references: [
      referenciaADatos,
      {
        key: 'EnvironmentFile',
        value: '%h/web.env',
        kind: 'filesystem',
        resolution: 'accessible',
        by_name: false,
        file_path: '/home/lorenzo/web.env',
        real_path: '/home/lorenzo/web.env',
        editable: true,
      },
      {
        key: 'AuthFile',
        value: '/fuera/secreto.json',
        kind: 'filesystem',
        resolution: 'inaccessible',
        by_name: false,
        file_path: '/fuera/secreto.json',
        editable: false,
        unavailable_reason: 'no existe y su directorio padre tampoco',
        missing_mount: 'Volume=/fuera:/fuera:rw',
      },
      {
        key: 'EnvironmentFile',
        value: 'vecino.container',
        kind: 'filesystem',
        resolution: 'accessible',
        target_id: 'vecino.container',
        by_name: false,
        file_path: '/raiz/vecino.container',
        real_path: '/raiz/vecino.container',
        editable: false,
        unavailable_reason: 'es un Quadlet descubierto: se edita como Quadlet',
      },
    ],
    discrepancies: [
      {
        code: 'log_driver_not_journald',
        message: 'el LogDriver no es journald',
        subject: 'web.container',
      },
    ],
  })
  const db = servicioDelModelo({
    id: 'db.container',
    card_id: 'label:atareao',
    card_name: 'atareao',
    state: 'failed',
    references: [referenciaADatos],
  })
  const solo = servicioDelModelo({ id: 'solo.container', state: 'stopped' })
  const datos = recursoDelModelo({
    id: 'datos.volume',
    shared: true,
    shared_with: ['atareao'],
    used_by: [
      { service_id: 'web.container', card_id: 'label:atareao', card_name: 'atareao' },
      { service_id: 'db.container', card_id: 'label:atareao', card_name: 'atareao' },
    ],
  })
  const imagen = recursoDelModelo({
    id: 'app.image',
    kind: 'image',
    name: 'app',
    image: 'docker.io/library/app:latest',
  })
  const construccion = recursoDelModelo({
    id: 'app.build',
    kind: 'build',
    name: 'app',
  })
  return modeloDelPanel({
    services: [web, db, solo],
    resources: [datos, imagen, construccion],
    externals: [externoDelModelo({ id: 'container:ajeno', name: 'ajeno' })],
    unsupported_files: [
      {
        file_name: 'viejo.pod',
        path: '/raiz/viejo.pod',
        reason: 'unsupported',
        message: 'los .pod no se gobiernan',
      },
    ],
  })
}

function montar(modelo: InstantaneaDelModelo = modeloCompleto()) {
  const onAccion = vi.fn()
  const onAccionTarjeta = vi.fn()
  // La ficha lista las copias previas con React Query: sin proveedor
  // la consulta no tiene cliente y la ficha no se puede abrir.
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false, gcTime: 0, staleTime: 0 } },
  })
  const vista = render(
    <QueryClientProvider client={cliente}>
      <AppDeAntd>
        <MemoryRouter>
          <PanelDelModelo
            modelo={modelo}
            cargando={false}
            onAccion={onAccion}
            onAccionTarjeta={onAccionTarjeta}
            onEditar={vi.fn()}
            onVerRegistros={vi.fn()}
            onBorrar={vi.fn()}
            enCurso={null}
            progresoPorUnidad={{}}
          />
        </MemoryRouter>
      </AppDeAntd>
    </QueryClientProvider>,
  )
  return { onAccion, onAccionTarjeta, ...vista }
}

describe('panel del modelo', () => {
  it('enseña la tarjeta etiquetada con sus servicios y la propia sin etiqueta', () => {
    montar()

    // Como en el panel anterior, cada zona es una lista y cada ficha un
    // listitem con nombre: el role explícito manda sobre el article
    // implícito del elemento.
    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    expect(
      within(atareao).getByRole('list', { name: 'Servicios de la tarjeta atareao' }),
    ).toBeInTheDocument()
    expect(within(atareao).getByText('web.container')).toBeInTheDocument()
    expect(within(atareao).getByText('db.container')).toBeInTheDocument()
    expect(within(atareao).getByText('(1/2)')).toBeInTheDocument()

    const solo = screen.getByRole('listitem', { name: 'Tarjeta solo' })
    expect(within(solo).getByText(/Tarjeta propia/)).toBeInTheDocument()
    expect(within(solo).getByText('solo.container')).toBeInTheDocument()
  })

  it('el recurso compartido dice con quién y quién lo usa', () => {
    montar()

    const datos = screen.getByRole('listitem', { name: 'Recurso datos.volume' })
    expect(within(datos).getByText(/Compartido con atareao/)).toBeInTheDocument()
    expect(within(datos).getByText(/Lo usan: web\.container \(atareao\), db\.container/)).toBeInTheDocument()
  })

  it('los externos van en su zona, sin acciones', () => {
    montar()

    const ajeno = screen.getByRole('listitem', { name: 'Externo ajeno' })
    expect(within(ajeno).getByText('Sin Quadlet')).toBeInTheDocument()
    expect(within(ajeno).queryAllByRole('button')).toHaveLength(0)
    expect(screen.getByText(/solo lectura/i)).toBeInTheDocument()
  })

  it('la discrepancia se enseña con su explicación', () => {
    montar()
    expect(screen.getByText(/el LogDriver no es journald/)).toBeInTheDocument()
  })

  it('los no gobernados se enseñan con su motivo y sin acciones', () => {
    montar()
    const viejo = screen.getByRole('listitem', { name: 'Archivo no gobernado viejo.pod' })
    expect(within(viejo).getByText('los .pod no se gobiernan')).toBeInTheDocument()
    // Un .pod no soportado no ofrece editar, y se dice.
    expect(within(viejo).getByText(/no se puede editar desde el panel/i)).toBeInTheDocument()
    expect(within(viejo).queryAllByRole('button')).toHaveLength(0)
    expect(within(viejo).queryAllByRole('link')).toHaveLength(0)
  })

  it('parar la tarjeta confirma listando servicios y compartidos respetados', async () => {
    const usuario = userEvent.setup()
    const { onAccion, onAccionTarjeta } = montar()

    await usuario.click(screen.getByRole('button', { name: 'Parar todo en la tarjeta atareao' }))

    // La confirmación lista los servicios y el recurso compartido que
    // se respeta: la tarjeta no toca recursos por la puerta de atrás.
    expect(await screen.findByText(/Se paran sus servicios: web\.container, db\.container/)).toBeInTheDocument()
    expect(screen.getByText(/Se respetan los recursos compartidos: datos\.volume/)).toBeInTheDocument()
    expect(onAccionTarjeta).not.toHaveBeenCalled()

    await usuario.click(screen.getByRole('button', { name: 'Sí, parar' }))
    expect(onAccionTarjeta).toHaveBeenCalledWith(
      expect.objectContaining({ id: 'label:atareao' }),
      'stop',
    )

    await usuario.click(screen.getByRole('button', { name: 'Parar web.container' }))
    expect(onAccion).toHaveBeenCalledWith(
      expect.objectContaining({ name: 'web.service', file_name: 'web.container' }),
      'stop',
    )
  })

  it('accionar un recurso compartido lista los afectados antes de confirmar', async () => {
    const usuario = userEvent.setup()
    const { onAccion } = montar()

    await usuario.click(screen.getByRole('button', { name: 'Reiniciar datos.volume' }))

    expect(
      await screen.findByText(/Afecta a: web\.container \(atareao\), db\.container \(atareao\)/),
    ).toBeInTheDocument()
    expect(onAccion).not.toHaveBeenCalled()

    await usuario.click(screen.getByRole('button', { name: 'Sí' }))
    expect(onAccion).toHaveBeenCalledWith(
      expect.objectContaining({ file_name: 'datos.volume' }),
      'restart',
    )
  })

  it('una .image y una .build ya se editan y se borran desde el panel', () => {
    montar()
    expect(screen.getByRole('button', { name: 'Editar app.image' })).toBeEnabled()
    expect(screen.getByRole('button', { name: 'Borrar app.image' })).toBeEnabled()
    expect(screen.getByRole('button', { name: 'Editar app.build' })).toBeEnabled()
    expect(screen.getByRole('button', { name: 'Borrar app.build' })).toBeEnabled()
  })

  it('atajos de creación: servicio en la tarjeta etiquetada y recurso en su zona', () => {
    montar()

    expect(
      screen.getByRole('link', { name: 'Crear servicio en la tarjeta atareao' }),
    ).toHaveAttribute('href', '/crear?camino=servicio&tarjeta=atareao')
    // La propia sin etiqueta no es destino: el servicio nacería etiquetado.
    expect(
      screen.queryByRole('link', { name: 'Crear servicio en la tarjeta solo' }),
    ).not.toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Crear recurso' })).toHaveAttribute(
      'href',
      '/crear?camino=recurso',
    )
  })

  it('la ficha de un servicio enseña las tres verdades y enlaza al recurso', async () => {
    const usuario = userEvent.setup()
    montar()

    await usuario.click(screen.getByRole('button', { name: 'Ficha del servicio web.container' }))

    const ficha = await screen.findByRole('dialog')
    expect(within(ficha).getByText('/raiz/web.container')).toBeInTheDocument()
    expect(within(ficha).getByText('web.service')).toBeInTheDocument()
    expect(within(ficha).getByText(/Objeto real esperado/)).toBeInTheDocument()

    await usuario.click(
      within(ficha).getByRole('button', { name: 'Ficha del recurso datos.volume' }),
    )
    expect(await screen.findByText(/Quién lo usa/)).toBeInTheDocument()
  })

  it('la ficha hace accionables los referenciados y dice el montaje que falta', async () => {
    const usuario = userEvent.setup()
    montar()

    await usuario.click(screen.getByRole('button', { name: 'Ficha del servicio web.container' }))
    const ficha = await screen.findByRole('dialog')

    expect(
      within(ficha).getByRole('link', {
        name: 'Editar archivo referenciado /home/lorenzo/web.env de web.container',
      }),
    ).toHaveAttribute(
      'href',
      '/editar-referencia/web.container?key=EnvironmentFile&value=%25h%2Fweb.env',
    )
    expect(within(ficha).getByText('/home/lorenzo/web.env')).toBeInTheDocument()
    expect(
      within(ficha).getByText('no existe y su directorio padre tampoco'),
    ).toBeInTheDocument()
    expect(within(ficha).getByText('Volume=/fuera:/fuera:rw')).toBeInTheDocument()
    expect(
      within(ficha).getByRole('link', { name: 'Editar Quadlet destino vecino.container' }),
    ).toHaveAttribute('href', '/editar/vecino.container')
  })

  it('los filtros van en una línea y filtran de verdad', async () => {
    const usuario = userEvent.setup()
    montar()

    const filtros = screen.getByRole('group', { name: 'Filtros del panel' })
    expect(within(filtros).getByLabelText('Buscar en el panel')).toBeInTheDocument()
    expect(within(filtros).getByRole('combobox', { name: 'Filtrar por tipo' })).toBeInTheDocument()
    expect(
      within(filtros).getByRole('combobox', { name: 'Filtrar por estado' }),
    ).toBeInTheDocument()

    await usuario.type(screen.getByLabelText('Buscar en el panel'), 'solo')
    expect(screen.getByRole('listitem', { name: 'Tarjeta solo' })).toBeInTheDocument()
    expect(screen.queryByRole('listitem', { name: 'Tarjeta atareao' })).not.toBeInTheDocument()

    await usuario.clear(screen.getByLabelText('Buscar en el panel'))
    await usuario.click(screen.getByRole('combobox', { name: 'Filtrar por tipo' }))
    await usuario.click(await screen.findByTitle('Volúmenes'))
    expect(screen.getByRole('listitem', { name: 'Recurso datos.volume' })).toBeInTheDocument()
    expect(screen.queryByRole('listitem', { name: 'Tarjeta atareao' })).not.toBeInTheDocument()
  })

  it('una capa degradada se enseña sin romper el panel', () => {
    const modelo = modeloCompleto()
    modelo.layers.podman = { status: 'degraded', message: 'socket no disponible' }
    montar(modelo)

    expect(screen.getByText(/Capa Podman degradada/)).toBeInTheDocument()
    expect(screen.getByText(/socket no disponible/)).toBeInTheDocument()
    expect(screen.getByRole('listitem', { name: 'Tarjeta atareao' })).toBeInTheDocument()
  })

  it('sin modelo enseña carga y vacío según toque', () => {
    const { rerender } = render(
      <AppDeAntd>
        <MemoryRouter>
        <PanelDelModelo
          modelo={undefined}
          cargando
          onAccion={vi.fn()}
          onAccionTarjeta={vi.fn()}
          onEditar={vi.fn()}
          onVerRegistros={vi.fn()}
          onBorrar={vi.fn()}
          enCurso={null}
          progresoPorUnidad={{}}
        />
        </MemoryRouter>
      </AppDeAntd>,
    )
    expect(screen.getByLabelText('Cargando quadlets')).toBeInTheDocument()

    rerender(
      <AppDeAntd>
        <MemoryRouter>
        <PanelDelModelo
          modelo={modeloDelPanel()}
          cargando={false}
          onAccion={vi.fn()}
          onAccionTarjeta={vi.fn()}
          onEditar={vi.fn()}
          onVerRegistros={vi.fn()}
          onBorrar={vi.fn()}
          enCurso={null}
          progresoPorUnidad={{}}
        />
        </MemoryRouter>
      </AppDeAntd>,
    )
    expect(screen.getByText('No hay quadlets')).toBeInTheDocument()
  })
})

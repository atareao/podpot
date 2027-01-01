import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes, useLocation } from 'react-router-dom'
import { ErrorDeApi } from '../api/envelope'
import {
  abrirContenido,
  abrirReferenciado,
  crearContenido,
  estadoDelGenerador,
  guardarContenido,
  guardarReferenciado,
  listarCopiasReferenciado,
  restaurarCopia,
} from '../api/editor'
import { irAReautenticar } from '../api/sesion'
import { obtenerAjustes } from '../api/ajustes'
import type { Ajustes } from '../types/ajustes'
import { guardarBorrador } from '../lib/borradorDeEdicion'
import type { ContenidoAbierto, ReferenciadoAbierto } from '../types/editor'
import { ConIdioma } from '../../tests/idioma'
import type { Idioma } from '../i18n/tipos'
import Editor from './editor'

// La capa de red se dobla entera: las pruebas de pantalla no hablan con la API.
vi.mock('../api/editor', () => ({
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
  planMoverServicio: vi.fn(),
  moverServicio: vi.fn(),
  planRenombrarTarjeta: vi.fn(),
  renombrarTarjeta: vi.fn(),
  planBorrarEntidad: vi.fn(),
  borrarEntidad: vi.fn(),
  planBorrarTarjeta: vi.fn(),
  borrarTarjeta: vi.fn(),
}))

vi.mock('../api/sesion', () => ({
  irAReautenticar: vi.fn(),
}))

vi.mock('../api/ajustes', () => ({
  obtenerAjustes: vi.fn(),
  guardarAjustes: vi.fn(),
}))

function ajustesConDefecto(politica: string): Ajustes {
  return {
    default_auto_update: politica,
    check_frequency: 'daily',
    check_time: '04:00',
    webhook_update_available: false,
    webhook_url: null,
    webhook_state: 'off',
    webhook_legacy_tapped: false,
    rollback_window_minutes: 10,
    rollback_retention_days: 7,
    language: 'auto',
    origins: {},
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

const HUELLA = { size: 38, modified_at: 100, digest: 'abc' }
const CONTENIDO = '[Container]\nImage=docker.io/library/nginx:latest\n'

function abierto(campos: Partial<ContenidoAbierto> = {}): ContenidoAbierto {
  return {
    file_name: 'web.container',
    kind: 'container',
    content: CONTENIDO,
    fingerprint: HUELLA,
    backups: [],
    generator: { available: true, path: '/usr/lib/podman/quadlet', searched_paths: [], source: 'detected' },
    protected: false,
    ...campos,
  }
}

function PanelFalso() {
  const ubicacion = useLocation()
  return <p>{`Panel ${ubicacion.pathname}${ubicacion.search}`}</p>
}

function montarEditar(idioma: Idioma = 'es') {
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <ConIdioma idioma={idioma}>
        <AppDeAntd>
          <MemoryRouter initialEntries={['/editar/web.container']}>
            <Routes>
              <Route path="/editar/:archivo" element={<Editor modo="editar" />} />
              <Route path="/" element={<PanelFalso />} />
            </Routes>
          </MemoryRouter>
        </AppDeAntd>
      </ConIdioma>
    </QueryClientProvider>,
  )
}

const IDENTIDAD = {
  entity_id: 'web.container',
  key: 'AuthFile',
  value: '/home/lorenzo/secreto.json',
}

function referenciadoAbierto(
  campos: Partial<ReferenciadoAbierto> = {},
): ReferenciadoAbierto {
  return {
    ...IDENTIDAD,
    path: '/home/lorenzo/secreto.json',
    real_path: '/home/lorenzo/real/secreto.json',
    symlink: true,
    content: '{"secreto":1}\n',
    fingerprint: HUELLA,
    backups: [],
    affected_cards: ['atareao'],
    affected_services: ['web.container'],
    ...campos,
  }
}

function montarReferenciado(idioma: Idioma = 'es') {
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <ConIdioma idioma={idioma}>
        <AppDeAntd>
          <MemoryRouter
            initialEntries={[
              '/editar-referencia/web.container?key=AuthFile&value=%2Fhome%2Florenzo%2Fsecreto.json',
            ]}
          >
            <Routes>
              <Route
                path="/editar-referencia/:entidad"
                element={<Editor modo="referenciado" />}
              />
              <Route path="/" element={<PanelFalso />} />
            </Routes>
          </MemoryRouter>
        </AppDeAntd>
      </ConIdioma>
    </QueryClientProvider>,
  )
}

function montarCrear(entrada: string, idioma: Idioma = 'es') {
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return render(
    <QueryClientProvider client={cliente}>
      <ConIdioma idioma={idioma}>
        <AppDeAntd>
          <MemoryRouter initialEntries={[entrada]}>
            <Routes>
              <Route path="/crear/editor" element={<Editor modo="crear" />} />
              <Route path="/" element={<PanelFalso />} />
            </Routes>
          </MemoryRouter>
        </AppDeAntd>
      </ConIdioma>
    </QueryClientProvider>,
  )
}

/**
 * Teclea contenido INI en el editor.
 *
 * `usuario.type` interpreta `[…]` como descriptor de tecla física, no
 * como texto: teclear `[Container]` tal cual no escribe la sección y
 * el guardado saldría sin ella. Los corchetes se teclean por su código
 * de tecla para que el texto llegue entero, como al escribirlo a mano.
 */
async function teclear(
  usuario: ReturnType<typeof userEvent.setup>,
  area: HTMLElement,
  texto: string,
) {
  const escapado = texto.replace(/[[\]]/g, (corchete) =>
    corchete === '[' ? '[BracketLeft]' : '[BracketRight]',
  )
  await usuario.type(area, escapado)
}

beforeEach(() => {
  vi.resetAllMocks()
  sessionStorage.clear()
  vi.mocked(abrirContenido).mockResolvedValue(abierto())
  vi.mocked(abrirReferenciado).mockResolvedValue(referenciadoAbierto())
  vi.mocked(listarCopiasReferenciado).mockResolvedValue([
    { id: 'copia-1', created_at: 1767000000, actor: 'lorenzo', fingerprint: HUELLA },
  ])
  vi.mocked(estadoDelGenerador).mockResolvedValue({
    available: true,
    path: '/usr/lib/podman/quadlet',
    searched_paths: [],
    source: 'detected',
  })
  vi.mocked(obtenerAjustes).mockResolvedValue(ajustesConDefecto('none'))
})

describe('editor de texto', () => {
  it('abre el contenido entero y guardar marca pendiente sin reiniciar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarContenido).mockResolvedValue({
      file_name: 'web.container',
      fingerprint: { ...HUELLA, digest: 'def' },
      backup_id: 'copia-1',
      reloaded: true,
      unchanged: false,
    })
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    expect(area).toHaveValue(CONTENIDO)

    await usuario.clear(area)
    await teclear(usuario, area, '[Container]\nImage=docker.io/library/nginx:1.27\n')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    await waitFor(() =>
      expect(vi.mocked(guardarContenido)).toHaveBeenCalledWith(
        'web.container',
        '[Container]\nImage=docker.io/library/nginx:1.27\n',
        HUELLA,
      ),
    )
    expect(await screen.findByText('Guardado y pendiente de aplicar')).toBeInTheDocument()
    expect(screen.getByText(/nada se ha reiniciado/i)).toBeInTheDocument()
  })

  it('cancelar con cambios confirma el descarte antes de salir', async () => {
    const usuario = userEvent.setup()
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    await usuario.clear(area)
    await teclear(usuario, area, '[Container]\nImage=otra\n')
    await usuario.click(screen.getByRole('button', { name: 'Cancelar' }))

    const dialogo = await screen.findByRole('dialog')
    // Título y cuerpo se buscan por su hueco en el diálogo: por texto a
    // secas el título casa con más de un elemento dentro del diálogo.
    expect(
      within(dialogo).getByText('Descartar los cambios sin guardar', {
        selector: '.ant-modal-confirm-title',
      }),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText('El archivo en disco no se ha tocado.', {
        selector: '.ant-modal-confirm-content',
      }),
    ).toBeInTheDocument()
    // Todavía en el editor: salir exige confirmar en el diálogo.
    expect(screen.getByLabelText('Contenido de web.container')).toHaveValue(
      '[Container]\nImage=otra\n',
    )

    await usuario.click(within(dialogo).getByRole('button', { name: 'Descartar' }))
    expect(await screen.findByText('Panel /')).toBeInTheDocument()
    expect(vi.mocked(guardarContenido)).not.toHaveBeenCalled()
  })

  it('si no valida enseña la salida del generador y conserva el texto', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarContenido).mockRejectedValue(
      new ErrorDeApi(422, 'generator_rejected', 'el generador rechazó', {
        generator_output: 'web.container: clave desconocida Imagee',
      }),
    )
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    await usuario.clear(area)
    await teclear(usuario, area, '[Container]\nImagee=mal\n')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(
      await screen.findByText('El generador no valida este contenido: no se ha guardado'),
    ).toBeInTheDocument()
    expect(screen.getByText('web.container: clave desconocida Imagee')).toBeInTheDocument()
    expect(area).toHaveValue('[Container]\nImagee=mal\n')
  })

  it('conflicto enseña la diferencia y ninguna salida pisa sin decisión', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarContenido).mockRejectedValue(
      new ErrorDeApi(409, 'content_conflict', 'cambió en disco', {
        file_name: 'web.container',
        current_content: '[Container]\nImage=de-disco\n',
        current_fingerprint: { ...HUELLA, digest: 'disco' },
      }),
    )
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    await usuario.clear(area)
    await teclear(usuario, area, '[Container]\nImage=mia\n')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(
      await screen.findByText('El archivo cambió en disco desde que lo abriste'),
    ).toBeInTheDocument()
    expect(screen.getByText('- Image=de-disco')).toBeInTheDocument()
    expect(screen.getByText('+ Image=mia')).toBeInTheDocument()
    // El texto propio sigue en el editor: nada se pisó solo.
    expect(area).toHaveValue('[Container]\nImage=mia\n')

    await usuario.click(screen.getByRole('button', { name: 'Recargar desde disco' }))
    expect(area).toHaveValue('[Container]\nImage=de-disco\n')
  })

  it('sin generador abre en solo lectura con motivo y montaje que falta', async () => {
    vi.mocked(abrirContenido).mockResolvedValue(
      abierto({
        generator: {
          available: false,
          message: 'no se encuentra el generador Quadlet',
          searched_paths: ['/usr/lib/podman/quadlet'],
          source: 'none',
        },
      }),
    )
    montarEditar()

    expect(
      await screen.findByText('Sin generador alcanzable: solo lectura'),
    ).toBeInTheDocument()
    expect(screen.getByText(/PODPOT_QUADLET_GENERATOR/)).toBeInTheDocument()
    expect(screen.getByLabelText('Contenido de web.container')).toHaveAttribute('readonly')
    expect(screen.getByRole('button', { name: 'Guardar' })).toBeDisabled()
  })

  it('la Quadlet propia se edita con aviso de no aplicar hasta reiniciar', async () => {
    vi.mocked(abrirContenido).mockResolvedValue(
      abierto({ file_name: 'podpot.container', protected: true }),
    )
    montarEditar()

    expect(await screen.findByText('Esta es la Quadlet de podpot')).toBeInTheDocument()
    expect(screen.getByText(/no se aplica hasta el siguiente reinicio/i)).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Guardar' })).not.toBeDisabled()
  })

  it('reauth conserva el borrador y no guarda solo al volver', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarContenido).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'reautentícate'),
    )
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    await usuario.clear(area)
    await teclear(usuario, area, '[Container]\nImage=nueva\n')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(
      await screen.findByText('Guardar pide reautenticación reciente'),
    ).toBeInTheDocument()
    await usuario.click(screen.getByRole('button', { name: 'Reautenticarse' }))
    expect(vi.mocked(irAReautenticar)).toHaveBeenCalledWith('/editar/web.container')
    // El borrador quedó guardado para la vuelta, con texto y huella.
    expect(sessionStorage.getItem('podpot:borrador-de-edicion')).toContain('Image=nueva')
  })

  it('al volver de reautenticar restaura el borrador sin guardar solo', async () => {
    guardarBorrador({
      file_name: 'web.container',
      modo: 'editar',
      texto: '[Container]\nImage=del-borrador\n',
      huella_base: HUELLA,
    })
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    await waitFor(() => expect(area).toHaveValue('[Container]\nImage=del-borrador\n'))
    expect(vi.mocked(guardarContenido)).not.toHaveBeenCalled()
  })

  it('recarga fallida ofrece restaurar la versión anterior a un clic', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarContenido).mockRejectedValue(
      new ErrorDeApi(502, 'reload_failed_after_save', 'recarga fallida', {
        file_name: 'web.container',
        fingerprint: { ...HUELLA, digest: 'nueva' },
        backup_id: 'copia-1',
        message: 'systemd no recargó',
      }),
    )
    vi.mocked(restaurarCopia).mockResolvedValue({
      file_name: 'web.container',
      fingerprint: HUELLA,
      reloaded: true,
      unchanged: false,
    })
    montarEditar()

    const area = await screen.findByLabelText('Contenido de web.container')
    await usuario.clear(area)
    await teclear(usuario, area, '[Container]\nImage=nueva\n')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    expect(
      await screen.findByText('Guardado, pero la recarga de systemd falló'),
    ).toBeInTheDocument()
    await usuario.click(
      screen.getByRole('button', { name: 'Restaurar la versión anterior' }),
    )
    await waitFor(() =>
      expect(vi.mocked(restaurarCopia)).toHaveBeenCalledWith('web.container', 'copia-1', {
        ...HUELLA,
        digest: 'nueva',
      }),
    )
  })

  it('crear precarga la plantilla con etiqueta y guarda sin arrancar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearContenido).mockResolvedValue({
      file_name: 'web.container',
      fingerprint: HUELLA,
      reloaded: true,
      unchanged: false,
    })
    montarCrear('/crear/editor?archivo=web.container&tarjeta=blog')

    const area = await screen.findByLabelText('Contenido de web.container')
    await waitFor(() =>
      expect(area).toHaveValue(
        '[Container]\nImage=docker.io/library/nginx:latest\nLabel=podpot.stack=blog\n',
      ),
    )
    expect(screen.getByText(/nada se arranca al crear/i)).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Crear' }))
    await waitFor(() =>
      expect(vi.mocked(crearContenido)).toHaveBeenCalledWith(
        'web.container',
        '[Container]\nImage=docker.io/library/nginx:latest\nLabel=podpot.stack=blog\n',
      ),
    )
    expect(await screen.findByText('Panel /?creada=web.container')).toBeInTheDocument()
  })

  it('crear un servicio lleva la política por defecto de Ajustes dicha antes de guardar', async () => {
    vi.mocked(obtenerAjustes).mockResolvedValue(ajustesConDefecto('registry'))
    montarCrear('/crear/editor?archivo=web.container&tarjeta=blog')

    const area = await screen.findByLabelText('Contenido de web.container')
    await waitFor(() =>
      expect(area).toHaveValue(
        '[Container]\nImage=docker.io/library/nginx:latest\nAutoUpdate=registry\nLabel=podpot.stack=blog\n',
      ),
    )
    expect(
      await screen.findByText(/la plantilla lleva AutoUpdate=registry/i),
    ).toBeInTheDocument()
  })

  it('crear un recurso precarga su plantilla sin etiqueta', async () => {
    montarCrear('/crear/editor?archivo=cache.volume&tipo=volume')

    const area = await screen.findByLabelText('Contenido de cache.volume')
    await waitFor(() => expect(area).toHaveValue('[Volume]\n'))
    expect(within(document.body).queryByText(/podpot\.stack/)).not.toBeInTheDocument()
  })

  it('nombre en uso al crear bloquea y conserva el texto', async () => {
    const usuario = userEvent.setup()
    vi.mocked(crearContenido).mockRejectedValue(
      new ErrorDeApi(409, 'duplicate', 'ya existe una quadlet con ese nombre'),
    )
    montarCrear('/crear/editor?archivo=web.container&tarjeta=blog')

    await screen.findByLabelText('Contenido de web.container')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    expect(
      await screen.findByText('ya existe una quadlet con ese nombre'),
    ).toBeInTheDocument()
    expect(screen.queryByText(/Panel \//)).not.toBeInTheDocument()
  })
  it('referenciado tras enlace se guarda sin generador ni recarga y lista copias', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarReferenciado).mockResolvedValue({
      ...IDENTIDAD,
      path: '/home/lorenzo/secreto.json',
      real_path: '/home/lorenzo/real/secreto.json',
      symlink: true,
      fingerprint: { ...HUELLA, digest: 'def' },
      backup_id: 'copia-2',
      reloaded: false,
      unchanged: false,
      affected_cards: ['atareao'],
      affected_services: ['web.container'],
    })
    montarReferenciado()

    const area = await screen.findByLabelText(
      'Contenido de /home/lorenzo/secreto.json',
    )
    expect(area).toHaveValue('{"secreto":1}\n')
    expect(screen.getByText('Archivo referenciado')).toBeInTheDocument()
    expect(
      screen.getByText(/se edita su destino, \/home\/lorenzo\/real\/secreto\.json/),
    ).toBeInTheDocument()
    expect(screen.getByText(/no recarga systemd y no reinicia nada/)).toBeInTheDocument()
    // Las copias del referenciado viven en su editor.
    expect(await screen.findByRole('button', { name: 'Restaurar' })).toBeInTheDocument()

    await usuario.clear(area)
    await usuario.type(area, 'secreto nuevo')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    await waitFor(() =>
      expect(vi.mocked(guardarReferenciado)).toHaveBeenCalledWith(
        IDENTIDAD,
        'secreto nuevo',
        HUELLA,
      ),
    )
    expect(await screen.findByText('Guardado y pendiente de aplicar')).toBeInTheDocument()
    expect(
      screen.getByText(/Sin validación ni recarga: nada se ha reiniciado/),
    ).toBeInTheDocument()
    expect(vi.mocked(guardarContenido)).not.toHaveBeenCalled()
  })

  it('abrir un referenciado sin reauth reciente no enseña contenido', async () => {
    const usuario = userEvent.setup()
    vi.mocked(abrirReferenciado).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'reautentícate'),
    )
    montarReferenciado()

    expect(
      await screen.findByText('Abrir este archivo pide reautenticación reciente'),
    ).toBeInTheDocument()
    expect(screen.queryByLabelText(/Contenido de/)).not.toBeInTheDocument()
    await usuario.click(screen.getByRole('button', { name: 'Reautenticarse' }))
    expect(vi.mocked(irAReautenticar)).toHaveBeenCalledWith(
      '/editar-referencia/web.container?key=AuthFile&value=%2Fhome%2Florenzo%2Fsecreto.json',
    )
    // Sin texto editado no se deja borrador que pise el contenido.
    expect(sessionStorage.getItem('podpot:borrador-de-edicion')).toBeNull()
  })

  it('referenciado no editable enseña motivo y montaje que falta', async () => {
    vi.mocked(abrirReferenciado).mockRejectedValue(
      new ErrorDeApi(409, 'reference_not_editable', 'no editable', {
        reason: 'no existe y su directorio padre tampoco',
        path: '/fuera/secreto.json',
        missing_mount: 'Volume=/fuera:/fuera:rw',
      }),
    )
    montarReferenciado()

    expect(
      await screen.findByText(
        'Este archivo referenciado no se puede editar desde el panel',
      ),
    ).toBeInTheDocument()
    expect(
      screen.getByText('no existe y su directorio padre tampoco'),
    ).toBeInTheDocument()
    expect(screen.getByText('Volume=/fuera:/fuera:rw')).toBeInTheDocument()
    expect(screen.queryByLabelText(/Contenido de/)).not.toBeInTheDocument()
  })

  it('in English: opens, saves and says it is pending application', async () => {
    const usuario = userEvent.setup()
    vi.mocked(guardarContenido).mockResolvedValue({
      file_name: 'web.container',
      fingerprint: { ...HUELLA, digest: 'def' },
      backup_id: 'copia-1',
      reloaded: true,
      unchanged: false,
    })
    montarEditar('en')

    const area = await screen.findByLabelText('Content of web.container')
    expect(area).toHaveValue(CONTENIDO)
    expect(
      screen.getByRole('heading', { name: 'Edit web.container' }),
    ).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Back' })).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Save' }))

    const aviso = await screen.findByRole('alert')
    expect(
      within(aviso).getByText('Saved and pending application'),
    ).toBeInTheDocument()
    expect(
      within(aviso).getByText(
        'Nothing has been restarted: apply the change from the card whenever you want.',
      ),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Cancel' })).toBeInTheDocument()
  })
})

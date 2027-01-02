import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { abrirContenido, listarCopias, restaurarCopia } from '../../api/editor'
import { ErrorDeApi } from '../../api/envelope'
import type { CopiaPrevia } from '../../types/editor'
import { ConIdioma } from '../../../tests/idioma'
import type { Idioma } from '../../i18n/tipos'
import { CopiasPrevias } from './CopiasPrevias'

// Las copias hablan con la API del editor y el salto a reautenticarse
// es una navegación: se doblan para no salir de la prueba.
vi.mock('../../api/editor', () => ({
  abrirContenido: vi.fn(),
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

vi.mock('../../api/sesion', () => ({
  irAReautenticar: vi.fn(),
}))

const HUELLA = { size: 10, modified_at: 1, digest: 'abc' }

function copia(id: string, actor: string): CopiaPrevia {
  return { id, created_at: 1767000000, actor, fingerprint: HUELLA }
}

function montar(alRestaurar = vi.fn(), idioma: Idioma = 'es') {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  render(
    <QueryClientProvider client={cliente}>
      <ConIdioma idioma={idioma}>
        <AppDeAntd>
          <CopiasPrevias archivo="web.container" alRestaurar={alRestaurar} />
        </AppDeAntd>
      </ConIdioma>
    </QueryClientProvider>,
  )
  return { alRestaurar }
}

beforeEach(() => {
  vi.resetAllMocks()
  vi.mocked(abrirContenido).mockResolvedValue({
    file_name: 'web.container',
    kind: 'container',
    content: '[Container]\nImage=web\n',
    fingerprint: HUELLA,
    backups: [],
    generator: { available: true, searched_paths: [], source: 'detected' },
    protected: false,
  })
  vi.mocked(restaurarCopia).mockResolvedValue({
    file_name: 'web.container',
    fingerprint: HUELLA,
    reloaded: true,
    unchanged: false,
  })
})

describe('copias previas', () => {
  it('lista las copias con fecha y quién guardó', async () => {
    vi.mocked(listarCopias).mockResolvedValue([copia('copia-1', 'lorenzo')])

    montar()

    const fecha = new Date(1767000000 * 1000).toLocaleString('es-ES')
    const elemento = await screen.findByRole('listitem')
    expect(within(elemento).getByText(`${fecha} · guardó lorenzo`)).toBeInTheDocument()
    expect(within(elemento).getByRole('button', { name: 'Restaurar' })).toBeInTheDocument()
    expect(vi.mocked(listarCopias).mock.calls[0][0]).toBe('web.container')
  })

  it('sin copias lo dice y no enseña lista', async () => {
    vi.mocked(listarCopias).mockResolvedValue([])

    montar()

    expect(
      await screen.findByText('Todavía no hay copias previas de este archivo.'),
    ).toBeInTheDocument()
    expect(screen.queryByRole('listitem')).not.toBeInTheDocument()
  })

  it('si listar falla enseña el error y no el vacío', async () => {
    vi.mocked(listarCopias).mockRejectedValue(new Error('sin copias hoy'))

    montar()

    expect(await screen.findByText('sin copias hoy')).toBeInTheDocument()
    expect(screen.queryByText('Cargando copias…')).not.toBeInTheDocument()
    expect(
      screen.queryByText('Todavía no hay copias previas de este archivo.'),
    ).not.toBeInTheDocument()
  })

  it('restaurar confirmado avisa, recarga la lista y llama a alRestaurar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarCopias)
      .mockResolvedValueOnce([copia('copia-1', 'lorenzo')])
      .mockResolvedValue([copia('copia-2', 'bautista'), copia('copia-1', 'lorenzo')])
    const { alRestaurar } = montar()

    const elemento = await screen.findByRole('listitem')
    await usuario.click(within(elemento).getByRole('button', { name: 'Restaurar' }))
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(
        'Se sustituirá el contenido actual de web.container por el de esa copia. Lo sustituido también se copiará antes, así que se podrá volver. Nada se reinicia: quedará pendiente de aplicar.',
      ),
    ).toBeInTheDocument()
    await usuario.click(within(dialogo).getByRole('button', { name: 'Restaurar' }))

    expect(
      await screen.findByText(
        'Copia restaurada. Queda pendiente de aplicar: nada se ha reiniciado.',
      ),
    ).toBeInTheDocument()
    expect(vi.mocked(restaurarCopia)).toHaveBeenCalledWith('web.container', 'copia-1', HUELLA)
    // La invalidación relee la lista: entra la copia de lo sustituido.
    const fecha = new Date(1767000000 * 1000).toLocaleString('es-ES')
    expect(await screen.findByText(`${fecha} · guardó bautista`)).toBeInTheDocument()
    // El aviso a la ficha sale tras invalidar la lista: puede llegar
    // una vuelta después de que la lista nueva ya se vea.
    await waitFor(() => expect(alRestaurar).toHaveBeenCalledTimes(1))
  })

  it('un conflicto al restaurar se dice y sobrevive a la recarga de la lista', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarCopias).mockResolvedValue([copia('copia-1', 'lorenzo')])
    vi.mocked(restaurarCopia).mockRejectedValue(
      new ErrorDeApi(409, 'content_conflict', 'conflicto'),
    )
    const { alRestaurar } = montar()

    const elemento = await screen.findByRole('listitem')
    await usuario.click(within(elemento).getByRole('button', { name: 'Restaurar' }))
    const dialogo = await screen.findByRole('dialog')
    await usuario.click(within(dialogo).getByRole('button', { name: 'Restaurar' }))

    expect(
      await screen.findByText(
        'El archivo cambió en disco mientras se restauraba. Vuelve a intentarlo para restaurar sobre lo que hay ahora.',
      ),
    ).toBeInTheDocument()
    await waitFor(() => expect(vi.mocked(listarCopias)).toHaveBeenCalledTimes(2))
    expect(
      screen.getByText(
        'El archivo cambió en disco mientras se restauraba. Vuelve a intentarlo para restaurar sobre lo que hay ahora.',
      ),
    ).toBeInTheDocument()
    expect(alRestaurar).not.toHaveBeenCalled()
  })

  it('restaurar sin reautenticación reciente guía a reautenticarse y no finge éxito', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarCopias).mockResolvedValue([copia('copia-1', 'lorenzo')])
    vi.mocked(restaurarCopia).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'reautentícate'),
    )
    const { alRestaurar } = montar()

    const elemento = await screen.findByRole('listitem')
    await usuario.click(within(elemento).getByRole('button', { name: 'Restaurar' }))
    const dialogo = await screen.findByRole('dialog')
    await usuario.click(within(dialogo).getByRole('button', { name: 'Restaurar' }))

    expect(
      await screen.findByText('Restaurar pide reautenticación reciente'),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Reautenticarse' })).toBeInTheDocument()
    expect(
      screen.queryByText('Copia restaurada. Queda pendiente de aplicar: nada se ha reiniciado.'),
    ).not.toBeInTheDocument()
    expect(alRestaurar).not.toHaveBeenCalled()
  })

  it('in English: lists with an English date and confirms the restore', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarCopias).mockResolvedValue([copia('copia-1', 'lorenzo')])
    montar(vi.fn(), 'en')

    expect(screen.getByText('Previous copies')).toBeInTheDocument()
    const fecha = new Date(1767000000 * 1000).toLocaleString('en-GB', {
      hour12: false,
    })
    const elemento = await screen.findByRole('listitem')
    expect(
      within(elemento).getByText(`${fecha} · saved by lorenzo`),
    ).toBeInTheDocument()

    await usuario.click(within(elemento).getByRole('button', { name: 'Restore' }))
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(`Restore the copy from ${fecha}`, {
        selector: '.ant-modal-confirm-title',
      }),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText(
        'The current content of web.container will be replaced by that copy. What is replaced will also be copied first, so you can go back. Nothing is restarted: it will be pending application.',
      ),
    ).toBeInTheDocument()
    expect(within(dialogo).getByRole('button', { name: 'Cancel' })).toBeInTheDocument()
  })
})

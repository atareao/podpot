import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { ejecutarPolitica, planPolitica } from '../../api/politica'
import type { PlanDePolitica } from '../../types/modelo'
import { ConIdioma } from '../../../tests/idioma'
import { DialogoPolitica } from './DialogoPolitica'

vi.mock('../../api/politica', () => ({
  planPolitica: vi.fn(),
  ejecutarPolitica: vi.fn(),
}))

const HUELLA = { size: 38, modified_at: 100, digest: 'abc' }

function plan(campos: Partial<PlanDePolitica> = {}): PlanDePolitica {
  return {
    target_type: 'service',
    target_id: 'web.container',
    target_name: 'web.container',
    policy: 'registry',
    files: [
      {
        file_name: 'web.container',
        service_id: 'web.container',
        card_id: 'own:web.container',
        card_name: 'web',
        current_policy: 'none',
        fingerprint: HUELLA,
        changes: true,
      },
    ],
    unchanged_services: [],
    blockers: [],
    exclusions: [],
    warnings: [],
    executable: true,
    unchanged: false,
    requires_reauth: false,
    generator: { available: true, searched_paths: [], source: 'detected' },
    ...campos,
  }
}

function montar(
  props: Partial<Parameters<typeof DialogoPolitica>[0]> = {},
  idioma: 'es' | 'en' = 'es',
) {
  const alTerminar = vi.fn()
  const alCerrar = vi.fn()
  const alReautenticar = vi.fn()
  render(
    <ConIdioma idioma={idioma}>
      <AppDeAntd>
        <DialogoPolitica
          destino="servicio"
          id="web.container"
          nombre="web.container"
          politicaActual="none"
          alCerrar={alCerrar}
          alTerminar={alTerminar}
          alReautenticar={alReautenticar}
          {...props}
        />
      </AppDeAntd>
    </ConIdioma>,
  )
  return { alTerminar, alCerrar, alReautenticar }
}

beforeEach(() => {
  vi.resetAllMocks()
})

describe('diálogo de política', () => {
  it('enseña el plan exacto y ejecuta la lista confirmada', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planPolitica).mockImplementation((_destino, _id, politica) =>
      Promise.resolve(plan({ policy: politica ?? 'none', unchanged: politica === 'none' })),
    )
    vi.mocked(ejecutarPolitica).mockResolvedValue({
      target_type: 'service',
      target_id: 'web.container',
      target_name: 'web.container',
      policy: 'registry',
      files: [{ file_name: 'web.container', status: 'changed', fingerprint: HUELLA }],
      reloaded: true,
      unchanged: false,
      partial: false,
    })
    const { alTerminar } = montar()

    expect(await screen.findByText(/nada cambiaría/i)).toBeInTheDocument()
    await usuario.click(screen.getByRole('radio', { name: 'Registro (AutoUpdate=registry)' }))

    const lista = await screen.findByRole('list', { name: 'Archivos del plan de política' })
    expect(within(lista).getByText(/web\.container — de sin autoactualización a registry/)).toBeInTheDocument()
    expect(screen.getByText(/nada se reinicia ni se descarga/i)).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Sí, aplicar la política' }))
    expect(ejecutarPolitica).toHaveBeenCalledWith(
      'servicio',
      'web.container',
      expect.objectContaining({ policy: 'registry' }),
    )
    expect(alTerminar).toHaveBeenCalled()
  })

  it('un bloqueo se enseña con su motivo y no deja ejecutar', async () => {
    vi.mocked(planPolitica).mockResolvedValue(
      plan({
        executable: false,
        blockers: [
          {
            code: 'auto_update_unqualified_image',
            message: 'web.container declara la imagen sin cualificar',
            file_name: 'web.container',
          },
        ],
      }),
    )
    montar({ politicaActual: 'registry' })

    expect(
      await screen.findByText('web.container declara la imagen sin cualificar'),
    ).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Sí, aplicar la política' })).toBeDisabled()
  })

  it('la propia no ofrece activarla y sí quitarla', async () => {
    vi.mocked(planPolitica).mockResolvedValue(plan({ policy: 'registry', unchanged: true }))
    montar({ politicaActual: 'registry', protegida: true })

    expect(await screen.findByText(/no se activa la autoactualización a sí mismo/i)).toBeInTheDocument()
    expect(screen.getByRole('radio', { name: 'Registro (AutoUpdate=registry)' })).toBeDisabled()
    expect(screen.getByRole('radio', { name: 'Sin autoactualización' })).toBeEnabled()
  })

  it('aplicar el defecto enseña exclusiones y el parcial por elemento', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planPolitica).mockResolvedValue(
      plan({
        target_type: 'default',
        target_id: 'default',
        exclusions: [
          {
            code: 'protected_unit',
            message: 'podpot.container es la unidad propia de podpot y queda excluida',
            file_name: 'podpot.container',
          },
        ],
        requires_reauth: true,
      }),
    )
    vi.mocked(ejecutarPolitica).mockResolvedValue({
      target_type: 'default',
      target_id: 'default',
      target_name: 'los existentes',
      policy: 'registry',
      files: [
        { file_name: 'web.container', status: 'changed', fingerprint: HUELLA },
        { file_name: 'db.container', status: 'failed', message: 'cambió desde el plan' },
      ],
      reloaded: true,
      unchanged: false,
      partial: true,
    })
    const { alTerminar } = montar({ destino: 'defecto', id: '', nombre: 'los existentes' })

    expect(await screen.findByText(/excluido: podpot\.container/i)).toBeInTheDocument()
    expect(screen.getByText('Esta operación pide reautenticación reciente.')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Sí, aplicar la política' }))
    const resultado = await screen.findByRole('list', { name: 'Resultado por archivo' })
    expect(within(resultado).getByText(/db\.container — falló: cambió desde el plan/)).toBeInTheDocument()
    expect(alTerminar).not.toHaveBeenCalled()
  })

  it('in English: exact plan, title inside the dialog and confirm', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planPolitica).mockImplementation((_destino, _id, politica) =>
      Promise.resolve(plan({ policy: politica ?? 'none', unchanged: politica === 'none' })),
    )
    vi.mocked(ejecutarPolitica).mockResolvedValue({
      target_type: 'service',
      target_id: 'web.container',
      target_name: 'web.container',
      policy: 'registry',
      files: [{ file_name: 'web.container', status: 'changed', fingerprint: HUELLA }],
      reloaded: true,
      unchanged: false,
      partial: false,
    })
    const { alTerminar } = montar({}, 'en')

    const dialogo = screen.getByRole('dialog')
    expect(within(dialogo).getByText('Policy for web.container')).toBeInTheDocument()
    expect(
      await within(dialogo).findByText(
        'Nothing would change: the policy is already no auto-update.',
      ),
    ).toBeInTheDocument()
    await usuario.click(
      within(dialogo).getByRole('radio', { name: 'Registry (AutoUpdate=registry)' }),
    )

    const lista = await within(dialogo).findByRole('list', {
      name: 'Files in the policy plan',
    })
    expect(
      within(lista).getByText('web.container — from no auto-update to registry'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText(
        'Only the AutoUpdate= line is rewritten, validating with the generator, with a backup copy of each file and one systemd reload. Nothing is restarted or downloaded: the policy stays pending until each container is recreated.',
      ),
    ).toBeInTheDocument()
    expect(within(dialogo).getByRole('button', { name: 'Cancel' })).toBeEnabled()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Yes, apply the policy' }),
    )
    expect(ejecutarPolitica).toHaveBeenCalledWith(
      'servicio',
      'web.container',
      expect.objectContaining({ policy: 'registry' }),
    )
    expect(alTerminar).toHaveBeenCalled()
  })
})

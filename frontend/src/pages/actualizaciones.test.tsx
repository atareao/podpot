import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes } from 'react-router-dom'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import {
  activarTemporizador,
  cambiarHora,
  lanzarInmediata,
  pararTemporizador,
  quitarHora,
  vistaTemporizador,
} from '../api/temporizador'
import type { VistaTemporizador } from '../types/temporizador'
import Actualizaciones from './actualizaciones'

vi.mock('../api/temporizador', () => ({
  vistaTemporizador: vi.fn(),
  activarTemporizador: vi.fn(),
  pararTemporizador: vi.fn(),
  lanzarInmediata: vi.fn(),
  cambiarHora: vi.fn(),
  quitarHora: vi.fn(),
}))

function vista(): VistaTemporizador {
  return {
    timer: {
      name: 'podman-auto-update.timer',
      exists: true,
      load_state: 'loaded',
      active_state: 'inactive',
      sub_state: 'dead',
      unit_file_state: 'disabled',
      fragment_path: '/usr/lib/systemd/user/podman-auto-update.timer',
      drop_in_paths: [],
    },
    service: {
      name: 'podman-auto-update.service',
      exists: true,
      load_state: 'loaded',
      active_state: 'inactive',
      sub_state: 'dead',
      unit_file_state: 'static',
      fragment_path: '/usr/lib/systemd/user/podman-auto-update.service',
      drop_in_paths: [],
    },
    calendars: [
      { base: 'OnCalendar', spec: '*-*-* 00:00:00', next_elapse_at_ms: 1800000000000 },
    ],
    next_elapse_at_ms: 1800000000000,
    last_trigger_at_ms: 1799000000000,
    service_command: [['/usr/bin/podman', 'auto-update']],
    prunes_images: false,
    schedule: {
      drop_ins: [],
      foreign_drop_ins: [],
      read_only: false,
      blockers: [],
    },
    active_policies: [
      {
        file_name: 'web.container',
        service_id: 'web',
        card_id: 'label:web',
        card_name: 'web',
        declared: 'registry',
        effective: 'registry',
        pending: false,
      },
    ],
    warning:
      'el temporizador de autoactualización está parado: la política no se aplicará sola; actívalo en Actualizaciones',
    dry_run:
      'la comprobación en seco llega con el motor de comprobación del siguiente paso; de momento no hay botón que fingir',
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
        <MemoryRouter initialEntries={['/actualizaciones']}>
          <Routes>
            <Route path="/actualizaciones" element={<Actualizaciones />} />
          </Routes>
        </MemoryRouter>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  vi.mocked(vistaTemporizador).mockResolvedValue(vista())
  vi.mocked(activarTemporizador).mockResolvedValue(vista())
  vi.mocked(pararTemporizador).mockResolvedValue(vista())
  vi.mocked(cambiarHora).mockResolvedValue(vista())
  vi.mocked(quitarHora).mockResolvedValue(vista())
  vi.mocked(lanzarInmediata).mockResolvedValue({
    id: 'job-1',
    kind: 'auto-update-run',
    actor: 'sin-sesion',
    target_type: 'timer',
    target_id: 'podman-auto-update.service',
    card_ids: ['label:web'],
    state: 'queued',
    elements: [
      {
        id: 'podman-auto-update.service',
        unit: 'podman-auto-update.service',
        status: 'pending',
      },
    ],
    output: [],
    output_truncated: false,
    created_at_ms: 1800000000000,
  })
})

describe('página de actualizaciones', () => {
  it('enseña estado, aviso real, políticas y en seco sin botón muerto', async () => {
    montar()
    expect(
      await screen.findByText('Política activa sin temporizador'),
    ).toBeInTheDocument()
    const estado = screen.getByRole('region', { name: 'Estado del temporizador' })
    expect(
      within(estado).getByText(
        'podman-auto-update.timer: inactive, disabled (dead).',
      ),
    ).toBeInTheDocument()
    expect(
      within(estado).getByText(/OnCalendar=\*-\*-\* 00:00:00/),
    ).toBeInTheDocument()
    const politicas = screen.getByRole('region', { name: 'Políticas activas' })
    expect(within(politicas).getByText(/web \/ web: registry/)).toBeInTheDocument()
    const seco = screen.getByRole('region', { name: 'Comprobación en seco' })
    expect(
      within(seco).getByText(/la comprobación en seco llega con el motor/),
    ).toBeInTheDocument()
    expect(
      within(seco).queryByRole('button'),
    ).not.toBeInTheDocument()
  })

  it('activar pide confirmación que dice qué se programa', async () => {
    const usuario = userEvent.setup()
    montar()
    const estado = await screen.findByRole('region', {
      name: 'Estado del temporizador',
    })
    await usuario.click(
      within(estado).getByRole('button', { name: 'Activar el temporizador' }),
    )
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(/Se habilitará y arrancará podman-auto-update\.timer/),
    ).toBeInTheDocument()
    await usuario.click(within(dialogo).getByRole('button', { name: 'Confirmar' }))
    expect(activarTemporizador).toHaveBeenCalledTimes(1)
  })

  it('la inmediata confirma con la poda leída', async () => {
    const usuario = userEvent.setup()
    montar()
    const estado = await screen.findByRole('region', {
      name: 'Estado del temporizador',
    })
    await usuario.click(
      within(estado).getByRole('button', { name: 'Actualizar ahora' }),
    )
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(/el servicio no poda imágenes/),
    ).toBeInTheDocument()
    await usuario.click(within(dialogo).getByRole('button', { name: 'Confirmar' }))
    expect(lanzarInmediata).toHaveBeenCalledTimes(1)
  })

  it('cambiar la hora confirma la hora tecleada', async () => {
    const usuario = userEvent.setup()
    montar()
    const horario = await screen.findByRole('region', {
      name: 'Hora del temporizador',
    })
    await usuario.type(
      within(horario).getByLabelText('Hora diaria del temporizador'),
      '04:30',
    )
    await usuario.click(
      within(horario).getByRole('button', { name: 'Cambiar la hora' }),
    )
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(/hora diaria 04:30/),
    ).toBeInTheDocument()
    await usuario.click(within(dialogo).getByRole('button', { name: 'Confirmar' }))
    expect(cambiarHora).toHaveBeenCalledWith('04:30', undefined)
  })

  it('el degradado se enseña con remedio y bloquea activar', async () => {
    const degradada = vista()
    degradada.timer.unit_file_state = 'masked'
    degradada.timer_degraded = {
      code: 'timer_masked',
      message: 'la unidad podman-auto-update.timer está enmascarada',
      remedy:
        'desenmascárala a mano con systemctl --user unmask podman-auto-update.timer',
    }
    vi.mocked(vistaTemporizador).mockResolvedValue(degradada)
    montar()
    expect(
      await screen.findByText('la unidad podman-auto-update.timer está enmascarada'),
    ).toBeInTheDocument()
    const estado = screen.getByRole('region', { name: 'Estado del temporizador' })
    expect(
      within(estado).getByRole('button', { name: 'Activar el temporizador' }),
    ).toBeDisabled()
  })

  it('sin montaje la hora es solo lectura con el montaje exacto', async () => {
    const soloLectura = vista()
    soloLectura.schedule = {
      drop_ins: [],
      foreign_drop_ins: [],
      read_only: true,
      missing_mount:
        'Volume=%h/.config/systemd/user/podman-auto-update.timer.d:%h/.config/systemd/user/podman-auto-update.timer.d',
      blockers: [
        {
          code: 'timer_drop_in_read_only',
          message: 'el directorio de drop-ins no es escribible',
          remedy: 'añade el montaje',
        },
      ],
    }
    vi.mocked(vistaTemporizador).mockResolvedValue(soloLectura)
    montar()
    expect(
      await screen.findByText('La hora se enseña en solo lectura'),
    ).toBeInTheDocument()
    expect(
      screen.getByText(/podman-auto-update\.timer\.d:%h/),
    ).toBeInTheDocument()
    const horario = screen.getByRole('region', { name: 'Hora del temporizador' })
    expect(
      within(horario).getByRole('button', { name: 'Cambiar la hora' }),
    ).toBeDisabled()
  })
})

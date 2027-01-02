import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes } from 'react-router-dom'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { ConIdioma } from '../../tests/idioma'
import {
  activarTemporizador,
  cambiarHora,
  lanzarInmediata,
  pararTemporizador,
  quitarHora,
  vistaTemporizador,
} from '../api/temporizador'
import {
  comprobarActualizaciones,
  comprobarVersionPodpot,
  comprobacionEnSeco,
  ejecutarUpdateGlobal,
  planUpdateGlobal,
  vistaComprobacion,
} from '../api/comprobacion'
import type { VistaTemporizador } from '../types/temporizador'
import type { VistaComprobacion } from '../types/comprobacion'
import Actualizaciones from './actualizaciones'

vi.mock('../api/comprobacion', () => ({
  vistaComprobacion: vi.fn(),
  comprobarActualizaciones: vi.fn(),
  comprobarVersionPodpot: vi.fn(),
  comprobacionEnSeco: vi.fn(),
  planUpdateGlobal: vi.fn(),
  ejecutarUpdateGlobal: vi.fn(),
}))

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
      'la comprobación en seco mira solo los servicios con política efectiva registry o local, sin descargar nada; lo declarado pendiente de aplicar no entra, porque el temporizador aplica la etiqueta del contenedor',
  }
}

function comprobacion(): VistaComprobacion {
  return {
    last_check: {
      checked_at_ms: 1800000000000,
      origin: 'manual',
      available: 1,
      up_to_date: 1,
      not_checkable: 1,
      annotated: true,
      skipped: 1,
      skipped_services: ['cron.container'],
    },
    periodic: {
      frequency: 'daily',
      time: '04:00',
      next_check_at_ms: 1800000000000,
      timezone: 'Europe/Madrid',
      skipped_services: ['cron.container'],
    },
    previous_images: [
      {
        service_id: 'web.container',
        service_name: 'web',
        card_id: 'label:web',
        card_name: 'web',
        unit: 'web.service',
        previous_image_id: 'sha256:vieja',
        candidate_image_id: 'sha256:nueva',
        updated_at_ms: 1800000000000,
        origin: 'selected',
      },
    ],
    services: [
      {
        service_id: 'web.container',
        service_name: 'web',
        card_id: 'label:web',
        card_name: 'web',
        unit: 'web.service',
        declared_image: 'docker.io/library/nginx:latest',
        source_kind: 'registry',
        status: 'available',
        code: 'new_digest',
        message: 'hay digest nuevo en el registro sobre la imagen local',
        checked_at_ms: 1800000000000,
        previous_image_saved: true,
      },
      {
        service_id: 'db.container',
        service_name: 'db',
        card_id: 'label:web',
        card_name: 'web',
        unit: 'db.service',
        declared_image: 'docker.io/library/postgres:latest',
        source_kind: 'registry',
        status: 'up_to_date',
        message: 'el digest del registro casa con la imagen en uso',
        checked_at_ms: 1800000000000,
      },
      {
        service_id: 'privado.container',
        service_name: 'privado',
        card_id: 'label:privado',
        card_name: 'privado',
        unit: 'privado.service',
        declared_image: 'registro.example.test/app:latest',
        source_kind: 'registry',
        status: 'not_checkable',
        code: 'auth_file_unreachable',
        message: 'el AuthFile= declarado no es alcanzable desde podpot',
        remedy: 'monta el archivo en el Quadlet de podpot o declara un .image',
        checked_at_ms: 1800000000000,
      },
    ],
  }
}

function montar(idioma: 'es' | 'en' = 'es') {
  const cliente = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  })
  return render(
    <ConIdioma idioma={idioma}>
      <QueryClientProvider client={cliente}>
        <AppDeAntd>
          <MemoryRouter initialEntries={['/actualizaciones']}>
            <Routes>
              <Route path="/actualizaciones" element={<Actualizaciones />} />
            </Routes>
          </MemoryRouter>
        </AppDeAntd>
      </QueryClientProvider>
    </ConIdioma>,
  )
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  vi.mocked(vistaTemporizador).mockResolvedValue(vista())
  vi.mocked(vistaComprobacion).mockResolvedValue(comprobacion())
  const trabajoComprobacion = {
    id: 'job-2',
    kind: 'update-check',
    actor: 'sin-sesion',
    target_type: 'auto-update',
    target_id: 'check',
    card_ids: ['label:web'],
    state: 'queued' as const,
    elements: [],
    output: [],
    output_truncated: false,
    created_at_ms: 1800000000000,
  }
  vi.mocked(planUpdateGlobal).mockResolvedValue({
    mode: 'selected',
    target_type: 'auto-update',
    target_id: 'selected',
    target_name: 'seleccionados',
    executable: true,
    requires_reauth: false,
    services: [
      {
        service_id: 'web.container',
        card_id: 'label:web',
        card_name: 'web',
        unit: 'web.service',
        source_kind: 'registry',
        source_id: 'registry:nginx',
        running: true,
        state: 'running',
        protected: false,
        previous_image_saved: true,
      },
    ],
    sources: [
      {
        id: 'registry:nginx',
        kind: 'registry',
        image: 'nginx',
        shared: true,
        shared_with: ['otra.container'],
        affected_cards: [
          { id: 'label:web', name: 'web' },
          { id: 'label:otra', name: 'otra' },
        ],
        affected_services: ['web.container', 'otra.container'],
      },
    ],
    excluded: [
      {
        service_id: 'podpot.container',
        card_id: 'label:podpot',
        card_name: 'podpot',
        code: 'self_not_dragged',
        message: 'la propia no entra arrastrada por un todo',
      },
    ],
    blockers: [],
    warnings: [],
  })
  vi.mocked(ejecutarUpdateGlobal).mockResolvedValue({
    id: 'job-3',
    kind: 'update',
    actor: 'sin-sesion',
    target_type: 'auto-update',
    target_id: 'selected',
    card_ids: ['label:web'],
    state: 'queued',
    elements: [],
    output: [],
    output_truncated: false,
    created_at_ms: 1800000000000,
  })
  vi.mocked(comprobarActualizaciones).mockResolvedValue(trabajoComprobacion)
  vi.mocked(comprobarVersionPodpot).mockResolvedValue({
    current_version: '0.3.1',
    status: 'available',
    message:
      'hay versión nueva de podpot: 0.4.0, y corres 0.3.1. Actualiza a mano con el procedimiento de la guía; el panel se cortará al reiniciar.',
    service_id: 'podpot.container',
    declared_image: 'ghcr.io/atareao/podpot:0.3.1',
    current_digest:
      'sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb',
    available_digest:
      'sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
    available_version: '0.4.0',
    checked_at_ms: 1800000000000,
  })
  vi.mocked(comprobacionEnSeco).mockResolvedValue(trabajoComprobacion)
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
  it('enseña estado, aviso real, políticas y en seco con botón', async () => {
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
      within(seco).getByText(/política efectiva registry o local/),
    ).toBeInTheDocument()
    expect(
      within(seco).getByRole('button', { name: 'Comprobación en seco' }),
    ).toBeInTheDocument()
  })

  it('la lista agrupa disponible, al día y no comprobable con salida', async () => {
    const usuario = userEvent.setup()
    montar()
    const zona = await screen.findByRole('region', { name: 'Comprobación' })
    expect(
      await within(zona).findByRole('heading', {
        name: 'Actualización disponible (1)',
      }),
    ).toBeInTheDocument()
    expect(
      within(zona).getByRole('heading', { name: 'Al día (1)' }),
    ).toBeInTheDocument()
    expect(
      within(zona).getByRole('heading', { name: 'No comprobable (1)' }),
    ).toBeInTheDocument()
    expect(
      within(zona).getByText(/hay digest nuevo en el registro/),
    ).toBeInTheDocument()
    expect(
      within(zona).getByText(/Salida: monta el archivo en el Quadlet/),
    ).toBeInTheDocument()
    expect(
      within(zona).getByRole('button', { name: 'Actualizar seleccionados' }),
    ).toBeDisabled()
    expect(
      within(zona).getByRole('button', {
        name: 'Actualizar todo lo disponible',
      }),
    ).toBeEnabled()
    expect(
      within(zona).getByText(/Comprobación periódica: daily a las 04:00/),
    ).toBeInTheDocument()
    expect(
      within(zona).getByText(/Omitidas por temporizador nativo: cron.container/),
    ).toBeInTheDocument()
    expect(
      within(zona).getAllByText(/imagen anterior guardada/).length,
    ).toBeGreaterThan(0)
    expect(
      within(zona).queryByRole('button', { name: /vuelta atrás/i }),
    ).not.toBeInTheDocument()
    await usuario.click(
      within(zona).getByRole('button', { name: 'Comprobar actualizaciones' }),
    )
    expect(comprobarActualizaciones).toHaveBeenCalledTimes(1)
    const seco = screen.getByRole('region', { name: 'Comprobación en seco' })
    await usuario.click(
      within(seco).getByRole('button', { name: 'Comprobación en seco' }),
    )
    expect(comprobacionEnSeco).toHaveBeenCalledTimes(1)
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
      missing_mount: 'Volume=%h:%h',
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
      screen.getByText(/Volume=%h:%h/),
    ).toBeInTheDocument()
    const horario = screen.getByRole('region', { name: 'Hora del temporizador' })
    expect(
      within(horario).getByRole('button', { name: 'Cambiar la hora' }),
    ).toBeDisabled()
  })

  it('selecciona entre tarjetas, confirma plan exacto y ejecuta', async () => {
    const usuario = userEvent.setup()
    montar()
    const zona = await screen.findByRole('region', { name: 'Comprobación' })
    const casilla = await within(zona).findByLabelText(
      'Seleccionar web.container',
    )
    await usuario.click(casilla)
    await usuario.click(
      within(zona).getByRole('button', { name: 'Actualizar seleccionados' }),
    )
    expect(planUpdateGlobal).toHaveBeenCalledWith('selected', ['web.container'])
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(
        'Plan exacto: 1 servicio y 1 fuente; antes de descargar se anota la imagen anterior de cada servicio y queda protegida en limpieza.',
      ),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText(/compartida por web, otra/),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText(/la propia no entra arrastrada/),
    ).toBeInTheDocument()
    await usuario.click(
      within(dialogo).getByRole('button', {
        name: 'Confirmar actualización',
      }),
    )
    expect(ejecutarUpdateGlobal).toHaveBeenCalled()
  })

  it('la versión de podpot solo se pregunta al pulsar y se distingue', async () => {
    const usuario = userEvent.setup()
    montar()
    const seccion = await screen.findByRole('region', {
      name: 'Versión de podpot',
    })
    expect(
      within(seccion).getByText(/Sin pulsar no se pregunta nada/),
    ).toBeInTheDocument()
    expect(comprobarVersionPodpot).not.toHaveBeenCalled()
    await usuario.click(
      within(seccion).getByRole('button', {
        name: 'Comprobar versión de podpot',
      }),
    )
    expect(
      await within(seccion).findByText('Versión nueva de podpot: 0.4.0'),
    ).toBeInTheDocument()
    expect(
      within(seccion).getByText(/Versión actual: 0.3.1/),
    ).toBeInTheDocument()
    expect(
      within(seccion).getByRole('link', {
        name: 'Procedimiento de actualización y vuelta atrás',
      }),
    ).toHaveAttribute(
      'href',
      'https://github.com/atareao/podpot/blob/development/docs/publicacion.md',
    )
    expect(
      within(seccion).queryByRole('button', { name: /Actualizar podpot/ }),
    ).not.toBeInTheDocument()
  })

  it('en inglés enseña temporizador, comprobación, plan y versión', async () => {
    const usuario = userEvent.setup()
    montar('en')
    expect(
      await screen.findByRole('heading', { level: 1, name: 'Updates' }),
    ).toBeInTheDocument()
    expect(
      screen.getByRole('link', { name: 'Back to Quadlets' }),
    ).toBeInTheDocument()
    const estado = await screen.findByRole('region', { name: 'Timer state' })
    expect(
      within(estado).getByText(
        'podman-auto-update.timer: inactive, disabled (dead).',
      ),
    ).toBeInTheDocument()
    expect(
      within(estado).getByRole('heading', { name: 'Native timer' }),
    ).toBeInTheDocument()
    await usuario.click(
      within(estado).getByRole('button', { name: 'Enable the timer' }),
    )
    const dialogoActivar = await screen.findByRole('dialog')
    expect(
      within(dialogoActivar).getByText('Enable the timer'),
    ).toBeInTheDocument()
    expect(
      within(dialogoActivar).getByText(
        'podman-auto-update.timer will be enabled and started with its calendar (*-*-* 00:00:00). Podman will update only the containers with an active policy and restart those whose image changes.',
      ),
    ).toBeInTheDocument()
    await usuario.click(
      within(dialogoActivar).getByRole('button', { name: 'Confirm' }),
    )
    expect(activarTemporizador).toHaveBeenCalledTimes(1)

    const zona = screen.getByRole('region', { name: 'Check' })
    expect(
      await within(zona).findByRole('heading', {
        name: 'Update available (1)',
      }),
    ).toBeInTheDocument()
    expect(
      within(zona).getByRole('heading', { name: 'Up to date (1)' }),
    ).toBeInTheDocument()
    expect(
      within(zona).getByRole('heading', { name: 'Not checkable (1)' }),
    ).toBeInTheDocument()
    expect(
      within(zona).getByText(
        /Last manual check on .*: 1 available, 1 up to date, 1 not checkable, 1 skipped because of the native timer\./,
      ),
    ).toBeInTheDocument()
    expect(
      within(zona).getByText(
        /Periodic check: daily at 04:00 \(Europe\/Madrid\); next /,
      ),
    ).toBeInTheDocument()
    await usuario.click(
      await within(zona).findByLabelText('Select web.container'),
    )
    await usuario.click(
      within(zona).getByRole('button', { name: 'Update selected' }),
    )
    // El diálogo de activar puede seguir en el DOM cerrándose:
    // el del plan es el que lleva el texto del plan exacto.
    const dialogoPlan = await waitFor(() => {
      const encontrado = screen
        .getAllByRole('dialog')
        .find((dialogo) =>
          within(dialogo).queryByText(/Exact plan: 1 service and 1 source/),
        )
      expect(encontrado).toBeDefined()
      return encontrado as HTMLElement
    })
    expect(within(dialogoPlan).getByText('Update selected')).toBeInTheDocument()
    expect(
      within(dialogoPlan).getByText(
        'Exact plan: 1 service and 1 source; before downloading, the previous image of each service is recorded and stays protected from cleanup.',
      ),
    ).toBeInTheDocument()
    expect(
      within(dialogoPlan).getByText(/shared by web, otra/),
    ).toBeInTheDocument()
    await usuario.click(
      within(dialogoPlan).getByRole('button', { name: 'Confirm update' }),
    )
    expect(ejecutarUpdateGlobal).toHaveBeenCalled()

    const version = screen.getByRole('region', { name: 'Podpot version' })
    await usuario.click(
      within(version).getByRole('button', { name: 'Check podpot version' }),
    )
    expect(
      await within(version).findByText('New podpot version: 0.4.0'),
    ).toBeInTheDocument()
    expect(
      within(version).getByText(
        'Current version: 0.3.1 · declared image: ghcr.io/atareao/podpot:0.3.1',
      ),
    ).toBeInTheDocument()
    expect(
      within(version).getByRole('link', {
        name: 'Update and rollback procedure',
      }),
    ).toHaveAttribute(
      'href',
      'https://github.com/atareao/podpot/blob/development/docs/publicacion.en.md',
    )
  })
})

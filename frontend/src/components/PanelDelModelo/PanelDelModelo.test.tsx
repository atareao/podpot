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
import type { InstantaneaDeConsumo } from '../../types/consumo'
import {
  listarCopias,
  moverServicio,
  planMoverServicio,
  planRenombrarTarjeta,
  renombrarTarjeta,
} from '../../api/editor'
import {
  ejecutarBuild,
  ejecutarDownTarjeta,
  ejecutarUpdate,
  planBuild,
  planDownTarjeta,
  planUpdate,
} from '../../api/modelo'
import {
  ejecutarVueltaAtras,
  planVueltaAtras,
} from '../../api/comprobacion'
import { ConIdioma } from '../../../tests/idioma'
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
  planMoverServicio: vi.fn(),
  moverServicio: vi.fn(),
  planRenombrarTarjeta: vi.fn(),
  renombrarTarjeta: vi.fn(),
  planBorrarEntidad: vi.fn(),
  borrarEntidad: vi.fn(),
  planBorrarTarjeta: vi.fn(),
  borrarTarjeta: vi.fn(),
}))

vi.mock('../../api/politica', () => ({
  planPolitica: vi.fn(),
  ejecutarPolitica: vi.fn(),
}))

vi.mock('../../api/comprobacion', () => ({
  planVueltaAtras: vi.fn(),
  ejecutarVueltaAtras: vi.fn(),
  planDescarteVueltaAtras: vi.fn(),
  ejecutarDescarteVueltaAtras: vi.fn(),
}))

vi.mock('../../api/modelo', () => ({
  planDownTarjeta: vi.fn(),
  ejecutarDownTarjeta: vi.fn(),
  planBuild: vi.fn(),
  ejecutarBuild: vi.fn(),
  planUpdate: vi.fn(),
  ejecutarUpdate: vi.fn(),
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

function montar(
  modelo: InstantaneaDelModelo = modeloCompleto(),
  conEtiqueta = false,
  consumo?: InstantaneaDeConsumo | null,
  idioma: 'es' | 'en' = 'es',
) {
  const onAccion = vi.fn()
  const onAccionTarjeta = vi.fn()
  const onEtiquetaTerminada = vi.fn()
  const onVerRegistrosTarjeta = vi.fn()
  const onDownTerminado = vi.fn()
  const onBuildTerminado = vi.fn()
  const onUpdateTerminado = vi.fn()
  // La ficha lista las copias previas con React Query: sin proveedor
  // la consulta no tiene cliente y la ficha no se puede abrir.
  const cliente = new QueryClient({
    defaultOptions: { queries: { retry: false, gcTime: 0, staleTime: 0 } },
  })
  const vista = render(
    <ConIdioma idioma={idioma}>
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
              onVerRegistrosTarjeta={onVerRegistrosTarjeta}
              onBorradoTerminado={vi.fn()}
              onDownTerminado={onDownTerminado}
              onBuildTerminado={onBuildTerminado}
              onUpdateTerminado={onUpdateTerminado}
              onPoliticaTerminada={vi.fn()}
              onEtiquetaTerminada={conEtiqueta ? onEtiquetaTerminada : undefined}
              onReautenticar={vi.fn()}
              enCurso={null}
              progresoPorUnidad={{}}
              consumo={consumo}
            />
          </MemoryRouter>
        </AppDeAntd>
      </QueryClientProvider>
    </ConIdioma>,
  )
  return { onAccion, onAccionTarjeta, onEtiquetaTerminada, onVerRegistrosTarjeta, onDownTerminado, onBuildTerminado, onUpdateTerminado, ...vista }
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

  it('la tarjeta mezclada se dice mezclada y la pendiente se marca', () => {
    const web = servicioDelModelo({
      id: 'web.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      auto_update_policy: {
        declared: 'registry',
        effective: 'none',
        pending: true,
        warnings: ['el temporizador de autoactualización está parado: la política no se aplicará sola; actívalo en Actualizaciones'],
      },
    })
    const db = servicioDelModelo({
      id: 'db.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
    })
    montar(modeloDelPanel({ services: [web, db] }))

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    expect(within(atareao).getByText('AutoUpdate: mezclada')).toBeInTheDocument()
    // La pendiente se marca dos veces, y ambas son queridas: en la
    // tarjeta agregada y en la fila del servicio pendiente.
    const webFila = within(atareao).getByRole('listitem', {
      name: 'Servicio web.container',
    })
    expect(
      within(webFila).getByText('Política pendiente de aplicar'),
    ).toBeInTheDocument()
    expect(
      within(atareao).getAllByText('Política pendiente de aplicar'),
    ).toHaveLength(2)
    expect(
      within(atareao).getByRole('button', { name: 'Política de la tarjeta atareao' }),
    ).toBeInTheDocument()
    expect(
      within(atareao).getByRole('button', { name: 'Política de web.container' }),
    ).toBeInTheDocument()
  })

  it('la marca de disponible vive en tarjeta y servicio', () => {
    const web = servicioDelModelo({
      id: 'web.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      update_available: true,
    })
    const db = servicioDelModelo({
      id: 'db.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      update_available: true,
    })
    montar(modeloDelPanel({ services: [web, db] }))

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    const webFila = within(atareao).getByRole('listitem', {
      name: 'Servicio web.container',
    })
    expect(
      within(webFila).getByText('Actualización disponible'),
    ).toBeInTheDocument()
    expect(
      within(atareao).getByText('Actualización disponible (2 servicios)'),
    ).toBeInTheDocument()
  })

  it('la marca revertida vive en tarjeta y servicio y la ficha ofrece descarte', async () => {
    const usuario = userEvent.setup()
    const web = servicioDelModelo({
      id: 'web.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      update_reverted: true,
      rollback: {
        status: 'reverted',
        message:
          'actualización revertida: la candidata queda bloqueada hasta que caduque el plazo o se descarte la vuelta atrás',
        candidate_digest: 'sha256:digest-nueva',
      },
      auto_update_policy: {
        declared: 'registry',
        effective: 'registry',
        pending: false,
        warnings: [],
      },
    })
    montar(modeloDelPanel({ services: [web] }))

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    const webFila = within(atareao).getByRole('listitem', {
      name: 'Servicio web.container',
    })
    expect(within(webFila).getByText('Actualización revertida')).toBeInTheDocument()
    expect(within(atareao).getAllByText('Actualización revertida')).toHaveLength(2)

    await usuario.click(
      within(atareao).getByRole('button', { name: 'Ficha del servicio web.container' }),
    )
    const ficha = await screen.findByRole('dialog')
    await within(ficha).findByText('Ficha de web.container')
    expect(
      within(ficha).getByText(/la candidata queda bloqueada/),
    ).toBeInTheDocument()
    expect(
      within(ficha).getByText(/no obedece el bloqueo de podpot/),
    ).toBeInTheDocument()
    expect(
      within(ficha).getByRole('button', { name: 'Volver atrás web.container' }),
    ).toBeDisabled()
    expect(
      within(ficha).getByRole('button', {
        name: 'Descartar la vuelta atrás de web.container',
      }),
    ).toBeEnabled()
  })

  it('la observación vive en tarjeta y servicio y la ficha dice hasta cuándo', async () => {
    const usuario = userEvent.setup()
    const web = servicioDelModelo({
      id: 'web.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      observation: {
        status: 'watching',
        message:
          'en observación tras actualizar: si la imagen nueva rompe el servicio dentro de la ventana, podpot volverá atrás solo',
        until_ms: 1_700_000_600_000,
        origin: 'podpot',
      },
    })
    montar(modeloDelPanel({ services: [web] }))

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    const webFila = within(atareao).getByRole('listitem', {
      name: 'Servicio web.container',
    })
    expect(within(webFila).getByText('En observación')).toBeInTheDocument()
    expect(within(atareao).getAllByText('En observación')).toHaveLength(2)

    await usuario.click(
      within(atareao).getByRole('button', { name: 'Ficha del servicio web.container' }),
    )
    const ficha = await screen.findByRole('dialog')
    await within(ficha).findByText('Ficha de web.container')
    expect(
      within(ficha).getByText('Observación tras actualizar'),
    ).toBeInTheDocument()
    expect(within(ficha).getByText(/En ventana hasta las/)).toBeInTheDocument()
  })

  it('la ficha dice la revertida automática con su señal', async () => {
    const usuario = userEvent.setup()
    const web = servicioDelModelo({
      id: 'web.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      update_reverted: true,
      observation: {
        status: 'reverted_auto',
        signal: 'restart_loop',
        message:
          'revertida automática por restart_loop: la imagen anterior volvió y la candidata queda bloqueada durante el plazo',
      },
    })
    montar(modeloDelPanel({ services: [web] }))
    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Ficha del servicio web.container' }),
    )
    const ficha = await screen.findByRole('dialog')
    await within(ficha).findByText('Ficha de web.container')
    expect(
      within(ficha).getByText(/Revertida automática por bucle de reinicios/),
    ).toBeInTheDocument()
  })

  it('el diálogo de vuelta atrás enseña el plan exacto y ejecuta la lista', async () => {
    const usuario = userEvent.setup()
    const web = servicioDelModelo({
      id: 'web.container',
      card_id: 'label:atareao',
      card_name: 'atareao',
      rollback: {
        status: 'available',
        message: 'la imagen anterior sigue en disco y protegida en limpieza',
        candidate_digest: 'sha256:digest-nueva',
      },
    })
    vi.mocked(planVueltaAtras).mockResolvedValue({
      target_type: 'entity',
      target_id: 'web.container',
      target_name: 'web',
      mode: 'rollback',
      reference: 'nginx',
      previous_image_id: 'sha256:vieja',
      candidate_digest: 'sha256:digest-nueva',
      services: [
        {
          service_id: 'web.container',
          service_name: 'web',
          card_id: 'label:atareao',
          card_name: 'atareao',
          unit: 'web.service',
          running: true,
          protected: false,
          state: 'running',
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
      requires_reauth: true,
    })
    vi.mocked(ejecutarVueltaAtras).mockResolvedValue({
      id: 'job-1',
      kind: 'rollback',
      actor: 'sin-sesion',
      target_type: 'entity',
      target_id: 'web.container',
      card_ids: ['label:atareao'],
      state: 'queued',
      elements: [],
      output: [],
      output_truncated: false,
      created_at_ms: 1,
    })
    montar(modeloDelPanel({ services: [web] }))

    await usuario.click(
      screen.getByRole('button', { name: 'Ficha del servicio web.container' }),
    )
    const ficha = await screen.findByRole('dialog')
    await within(ficha).findByText('Ficha de web.container')
    await usuario.click(
      within(ficha).getByRole('button', { name: 'Volver atrás web.container' }),
    )
    // El título del Modal de Ant Design no es el nombre accesible
    // del diálogo —patrón de la casa: diálogo sin nombre y título
    // por texto— y la ficha sigue abierta debajo, así que el
    // diálogo se elige por el título exacto que contiene.
    await screen.findByText('Vuelta atrás de web')
    const dialogo = screen
      .getAllByRole('dialog')
      .find(
        (candidato) =>
          within(candidato).queryByText('Vuelta atrás de web') !== null,
      )
    if (dialogo === undefined) {
      throw new Error('el diálogo de vuelta atrás no contiene su título')
    }
    expect(dialogo).not.toBe(ficha)
    await within(dialogo).findByText(/Referencia que se reetiqueta: nginx/)
    expect(
      within(dialogo).getByText(/se reinicia con la imagen anterior/),
    ).toBeInTheDocument()
    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Sí, volver atrás' }),
    )
    expect(ejecutarVueltaAtras).toHaveBeenCalledTimes(1)
  })

  it('el botón de logs de la tarjeta abre su visor', async () => {
    const usuario = userEvent.setup()
    const { onVerRegistrosTarjeta } = montar()
    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Logs de la tarjeta atareao' }),
    )
    expect(onVerRegistrosTarjeta).toHaveBeenCalledTimes(1)
    expect(onVerRegistrosTarjeta.mock.calls[0]![0].id).toBe('label:atareao')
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

  it('terminal activa en marcha y desactivada con motivo en fallido y parado', () => {
    montar()

    const web = screen.getByRole('listitem', { name: 'Servicio web.container' })
    expect(
      within(web).getByRole('button', { name: 'Terminal web.container' }),
    ).toBeEnabled()

    const db = screen.getByRole('listitem', { name: 'Servicio db.container' })
    expect(
      within(db).getByRole('button', { name: 'Terminal db.container' }),
    ).toBeDisabled()
    expect(
      within(db).getByText('Terminal no disponible: el servicio está fallido'),
    ).toBeInTheDocument()

    const solo = screen.getByRole('listitem', { name: 'Servicio solo.container' })
    expect(
      within(solo).getByRole('button', { name: 'Terminal solo.container' }),
    ).toBeDisabled()
    expect(
      within(solo).getByText('Terminal no disponible: el servicio está parado'),
    ).toBeInTheDocument()

    const ajeno = screen.getByRole('listitem', { name: 'Externo ajeno' })
    expect(
      within(ajeno).queryByRole('button', { name: /Terminal/ }),
    ).not.toBeInTheDocument()
  })

  it('la ficha del servicio también ofrece terminal', async () => {
    const usuario = userEvent.setup()
    montar()

    await usuario.click(
      screen.getByRole('button', { name: 'Ficha del servicio web.container' }),
    )
    const ficha = await screen.findByRole('dialog')
    await within(ficha).findByText('Ficha de web.container')
    expect(
      within(ficha).getByRole('button', { name: 'Terminal web.container' }),
    ).toBeEnabled()
  })

  it('la terminal de la propia está bloqueada con su motivo', () => {
    const propia = servicioDelModelo({
      id: 'podpot.container',
      protected: true,
      state: 'running',
    })
    montar(modeloDelPanel({ services: [propia] }))

    const servicio = screen.getByRole('listitem', {
      name: 'Servicio podpot.container',
    })
    expect(
      within(servicio).getByRole('button', { name: 'Terminal podpot.container' }),
    ).toBeDisabled()
    expect(
      within(servicio).getByText(
        'Terminal bloqueada: esa shell correría junto al socket, el bus y los secretos',
      ),
    ).toBeInTheDocument()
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

  it('la tarjeta se borra desde su lista y la propia protegida no', () => {
    montar()
    expect(
      screen.getByRole('button', { name: 'Borrar la tarjeta atareao' }),
    ).toBeEnabled()
    expect(
      screen.getByRole('button', { name: 'Borrar la tarjeta solo' }),
    ).toBeEnabled()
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
      <ConIdioma>
        <AppDeAntd>
          <MemoryRouter>
          <PanelDelModelo
            modelo={undefined}
            cargando
            onAccion={vi.fn()}
            onAccionTarjeta={vi.fn()}
            onEditar={vi.fn()}
            onVerRegistros={vi.fn()}
            onBorradoTerminado={vi.fn()}
            enCurso={null}
            progresoPorUnidad={{}}
          />
          </MemoryRouter>
        </AppDeAntd>
      </ConIdioma>,
    )
    expect(screen.getByLabelText('Cargando quadlets')).toBeInTheDocument()

    rerender(
      <ConIdioma>
        <AppDeAntd>
          <MemoryRouter>
          <PanelDelModelo
            modelo={modeloDelPanel()}
            cargando={false}
            onAccion={vi.fn()}
            onAccionTarjeta={vi.fn()}
            onEditar={vi.fn()}
            onVerRegistros={vi.fn()}
            onBorradoTerminado={vi.fn()}
            enCurso={null}
            progresoPorUnidad={{}}
          />
          </MemoryRouter>
        </AppDeAntd>
      </ConIdioma>,
    )
    expect(screen.getByText('No hay quadlets')).toBeInTheDocument()
  })

  const HUELLA_PLAN = { size: 42, modified_at: 1, digest: 'abc' }
  const GENERADOR_OK = { available: true, searched_paths: [], source: 'detected' }

  it('mover enseña el plan exacto y la unión antes de confirmar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planMoverServicio).mockResolvedValue({
      destination_card: 'atareao',
      destination_exists: true,
      destination_services: ['web.container', 'db.container'],
      files: [{ file_name: 'solo.container', fingerprint: HUELLA_PLAN }],
      unchanged: false,
      generator: GENERADOR_OK,
    })
    vi.mocked(moverServicio).mockResolvedValue({
      destination_card: 'atareao',
      destination_existed: true,
      files: [{ file_name: 'solo.container', fingerprint: HUELLA_PLAN, backup_id: 'copia-1' }],
      reloaded: true,
      unchanged: false,
    })
    const { onEtiquetaTerminada } = montar(modeloCompleto(), true)

    const solo = screen.getByRole('listitem', { name: 'Tarjeta solo' })
    await usuario.click(
      within(solo).getByRole('button', { name: 'Mover solo.container de tarjeta' }),
    )
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Mover «solo.container» de tarjeta'),
    ).toBeInTheDocument()
    // Sin plan a la vista no se confirma nada.
    expect(within(dialogo).getByRole('button', { name: 'Sí, mover' })).toBeDisabled()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Ver el plan exacto' }),
    )
    expect(planMoverServicio).toHaveBeenCalledWith('solo.container', 'atareao')
    expect(
      await within(dialogo).findByText(
        'La tarjeta destino ya existe con estos servicios: web.container, db.container. Los servicios se unen a ella.',
      ),
    ).toBeInTheDocument()
    const archivos = within(dialogo).getByRole('list', { name: 'Archivos que se tocan' })
    expect(within(archivos).getByText('solo.container')).toBeInTheDocument()
    expect(moverServicio).not.toHaveBeenCalled()

    await usuario.click(within(dialogo).getByRole('button', { name: 'Sí, mover' }))
    expect(moverServicio).toHaveBeenCalledWith(
      'solo.container',
      'atareao',
      expect.objectContaining({ destination_exists: true }),
    )
    expect(onEtiquetaTerminada).toHaveBeenCalledWith(
      expect.objectContaining({ destination_card: 'atareao', reloaded: true }),
    )
  })

  it('renombrar lista todos los archivos y el nombre inválido no pide plan', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planRenombrarTarjeta).mockResolvedValue({
      source_card: 'atareao',
      destination_card: 'nueva',
      destination_exists: false,
      destination_services: [],
      files: [
        { file_name: 'web.container', fingerprint: HUELLA_PLAN },
        { file_name: 'db.container', fingerprint: HUELLA_PLAN },
      ],
      unchanged: false,
      generator: GENERADOR_OK,
    })
    vi.mocked(renombrarTarjeta).mockResolvedValue({
      source_card: 'atareao',
      destination_card: 'nueva',
      destination_existed: false,
      files: [
        { file_name: 'web.container', fingerprint: HUELLA_PLAN, backup_id: 'copia-1' },
        { file_name: 'db.container', fingerprint: HUELLA_PLAN, backup_id: 'copia-2' },
      ],
      reloaded: true,
      unchanged: false,
    })
    const { onEtiquetaTerminada } = montar(modeloCompleto(), true)

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Renombrar la tarjeta atareao' }),
    )
    const dialogo = await screen.findByRole('dialog')
    const nombre = within(dialogo).getByLabelText('Nombre nuevo de la tarjeta')
    await usuario.type(nombre, 'con espacios')
    expect(
      within(dialogo).getByText(
        'El nombre de tarjeta no es válido: empieza por letra o dígito y sigue con letras, dígitos, guión, guión bajo o punto, hasta 200 caracteres.',
      ),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('button', { name: 'Ver el plan exacto' }),
    ).toBeDisabled()
    expect(planRenombrarTarjeta).not.toHaveBeenCalled()

    await usuario.clear(nombre)
    await usuario.type(nombre, 'nueva')
    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Ver el plan exacto' }),
    )
    expect(planRenombrarTarjeta).toHaveBeenCalledWith('label:atareao', 'nueva')
    const archivos = await within(dialogo).findByRole('list', {
      name: 'Archivos que se tocan',
    })
    expect(within(archivos).getByText('web.container')).toBeInTheDocument()
    expect(within(archivos).getByText('db.container')).toBeInTheDocument()

    await usuario.click(within(dialogo).getByRole('button', { name: 'Sí, renombrar' }))
    expect(renombrarTarjeta).toHaveBeenCalledWith(
      'label:atareao',
      'nueva',
      expect.objectContaining({ destination_exists: false }),
    )
    expect(onEtiquetaTerminada).toHaveBeenCalledWith(
      expect.objectContaining({ destination_card: 'nueva' }),
    )
  })

  it('sacar a tarjeta propia se dice como tal y quita la etiqueta', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planMoverServicio).mockResolvedValue({
      source_card: 'atareao',
      destination_exists: false,
      destination_services: [],
      files: [{ file_name: 'web.container', fingerprint: HUELLA_PLAN }],
      unchanged: false,
      generator: GENERADOR_OK,
    })
    vi.mocked(moverServicio).mockResolvedValue({
      source_card: 'atareao',
      destination_existed: false,
      files: [{ file_name: 'web.container', fingerprint: HUELLA_PLAN, backup_id: 'copia-1' }],
      reloaded: true,
      unchanged: false,
    })
    montar(modeloCompleto(), true)

    const web = screen.getByRole('listitem', { name: 'Servicio web.container' })
    await usuario.click(
      within(web).getByRole('button', { name: 'Mover web.container de tarjeta' }),
    )
    const dialogo = await screen.findByRole('dialog')
    await usuario.click(
      within(dialogo).getByRole('radio', { name: 'Tarjeta propia sin etiqueta' }),
    )
    expect(
      within(dialogo).getByText(
        'Se quita la etiqueta y el servicio quedará en tarjeta propia.',
      ),
    ).toBeInTheDocument()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Ver el plan exacto' }),
    )
    expect(planMoverServicio).toHaveBeenCalledWith('web.container', null)
    expect(
      await within(dialogo).findByText(
        'De la tarjeta atareao a tarjeta propia, quitando la etiqueta.',
      ),
    ).toBeInTheDocument()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Sí, sacar a tarjeta propia' }),
    )
    expect(moverServicio).toHaveBeenCalledWith(
      'web.container',
      null,
      expect.objectContaining({ destination_exists: false }),
    )
  })

  it('la tarjeta propia de podpot no ofrece mover ni renombrar', () => {
    const modelo = modeloDelPanel({
      services: [
        servicioDelModelo({
          id: 'podpot.container',
          card_id: 'label:podpot',
          card_name: 'podpot',
          protected: true,
        }),
        servicioDelModelo({
          id: 'web.container',
          card_id: 'label:atareao',
          card_name: 'atareao',
        }),
      ],
    })
    montar(modelo, true)

    expect(
      screen.queryByRole('button', { name: 'Mover podpot.container de tarjeta' }),
    ).not.toBeInTheDocument()
    expect(
      screen.queryByRole('button', { name: 'Renombrar la tarjeta podpot' }),
    ).not.toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Mover web.container de tarjeta' }),
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Renombrar la tarjeta atareao' }),
    ).toBeInTheDocument()
  })
  it('Down confirma con la lista exacta y ejecuta el plan enseñado', async () => {
    const usuario = userEvent.setup()
    const plan = {
      target_type: 'card',
      target_id: 'label:atareao',
      target_name: 'atareao',
      services: [
        { service_id: 'web.container', unit: 'web.service', running: true },
        { service_id: 'db.container', unit: 'db.service', running: false },
      ],
      networks_to_remove: [
        {
          id: 'app.network',
          unit: 'app-network.service',
          name: 'systemd-app',
          present: true,
          by_name: false,
        },
      ],
      networks_preserved: [
        {
          id: 'comun.network',
          name: 'systemd-comun',
          shared_with: ['otra'],
          by_name: false,
          code: 'shared_network',
          message: 'comun.network se comparte con otra: se respeta',
        },
      ],
      preserved: [
        { id: 'datos.volume', kind: 'volume', shared: true, shared_with: ['atareao'] },
      ],
      preserved_files: ['web.container', 'db.container', 'app.network'],
      blockers: [],
      executable: true,
    }
    vi.mocked(planDownTarjeta).mockResolvedValue(plan)
    const trabajo = {
      id: 'job-9',
      kind: 'down',
      actor: 'sin-sesion',
      target_type: 'card',
      target_id: 'label:atareao',
      card_ids: ['label:atareao'],
      state: 'running' as const,
      elements: [],
      output: [],
      output_truncated: false,
      created_at_ms: 1,
    }
    vi.mocked(ejecutarDownTarjeta).mockResolvedValue(trabajo)
    const { onDownTerminado } = montar()

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Down de la tarjeta atareao' }),
    )

    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Down de la tarjeta atareao'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('list', { name: 'Servicios que se paran' }),
    ).toHaveTextContent('web.container (web.service)')
    expect(
      within(dialogo).getByRole('list', { name: 'Servicios ya parados' }),
    ).toHaveTextContent('db.container')
    expect(
      within(dialogo).getByRole('list', { name: 'Redes que se retiran' }),
    ).toHaveTextContent('app.network (systemd-app)')
    expect(
      within(dialogo).getByRole('list', { name: 'Redes que se respetan' }),
    ).toHaveTextContent('comun.network se comparte con otra: se respeta')
    expect(
      within(dialogo).getByText(/vuelve sola al arrancar la tarjeta/),
    ).toBeInTheDocument()
    expect(planDownTarjeta).toHaveBeenCalledWith('label:atareao')
    expect(ejecutarDownTarjeta).not.toHaveBeenCalled()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Sí, hacer Down' }),
    )
    expect(ejecutarDownTarjeta).toHaveBeenCalledWith('label:atareao', plan)
    expect(onDownTerminado).toHaveBeenCalledWith(trabajo, 'atareao')
  })

  it('la tarjeta propia no ofrece Down ejecutable y el motivo se lee en el botón', () => {
    const modelo = modeloDelPanel({
      services: [
        servicioDelModelo({ id: 'podpot.container', protected: true }),
      ],
    })
    montar(modelo)

    const boton = screen.getByRole('button', {
      name: 'Down de la tarjeta podpot: no disponible, es la tarjeta de podpot',
    })
    expect(boton).toBeDisabled()
  })

  it('sin .build referenciado, Build nace desactivado con el motivo', () => {
    montar()

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    const boton = within(atareao).getByRole('button', {
      name: 'Build de la tarjeta atareao: no disponible, no referencia ningún .build',
    })
    expect(boton).toBeDisabled()
    expect(
      within(atareao).getByText('Sin .build referenciado'),
    ).toBeInTheDocument()
  })

  it('Build confirma con aviso de compartido y ejecuta el plan enseñado', async () => {
    const usuario = userEvent.setup()
    const plan = {
      target_type: 'card',
      target_id: 'label:atareao',
      target_name: 'atareao',
      builds: [
        {
          id: 'app.build',
          unit: 'app-build.service',
          image: 'localhost/app:latest',
          shared: true,
          shared_with: ['otra'],
          affected_cards: [
            { id: 'label:atareao', name: 'atareao' },
            { id: 'label:otra', name: 'otra' },
          ],
          affected_services: ['web.container'],
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
    }
    vi.mocked(planBuild).mockResolvedValue(plan)
    const trabajo = {
      id: 'job-10',
      kind: 'build',
      actor: 'sin-sesion',
      target_type: 'card',
      target_id: 'label:atareao',
      card_ids: ['label:atareao', 'label:otra'],
      state: 'running' as const,
      elements: [],
      output: [],
      output_truncated: false,
      created_at_ms: 1,
    }
    vi.mocked(ejecutarBuild).mockResolvedValue(trabajo)
    const modelo = modeloDelPanel({
      services: [
        servicioDelModelo({
          id: 'web.container',
          card_id: 'label:atareao',
          card_name: 'atareao',
          image: 'app.build',
          references: [
            {
              key: 'Image',
              value: 'app.build',
              kind: 'resource',
              resolution: 'file',
              target_id: 'app.build',
              by_name: false,
              editable: false,
            },
          ],
        }),
      ],
      resources: [
        recursoDelModelo({
          id: 'app.build',
          kind: 'build',
          name: 'app',
          shared: true,
          shared_with: ['atareao', 'otra'],
          used_by: [
            {
              service_id: 'web.container',
              card_id: 'label:atareao',
              card_name: 'atareao',
            },
          ],
        }),
      ],
    })
    const { onBuildTerminado } = montar(modelo)

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Build de la tarjeta atareao' }),
    )

    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Build de la tarjeta atareao'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('list', { name: 'Builds que se construyen' }),
    ).toHaveTextContent('app.build (app-build.service)')
    expect(
      within(dialogo).getByRole('list', { name: 'Builds que se construyen' }),
    ).toHaveTextContent('compartido con otra')
    expect(
      within(dialogo).getByText(/Construir no reinicia ningún contenedor/),
    ).toBeInTheDocument()
    expect(planBuild).toHaveBeenCalledWith('tarjeta', 'label:atareao')
    expect(ejecutarBuild).not.toHaveBeenCalled()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Sí, construir' }),
    )
    expect(ejecutarBuild).toHaveBeenCalledWith('tarjeta', 'label:atareao', plan)
    expect(onBuildTerminado).toHaveBeenCalledWith(trabajo, 'atareao')
  })

  it('la ficha del .build construye por la misma vía', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planBuild).mockResolvedValue({
      target_type: 'entity',
      target_id: 'app.build',
      target_name: 'app',
      builds: [
        {
          id: 'app.build',
          unit: 'app-build.service',
          shared: false,
          shared_with: [],
          affected_cards: [{ id: 'label:atareao', name: 'atareao' }],
          affected_services: ['web.container'],
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
    })
    montar()

    const recurso = screen.getByRole('listitem', { name: 'Recurso app.build' })
    await usuario.click(
      within(recurso).getByRole('button', { name: 'Construir app.build' }),
    )

    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Construir app.build'),
    ).toBeInTheDocument()
    expect(planBuild).toHaveBeenCalledWith('entidad', 'app.build')
  })
  it('Update confirma con lista exacta, compartido y bloqueo por servicio', async () => {
    const usuario = userEvent.setup()
    const plan = {
      target_type: 'card',
      target_id: 'label:atareao',
      target_name: 'atareao',
      services: [
        {
          service_id: 'web.container',
          unit: 'web.service',
          image: 'nginx',
          source_kind: 'registry',
          source_id: 'registry:docker.io/library/nginx:latest',
          source_image: 'nginx',
          running: true,
          state: 'running',
        },
        {
          service_id: 'db.container',
          unit: 'db.service',
          image: 'privada.example.com/app:latest',
          source_kind: 'registry',
          source_id: 'registry:privada.example.com/app:latest',
          source_image: 'privada.example.com/app:latest',
          running: false,
          state: 'stopped',
          blocker: {
            code: 'auth_file_not_inherited',
            message:
              'db.container declara AuthFile= y el pull no hereda esa credencial: declara un .image',
            file_name: 'db.container',
          },
        },
      ],
      sources: [
        {
          id: 'registry:docker.io/library/nginx:latest',
          kind: 'registry',
          image: 'nginx',
          shared: true,
          shared_with: ['otra'],
          affected_cards: [
            { id: 'label:atareao', name: 'atareao' },
            { id: 'label:otra', name: 'otra' },
          ],
          affected_services: ['web.container'],
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
      requires_reauth: false,
    }
    vi.mocked(planUpdate).mockResolvedValue(plan)
    const trabajo = {
      id: 'job-11',
      kind: 'update',
      actor: 'sin-sesion',
      target_type: 'card',
      target_id: 'label:atareao',
      card_ids: ['label:atareao', 'label:otra'],
      state: 'running' as const,
      elements: [],
      output: [],
      output_truncated: false,
      created_at_ms: 1,
    }
    vi.mocked(ejecutarUpdate).mockResolvedValue(trabajo)
    const { onUpdateTerminado } = montar()

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Update de la tarjeta atareao' }),
    )

    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Update de la tarjeta atareao'),
    ).toBeInTheDocument()
    const servicios = within(dialogo).getByRole('list', {
      name: 'Servicios del plan de Update',
    })
    expect(servicios).toHaveTextContent('web.container (web.service)')
    expect(servicios).toHaveTextContent('en marcha: se reinicia solo si la imagen cambió')
    expect(servicios).toHaveTextContent('parado: se queda parado')
    expect(servicios).toHaveTextContent('declara un .image')
    expect(
      within(dialogo).getByRole('list', { name: 'Fuentes del plan de Update' }),
    ).toHaveTextContent('compartido con otra')
    expect(
      within(dialogo).getByText(/solo lo que corría y cambió de digest/),
    ).toBeInTheDocument()
    expect(planUpdate).toHaveBeenCalledWith('tarjeta', 'label:atareao')
    expect(ejecutarUpdate).not.toHaveBeenCalled()

    await usuario.click(
      within(dialogo).getByRole('button', { name: 'Sí, actualizar' }),
    )
    expect(ejecutarUpdate).toHaveBeenCalledWith('tarjeta', 'label:atareao', plan)
    expect(onUpdateTerminado).toHaveBeenCalledWith(trabajo, 'atareao')
  })

  it('con bloqueos del plan entero, Update no se ofrece ejecutar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planUpdate).mockResolvedValue({
      target_type: 'card',
      target_id: 'label:atareao',
      target_name: 'atareao',
      services: [],
      sources: [],
      warnings: [],
      blockers: [
        {
          code: 'broken_reference',
          message: 'web.container referencia missing.image y no existe',
          file_name: 'web.container',
        },
      ],
      executable: false,
      requires_reauth: false,
    })
    montar()

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Update de la tarjeta atareao' }),
    )

    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('web.container referencia missing.image y no existe'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('button', { name: 'Sí, actualizar' }),
    ).toBeDisabled()
    expect(ejecutarUpdate).not.toHaveBeenCalled()
  })

  it('la ficha del .image descarga por la misma vía sin reiniciar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(planUpdate).mockResolvedValue({
      target_type: 'entity',
      target_id: 'app.image',
      target_name: 'app',
      services: [
        {
          service_id: 'web.container',
          unit: 'web.service',
          image: 'app.image',
          source_kind: 'image',
          source_id: 'app.image',
          source_image: 'docker.io/library/app:latest',
          running: true,
          state: 'running',
        },
      ],
      sources: [
        {
          id: 'app.image',
          kind: 'image',
          image: 'docker.io/library/app:latest',
          unit: 'app-image.service',
          shared: false,
          shared_with: [],
          affected_cards: [{ id: 'label:atareao', name: 'atareao' }],
          affected_services: ['web.container'],
        },
      ],
      warnings: [],
      blockers: [],
      executable: true,
      requires_reauth: false,
    })
    montar()

    const recurso = screen.getByRole('listitem', { name: 'Recurso app.image' })
    await usuario.click(
      within(recurso).getByRole('button', { name: 'Descargar app.image' }),
    )

    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Descargar app.image'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText(/Descargar no reinicia ningún servicio/),
    ).toBeInTheDocument()
    expect(planUpdate).toHaveBeenCalledWith('entidad', 'app.image')
  })
})

describe('consumo en el panel', () => {
  function consumoDelPanel(): InstantaneaDeConsumo {
    return {
      generated_at_ms: 2000,
      status: 'ok',
      interval_ms: 2000,
      window_samples: 60,
      cards: [
        {
          id: 'label:atareao',
          name: 'atareao',
          cpu_percent: 12.3,
          memory_bytes: 26 * 1024 * 1024,
          services_running: 2,
          services_with_sample: 1,
          services_with_cpu: 1,
          partial: true,
          history: [
            { timestamp_ms: 0, cpu_percent: 10, memory_bytes: 20 * 1024 * 1024, partial: true },
            { timestamp_ms: 2000, cpu_percent: 12.3, memory_bytes: 26 * 1024 * 1024, partial: true },
          ],
        },
        {
          id: 'own:solo.container',
          name: 'solo',
          services_running: 0,
          services_with_sample: 0,
          services_with_cpu: 0,
          partial: false,
          history: [{ timestamp_ms: 2000, partial: false }],
        },
      ],
      services: [
        {
          id: 'web.container',
          card_id: 'label:atareao',
          state: 'valid',
          cpu_percent: 12.3,
          memory_bytes: 26 * 1024 * 1024,
          history: [
            { timestamp_ms: 0, cpu_percent: 10, memory_bytes: 20 * 1024 * 1024 },
            { timestamp_ms: 2000, cpu_percent: 12.3, memory_bytes: 26 * 1024 * 1024 },
          ],
        },
        {
          id: 'db.container',
          card_id: 'label:atareao',
          state: 'absent',
          reason: 'contenedor en estado exited: sin muestra, no cero',
          history: [{ timestamp_ms: 2000 }],
        },
        {
          id: 'solo.container',
          card_id: 'own:solo.container',
          state: 'absent',
          reason: 'contenedor en estado exited: sin muestra, no cero',
          history: [{ timestamp_ms: 2000 }],
        },
      ],
      externals: [
        {
          id: 'container:ajeno',
          state: 'valid',
          cpu_percent: 3.5,
          memory_bytes: 8 * 1024 * 1024,
          history: [{ timestamp_ms: 2000, cpu_percent: 3.5, memory_bytes: 8 * 1024 * 1024 }],
        },
      ],
    }
  }

  it('tarjeta con agregado parcial y gráfica, servicio con cifras y parado con ausencia', () => {
    montar(modeloCompleto(), false, consumoDelPanel())

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    const consumoTarjeta = within(atareao).getByRole('group', {
      name: 'Consumo de la tarjeta atareao',
    })
    expect(within(consumoTarjeta).getByText('12,3 %')).toBeInTheDocument()
    expect(within(consumoTarjeta).getByText('26,0 MiB')).toBeInTheDocument()
    expect(
      within(consumoTarjeta).getByText(
        'Parcial: 1 de 2 servicios con muestra, 1 con CPU',
      ),
    ).toBeInTheDocument()
    expect(
      within(consumoTarjeta).getByRole('img', {
        name: /Consumo de la tarjeta atareao en los últimos 2 minutos/,
      }),
    ).toBeInTheDocument()

    const web = within(atareao).getByRole('listitem', {
      name: 'Servicio web.container',
    })
    const consumoWeb = within(web).getByRole('group', {
      name: 'Consumo de web.container',
    })
    expect(within(consumoWeb).getByText('12,3 %')).toBeInTheDocument()

    const db = within(atareao).getByRole('listitem', {
      name: 'Servicio db.container',
    })
    const consumoDb = within(db).getByRole('group', {
      name: 'Consumo de db.container',
    })
    expect(within(consumoDb).getAllByText('—')).toHaveLength(2)
    expect(
      within(consumoDb).getByText(
        'contenedor en estado exited: sin muestra, no cero',
      ),
    ).toBeInTheDocument()
  })

  it('la ficha del servicio enseña cifras y gráfica', async () => {
    const usuario = userEvent.setup()
    montar(modeloCompleto(), false, consumoDelPanel())

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    await usuario.click(
      within(atareao).getByRole('button', { name: 'Ficha del servicio web.container' }),
    )

    const dialogo = await screen.findByRole('dialog')
    const consumo = within(dialogo).getByRole('group', {
      name: 'Consumo de web.container',
    })
    expect(within(consumo).getByText('12,3 %')).toBeInTheDocument()
    expect(
      within(consumo).getByRole('img', {
        name: /Consumo de web.container en los últimos 2 minutos/,
      }),
    ).toBeInTheDocument()
  })

  it('el externo enseña su cifra sin acciones y la tarjeta parada su ausencia', () => {
    montar(modeloCompleto(), false, consumoDelPanel())

    const ajeno = screen.getByRole('listitem', { name: 'Externo ajeno' })
    const consumoAjeno = within(ajeno).getByRole('group', {
      name: 'Consumo de ajeno',
    })
    expect(within(consumoAjeno).getByText('3,5 %')).toBeInTheDocument()
    expect(within(consumoAjeno).getByText('8,0 MiB')).toBeInTheDocument()
    expect(within(ajeno).queryAllByRole('button')).toHaveLength(0)

    const solo = screen.getByRole('listitem', { name: 'Tarjeta solo' })
    const consumoSolo = within(solo).getByRole('group', {
      name: 'Consumo de la tarjeta solo',
    })
    expect(
      within(consumoSolo).getByText(
        'Sin consumo: ningún servicio en marcha.',
      ),
    ).toBeInTheDocument()
  })

  it('canal degradado avisa con el motivo y no enseña cifras', () => {
    montar(modeloCompleto(), false, {
      ...consumoDelPanel(),
      status: 'degraded',
      message: 'la capa de Podman no responde',
      cards: [],
      services: [],
      externals: [],
    })

    expect(screen.getByText('Consumo degradado')).toBeInTheDocument()
    expect(screen.getByText('la capa de Podman no responde')).toBeInTheDocument()
    expect(screen.queryByText('12,3 %')).not.toBeInTheDocument()
  })

  it('esperando la primera lectura lo dice sin cifras viejas', () => {
    montar(modeloCompleto(), false, null)

    const atareao = screen.getByRole('listitem', { name: 'Tarjeta atareao' })
    const consumoTarjeta = within(atareao).getByRole('group', {
      name: 'Consumo de la tarjeta atareao',
    })
    expect(
      within(consumoTarjeta).getByText(
        'Esperando la primera lectura de consumo…',
      ),
    ).toBeInTheDocument()
    expect(within(consumoTarjeta).queryByText('12,3 %')).not.toBeInTheDocument()
  })

  it('en inglés: tarjeta, servicio y ficha se leen en inglés', async () => {
    const usuario = userEvent.setup()
    montar(modeloCompleto(), false, undefined, 'en')

    const atareao = screen.getByRole('listitem', { name: 'Card atareao' })
    expect(
      within(atareao).getByRole('list', { name: 'Services on card atareao' }),
    ).toBeInTheDocument()
    expect(
      within(atareao).getByRole('button', {
        name: 'Start everything on card atareao',
      }),
    ).toHaveTextContent('Start all')
    const webFila = within(atareao).getByRole('listitem', {
      name: 'Service web.container',
    })
    expect(within(webFila).getByText('Running')).toBeInTheDocument()
    expect(within(webFila).getByText('Image')).toBeInTheDocument()

    await usuario.click(
      within(atareao).getByRole('button', {
        name: 'Details for card atareao',
      }),
    )
    const ficha = await screen.findByRole('dialog')
    expect(within(ficha).getByText('Card atareao')).toBeInTheDocument()
    expect(within(ficha).getByText('Services')).toBeInTheDocument()
    expect(
      within(ficha).getByRole('button', {
        name: 'Details for service web.container',
      }),
    ).toBeInTheDocument()
    expect(within(ficha).getByText('Close')).toBeInTheDocument()
  })
})

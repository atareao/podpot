import { act, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter, Route, Routes, useLocation } from 'react-router-dom'
import {
  modeloDelPanel,
  modeloDesdeUnidades,
  recursoDelModelo,
  servicioDelModelo,
  trabajoDeAccion,
  unidad,
} from '../../tests/fixtures'
import type { UnidadDePrueba } from '../../tests/fixtures'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { ErrorDeApi } from '../api/envelope'
import { accionDeEntidad, accionDeTarjeta, obtenerModelo } from '../api/modelo'
import {
  borrarEntidad,
  borrarTarjeta,
  listarCopias,
  planBorrarEntidad,
  planBorrarTarjeta,
} from '../api/editor'
import { irAReautenticar } from '../api/sesion'
import Unidades from './unidades'
import { ConIdioma } from '../../tests/idioma'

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

vi.mock('../api/acciones', () => ({
  obtenerUltimasAcciones: vi.fn().mockResolvedValue({
    source: 'memory',
    journal: { state: 'degraded', reason: 'sin journal en la prueba' },
    actions: [],
  }),
}))

vi.mock('../api/despliegue', () => ({
  obtenerDespliegue: vi.fn().mockResolvedValue({
    generator: {
      available: true,
      path: '/usr/lib/systemd/user-generators/podman-user-generator',
      searched_paths: [],
      source: 'detected',
      version: '5.4.2',
    },
    podman_version: '5.4.2',
    self_identity: {
      status: 'detected',
      source: 'detected',
      detected: [{ unit: 'podpot.service', quadlet: 'podpot.container' }],
      protected: [{ unit: 'podpot.service', quadlet: 'podpot.container' }],
      message: 'identidad propia detectada en la prueba',
    },
    selinux: { status: 'absent', message: 'sin SELinux en la prueba' },
  }),
}))

vi.mock('../api/quadlets', () => ({
  obtenerQuadlet: vi.fn(),
}))

// Las copias previas de la ficha hablan con la API del editor.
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

// El salto a reautenticarse es una navegación: se dobla para medir el
// retorno pedido sin salir de la página de prueba.
vi.mock('../api/sesion', () => ({
  irAReautenticar: vi.fn(),
}))

/**
 * Doble de la carga inicial: las pruebas escriben unidades y aquí se
 * convierten a la instantánea del modelo que la página consume ahora.
 */
const cargarUnidades = {
  mockResolvedValue(unidades: UnidadDePrueba[]) {
    vi.mocked(obtenerModelo).mockResolvedValue(modeloDesdeUnidades(unidades))
    return cargarUnidades
  },
  mockResolvedValueOnce(unidades: UnidadDePrueba[]) {
    vi.mocked(obtenerModelo).mockResolvedValueOnce(modeloDesdeUnidades(unidades))
    return cargarUnidades
  },
  mockRejectedValueOnce(error: unknown) {
    vi.mocked(obtenerModelo).mockRejectedValueOnce(error)
    return cargarUnidades
  },
}

/** El plan exacto de borrado que devuelve el servidor de mentira. */
function planDeBorrado(archivo: string, extra: Record<string, unknown> = {}) {
  return {
    target_type: 'service',
    target_id: archivo,
    target_name: archivo,
    files: [
      {
        file_name: archivo,
        fingerprint: { size: 10, modified_at: 1, digest: 'abc' },
      },
    ],
    units_to_stop: [],
    preserved: [],
    blockers: [],
    executable: true,
    ...extra,
  }
}

/** El resultado por capas de un borrado que salió entero. */
function resultadoDeBorrado(archivo: string, extra: Record<string, unknown> = {}) {
  return {
    target_type: 'service',
    target_id: archivo,
    target_name: archivo,
    outcome: 'ok',
    stopped: [],
    files: [{ file_name: archivo, status: 'deleted', backup_id: 'copia-1' }],
    reloaded: true,
    preserved: [],
    message:
      'contenedores parados, archivos borrados con copia previa y una recarga: volúmenes, redes e imágenes se conservan',
    ...extra,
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
        <ConIdioma>
          <MemoryRouter>
            <Routes>
            <Route path="/" element={<Unidades />} />
            <Route path="/editar/:archivo" element={<EditorFalso />} />
            </Routes>
          </MemoryRouter>
        </ConIdioma>
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

/** Editor de mentira: enseña a dónde navegó Editar. */
function EditorFalso() {
  const ubicacion = useLocation()
  return <p>{`Editor ${ubicacion.pathname}`}</p>
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  sessionStorage.clear()
  window.history.replaceState(null, '', '/')
  vi.mocked(listarCopias).mockResolvedValue([])
})

describe('pantalla de quadlets', () => {
  it('lista cada quadlet con su estado', async () => {
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', active_state: 'active', sub_state: 'running' }),
      unidad({ name: 'db.service', active_state: 'failed', sub_state: 'failed' }),
    ])

    montar()

    expect(await screen.findByText('web.service')).toBeInTheDocument()
    expect(screen.getByText('db.service')).toBeInTheDocument()
    // El resumen también dice «En ejecución»: el estado se comprueba dentro de
    // la tarjeta de la unidad, no en el panel de métricas.
    expect(
      within(screen.getByRole('listitem', { name: 'Servicio web.container' })).getByText(
        'En ejecución',
      ),
    ).toBeInTheDocument()
    expect(
      within(screen.getByRole('listitem', { name: 'Servicio db.container' })).getByText('Fallida'),
    ).toBeInTheDocument()
  })

  it('muestra un aviso cuando no hay quadlets', async () => {
    cargarUnidades.mockResolvedValue([])

    montar()

    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()
  })

  it('ante un error de carga lo explica y permite reintentar', async () => {
    const usuario = userEvent.setup()
    cargarUnidades
      .mockRejectedValueOnce(new ErrorDeApi(500, 'internal_error', 'no se pudo hablar con systemd'))
      .mockResolvedValueOnce([unidad({ name: 'web.service' })])

    montar()

    const aviso = await screen.findByText('No se pudieron cargar las quadlets')
    expect(screen.getByText('no se pudo hablar con systemd')).toBeInTheDocument()

    await usuario.click(
      within(aviso.closest('.ant-alert') as HTMLElement).getByRole('button', {
        name: 'Reintentar',
      }),
    )

    expect(await screen.findByText('web.service')).toBeInTheDocument()
  })

  it('arranca una quadlet, avisa del resultado y refresca el estado', async () => {
    const usuario = userEvent.setup()
    cargarUnidades
      .mockResolvedValueOnce([
        unidad({ name: 'web.service', active_state: 'inactive', sub_state: 'dead' }),
      ])
      .mockResolvedValueOnce([
        unidad({ name: 'web.service', active_state: 'active', sub_state: 'running' }),
      ])
    vi.mocked(accionDeEntidad).mockResolvedValue(
      trabajoDeAccion({
        kind: 'start',
        target_type: 'entity',
        target_id: 'web.container',
        card_ids: ['label:web'],
        state: 'completed',
        outcome: 'ok',
        elements: [
          { id: 'web.container', unit: 'web.service', status: 'ok', active_state: 'active' },
        ],
      }),
    )

    montar()

    expect(await screen.findByText('Parada')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Arrancar web.container' }))

    expect(await screen.findByText(/«web.container» arrancada/i)).toBeInTheDocument()
    expect(vi.mocked(accionDeEntidad)).toHaveBeenCalledWith('web.container', 'start')
    // El refresco vuelve a pedir la lista y termina mostrando el estado nuevo
    // en la tarjeta (el resumen de métricas repite la misma etiqueta).
    await waitFor(() =>
      expect(
        within(screen.getByRole('listitem', { name: 'Servicio web.container' })).getByText(
          'En ejecución',
        ),
      ).toBeInTheDocument(),
    )
    await waitFor(() => expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(2))
  })

  it('un error de acción avisa y mantiene el estado real de la unidad', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', active_state: 'inactive', sub_state: 'dead' }),
    ])
    vi.mocked(accionDeEntidad).mockRejectedValue(
      new ErrorDeApi(409, 'unit_conflict', 'la unidad está en transición'),
    )

    montar()

    expect(await screen.findByText('Parada')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Arrancar web.container' }))

    expect(await screen.findByText('la unidad está en transición')).toBeInTheDocument()
    // Sin refresco: la tabla sigue enseñando el estado real de la unidad.
    expect(screen.getByText('Parada')).toBeInTheDocument()
    expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(1)
  })

  it('la principal no lleva el formulario siempre visible y ofrece acceso a crear', async () => {
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service', tarjeta: 'atareao' })])

    montar()

    expect(await screen.findByText('web.service')).toBeInTheDocument()
    // Crear vive en su página: aquí solo el acceso y los atajos del panel.
    expect(screen.getByRole('link', { name: 'Crear quadlet' })).toHaveAttribute('href', '/crear')
    expect(
      screen.getByRole('link', { name: 'Crear servicio en la tarjeta atareao' }),
    ).toHaveAttribute('href', '/crear?camino=servicio&tarjeta=atareao')
    expect(screen.queryByLabelText('Nombre')).not.toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Crear' })).not.toBeInTheDocument()
  })

  it('al volver de crear avisa y precarga la búsqueda con el fichero creado', async () => {
    window.history.replaceState(null, '', '/?creada=web.container')
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', tarjeta: 'atareao' }),
      unidad({ name: 'db.service', tarjeta: 'atareao' }),
    ])

    montar()

    expect(
      await screen.findByText('Quadlet «web.container» creada. No se ha arrancado nada.'),
    ).toBeInTheDocument()
    // La búsqueda precargada enseña lo creado desde el modelo, sin inventar
    // estado: db queda fuera del filtro y la URL queda limpia.
    expect(screen.getByLabelText('Buscar en el panel')).toHaveValue('web.container')
    expect(
      screen.getByRole('listitem', { name: 'Servicio web.container' }),
    ).toBeInTheDocument()
    expect(
      screen.queryByRole('listitem', { name: 'Servicio db.container' }),
    ).not.toBeInTheDocument()
    expect(window.location.search).toBe('')
  })
})

describe('borrado por capas desde el panel', () => {
  it('borra usando el file_name publicado, con plan exacto confirmado', async () => {
    const usuario = userEvent.setup()
    cargarUnidades
      .mockResolvedValueOnce([
        unidad({
          name: 'web-volume.service',
          file_name: 'web-volume.container',
          unit_file_state: 'generated',
        }),
      ])
      .mockResolvedValueOnce([])
    vi.mocked(planBorrarEntidad).mockResolvedValue(
      planDeBorrado('web-volume.container', {
        units_to_stop: [
          { service_id: 'web-volume.container', unit: 'web-volume.service' },
        ],
        preserved: [
          { id: 'datos.volume', kind: 'volume', shared: true, shared_with: ['api'] },
        ],
      }) as never,
    )
    vi.mocked(borrarEntidad).mockResolvedValue(
      resultadoDeBorrado('web-volume.container') as never,
    )

    montar()

    await usuario.click(
      await screen.findByRole('button', { name: 'Borrar web-volume.container' }),
    )
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText('Borrar «web-volume.container»'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('list', { name: 'Archivos que se borran' }),
    ).toHaveTextContent('web-volume.container')
    expect(
      within(dialogo).getByRole('list', { name: 'Unidades que se paran' }),
    ).toHaveTextContent('web-volume.service')
    expect(
      within(dialogo).getByRole('list', { name: 'Recursos que se conservan' }),
    ).toHaveTextContent('datos.volume (compartido con api)')

    await usuario.click(within(dialogo).getByRole('button', { name: 'Sí, borrar' }))

    expect(
      await screen.findByText(
        '«web-volume.container»: contenedores parados, archivos borrados con copia previa y una recarga: volúmenes, redes e imágenes se conservan',
      ),
    ).toBeInTheDocument()
    expect(vi.mocked(planBorrarEntidad)).toHaveBeenCalledWith('web-volume.container')
    expect(vi.mocked(borrarEntidad)).toHaveBeenCalledWith(
      'web-volume.container',
      expect.objectContaining({ target_id: 'web-volume.container' }),
      false,
      '',
    )
    await waitFor(() => expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(2))
  })

  it('cancelar la confirmación no ejecuta ningún borrado', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(planBorrarEntidad).mockResolvedValue(planDeBorrado('web.container') as never)

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByRole('list', { name: 'Archivos que se borran' }),
    ).toHaveTextContent('web.container')
    await usuario.click(within(dialogo).getByRole('button', { name: 'Cancelar' }))

    expect(vi.mocked(borrarEntidad)).not.toHaveBeenCalled()
    expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(1)
  })

  it('un recurso referenciado enseña quién lo usa y no ofrece ejecutar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({
        services: [servicioDelModelo({ id: 'web.container' })],
        resources: [
          recursoDelModelo({
            id: 'datos.volume',
            used_by: [
              { service_id: 'web.container', card_id: 'own:web.container', card_name: 'web' },
            ],
          }),
        ],
      }),
    )
    vi.mocked(planBorrarEntidad).mockResolvedValue(
      planDeBorrado('datos.volume', {
        target_type: 'resource',
        executable: false,
        blockers: [
          {
            code: 'resource_in_use',
            message:
              'datos.volume está referenciado por web.container (web): quita la referencia editando y luego bórralo',
            file_name: 'datos.volume',
            used_by: [
              { entity_id: 'web.container', card_name: 'web', by_name: true },
            ],
          },
        ],
        real_object: {
          kind: 'volume',
          name: 'systemd-datos',
          present: true,
          requires_typed_name: true,
          ambiguous: false,
        },
      }) as never,
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar datos.volume' }))
    const dialogo = await screen.findByRole('dialog')
    expect(
      within(dialogo).getByText(
        'datos.volume está referenciado por web.container (web): quita la referencia editando y luego bórralo',
      ),
    ).toBeInTheDocument()
    expect(within(dialogo).getByText('Lo usan: web.container (web).')).toBeInTheDocument()
    expect(within(dialogo).getByRole('button', { name: 'Sí, borrar' })).toBeDisabled()
    expect(vi.mocked(borrarEntidad)).not.toHaveBeenCalled()
  })

  it('la casilla del volumen nace sin marcar y exige su nombre exacto', async () => {
    const usuario = userEvent.setup()
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({ resources: [recursoDelModelo({ id: 'datos.volume' })] }),
    )
    vi.mocked(planBorrarEntidad).mockResolvedValue(
      planDeBorrado('datos.volume', {
        target_type: 'resource',
        real_object: {
          kind: 'volume',
          name: 'systemd-datos',
          present: true,
          requires_typed_name: true,
          ambiguous: false,
        },
      }) as never,
    )
    vi.mocked(borrarEntidad).mockResolvedValue(
      resultadoDeBorrado('datos.volume', {
        target_type: 'resource',
        real_object: { kind: 'volume', name: 'systemd-datos', status: 'deleted' },
        message: 'archivo borrado con su copia previa y objeto real borrado',
      }) as never,
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar datos.volume' }))
    const dialogo = await screen.findByRole('dialog')
    const casilla = within(dialogo).getByRole('checkbox', {
      name: 'Borrar también el objeto real, con sus datos',
    })
    expect(casilla).not.toBeChecked()
    expect(
      within(dialogo).getByText(
        'Sin marcar, solo se borra el archivo y el objeto real se conserva.',
      ),
    ).toBeInTheDocument()

    await usuario.click(casilla)
    const confirmar = within(dialogo).getByRole('button', { name: 'Sí, borrar' })
    expect(confirmar).toBeDisabled()
    await usuario.type(
      within(dialogo).getByLabelText(
        'Escribe el nombre exacto del volumen: systemd-datos',
      ),
      'systemd-datos',
    )
    expect(confirmar).toBeEnabled()
    await usuario.click(confirmar)

    expect(
      await screen.findByText(
        '«datos.volume»: archivo borrado con su copia previa y objeto real borrado',
      ),
    ).toBeInTheDocument()
    expect(vi.mocked(borrarEntidad)).toHaveBeenCalledWith(
      'datos.volume',
      expect.objectContaining({ target_id: 'datos.volume' }),
      true,
      'systemd-datos',
    )
  })

  it('borrar la tarjeta entera conserva sus recursos', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', tarjeta: 'web', unit_file_state: 'generated' }),
    ])
    vi.mocked(planBorrarTarjeta).mockResolvedValue(
      planDeBorrado('web.container', {
        target_type: 'card',
        target_id: 'label:web',
        target_name: 'web',
        preserved: [
          { id: 'app.network', kind: 'network', shared: false, shared_with: [] },
        ],
      }) as never,
    )
    vi.mocked(borrarTarjeta).mockResolvedValue(
      resultadoDeBorrado('web.container', {
        target_type: 'card',
        target_id: 'label:web',
        target_name: 'web',
      }) as never,
    )

    montar()

    await usuario.click(
      await screen.findByRole('button', { name: 'Borrar la tarjeta web' }),
    )
    const dialogo = await screen.findByRole('dialog')
    expect(within(dialogo).getByText('Borrar la tarjeta web')).toBeInTheDocument()
    expect(
      within(dialogo).getByRole('list', { name: 'Recursos que se conservan' }),
    ).toHaveTextContent('app.network')
    await usuario.click(within(dialogo).getByRole('button', { name: 'Sí, borrar' }))

    expect(
      await screen.findByText(
        'Tarjeta web: contenedores parados, archivos borrados con copia previa y una recarga: volúmenes, redes e imágenes se conservan',
      ),
    ).toBeInTheDocument()
    expect(vi.mocked(planBorrarTarjeta)).toHaveBeenCalledWith('label:web')
    expect(vi.mocked(borrarTarjeta)).toHaveBeenCalledWith(
      'label:web',
      expect.objectContaining({ target_id: 'label:web' }),
    )
  })

  it('un error al ejecutar muestra el mensaje de la API y no refresca', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(planBorrarEntidad).mockResolvedValue(planDeBorrado('web.container') as never)
    vi.mocked(borrarEntidad).mockRejectedValue(
      new ErrorDeApi(409, 'delete_blocked', 'el objetivo cambió desde el plan'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))
    const dialogo = await screen.findByRole('dialog')
    await usuario.click(within(dialogo).getByRole('button', { name: 'Sí, borrar' }))

    expect(
      await within(dialogo).findByText('el objetivo cambió desde el plan'),
    ).toBeInTheDocument()
    expect(vi.mocked(obtenerModelo)).toHaveBeenCalledTimes(1)
  })
})

describe('visor de logs desde el panel', () => {
  it('abre el visor de la tarjeta filtrado al pulsar «Logs» del servicio', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Logs web.container' }))

    expect(
      await screen.findByText('Registros de la tarjeta web'),
    ).toBeInTheDocument()
    expect(screen.getByLabelText('Filtrar por servicio')).toHaveValue('web.container')
    // Un solo canal, el de la tarjeta; la última suscripción es la suya
    // (la primera es la del listado en vivo, abierta al montar la pantalla).
    const fuente = EventSourceFalso.instancias.at(-1)!
    expect(fuente.url).toBe('/api/v1/model/cards/label%3Aweb/logs/stream')
  })

  it('abre el visor de la tarjeta entera desde su botón «Logs»', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])

    montar()

    await usuario.click(
      await screen.findByRole('button', { name: 'Logs de la tarjeta web' }),
    )

    expect(
      await screen.findByText('Registros de la tarjeta web'),
    ).toBeInTheDocument()
    expect(screen.getByLabelText('Filtrar por servicio')).toHaveValue('')
    const fuente = EventSourceFalso.instancias.at(-1)!
    expect(fuente.url).toBe('/api/v1/model/cards/label%3Aweb/logs/stream')
  })
})

describe('acciones de tarjeta en lote desactivadas hasta el PR 4', () => {
  /** Cinco servicios de la tarjeta `db`: dos parados, dos en marcha y uno fallido. */
  function tarjetaMixta() {
    return [
      unidad({ name: 'db-0.service', tarjeta: 'db', active_state: 'inactive', sub_state: 'dead' }),
      unidad({ name: 'db-1.service', tarjeta: 'db', active_state: 'active', sub_state: 'running' }),
      unidad({ name: 'db-2.service', tarjeta: 'db', active_state: 'inactive', sub_state: 'dead' }),
      unidad({ name: 'db-3.service', tarjeta: 'db', active_state: 'failed', sub_state: 'failed' }),
      unidad({ name: 'db-4.service', tarjeta: 'db', active_state: 'active', sub_state: 'running' }),
    ]
  }

  it('la tarjeta se acciona en lote solo sobre sus servicios', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue(tarjetaMixta())
    vi.mocked(accionDeTarjeta).mockResolvedValue(
      trabajoDeAccion({
        kind: 'start',
        target_id: 'label:db',
        state: 'completed_with_failures',
        outcome: 'partial',
        elements: [
          { id: 'db-0.container', unit: 'db-0.service', status: 'ok', active_state: 'active' },
          {
            id: 'db-3.container',
            unit: 'db-3.service',
            status: 'error',
            code: 'systemd_operation_failed',
            message: 'no se pudo completar la operación',
          },
        ],
      }),
    )

    montar()

    await usuario.click(
      await screen.findByRole('button', { name: 'Arrancar todo en la tarjeta db' }),
    )

    expect(vi.mocked(accionDeTarjeta)).toHaveBeenCalledWith('label:db', 'start')
    // El parcial se dice parcial, por servicio, sin resumir éxito.
    expect(await screen.findByText(/quedó a medias/i)).toBeInTheDocument()
    expect(screen.getByText(/db-3\.container: no se pudo completar/)).toBeInTheDocument()
  })

  it('la acción individual sigue disponible dentro de la tarjeta', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue(tarjetaMixta())
    vi.mocked(accionDeEntidad).mockResolvedValue(
      trabajoDeAccion({
        kind: 'start',
        target_type: 'entity',
        target_id: 'db-0.container',
        card_ids: ['label:db'],
        state: 'completed',
        outcome: 'ok',
        elements: [
          { id: 'db-0.container', unit: 'db-0.service', status: 'ok', active_state: 'active' },
        ],
      }),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Arrancar db-0.container' }))

    await waitFor(() =>
      expect(vi.mocked(accionDeEntidad)).toHaveBeenCalledWith('db-0.container', 'start'),
    )
  })

  it('actualiza el contador de la tarjeta de (0/0) a (1/1) con un evento del modelo', async () => {
    cargarUnidades.mockResolvedValue([])

    montar()

    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('model', {
        data: modeloDesdeUnidades([
          unidad({ name: 'db.service', tarjeta: 'db', active_state: 'active' }),
        ]),
      })
    })

    expect(await screen.findByText('(1/1)')).toBeInTheDocument()
    expect(
      screen.getByRole('status', { name: /Tarjeta db: 1 de 1 servicios en marcha/ }),
    ).toBeInTheDocument()
  })
})

describe('reautenticación delicada en el panel', () => {
  it('borrar con reauth_required salta a reautenticarse y no reejecuta el borrado', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(planBorrarEntidad).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'hace más de 15 minutos'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))

    await waitFor(() =>
      expect(vi.mocked(irAReautenticar)).toHaveBeenCalledWith('/?reautenticado=1'),
    )
    expect(vi.mocked(planBorrarEntidad)).toHaveBeenCalledTimes(1)
    expect(vi.mocked(borrarEntidad)).not.toHaveBeenCalled()
  })

  it('al volver reautenticado avisa de confirmar de nuevo y no borra solo', async () => {
    window.history.replaceState(null, '', '/?reautenticado=1')
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])

    montar()

    expect(
      await screen.findByText(/confirma de nuevo la acción delicada/i),
    ).toBeInTheDocument()
    expect(vi.mocked(planBorrarEntidad)).not.toHaveBeenCalled()
    expect(vi.mocked(borrarEntidad)).not.toHaveBeenCalled()
    expect(window.location.search).toBe('')
  })
})

describe('editor y cambio pendiente desde el panel', () => {
  it('Editar navega a la ruta del editor con el archivo como identidad', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([
      unidad({ name: 'web-volume.service', file_name: 'web-volume.container' }),
    ])

    montar()

    await usuario.click(
      await screen.findByRole('button', { name: 'Editar web-volume.container' }),
    )
    expect(await screen.findByText('Editor /editar/web-volume.container')).toBeInTheDocument()
  })

  it('un archivo inválido se puede abrir en el editor para arreglarlo', async () => {
    const usuario = userEvent.setup()
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({
        services: [
          servicioDelModelo({
            id: 'roto.container',
            blocked: true,
            file: {
              file_name: 'roto.container',
              path: '/raiz/roto.container',
              kind: 'container',
              valid: false,
              errors: ['falta la sección'],
            },
          }),
        ],
      }),
    )

    montar()

    const boton = await screen.findByRole('button', { name: 'Editar roto.container' })
    expect(boton).not.toBeDisabled()
    await usuario.click(boton)
    expect(await screen.findByText('Editor /editar/roto.container')).toBeInTheDocument()
  })

  it('la tarjeta propia se edita y no se borra', async () => {
    const usuario = userEvent.setup()
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({
        services: [servicioDelModelo({ id: 'podpot.container', protected: true })],
      }),
    )

    montar()

    const editar = await screen.findByRole('button', { name: 'Editar podpot.container' })
    expect(editar).not.toBeDisabled()
    expect(screen.getByRole('button', { name: 'Borrar podpot.container' })).toBeDisabled()
    await usuario.click(editar)
    expect(await screen.findByText('Editor /editar/podpot.container')).toBeInTheDocument()
  })

  it('la marca pendiente se enseña y aplicar reinicia solo lo que corría', async () => {
    const usuario = userEvent.setup()
    const pendiente = {
      status: 'pending',
      affected_cards: ['atareao'],
      affected_services: ['web.container', 'api.container'],
    }
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({
        services: [
          servicioDelModelo({
            id: 'web.container',
            card_id: 'label:atareao',
            card_name: 'atareao',
            state: 'running',
            pending_change: pendiente,
          }),
          servicioDelModelo({
            id: 'api.container',
            card_id: 'label:atareao',
            card_name: 'atareao',
            state: 'stopped',
            pending_change: pendiente,
          }),
        ],
        resources: [
          recursoDelModelo({
            id: 'datos.volume',
            shared: true,
            shared_with: ['atareao'],
            used_by: [
              { service_id: 'web.container', card_id: 'label:atareao', card_name: 'atareao' },
            ],
            pending_change: pendiente,
          }),
        ],
      }),
    )
    vi.mocked(accionDeEntidad).mockResolvedValue(
      trabajoDeAccion({
        kind: 'restart',
        target_type: 'entity',
        target_id: 'web.container',
        card_ids: ['label:atareao'],
        state: 'completed',
        outcome: 'ok',
        elements: [{ id: 'web.container', unit: 'web.service', status: 'ok' }],
      }),
    )

    montar()

    const tarjeta = await screen.findByRole('listitem', { name: 'Tarjeta atareao' })
    expect(within(tarjeta).getAllByText('Cambio pendiente de aplicar').length).toBeGreaterThan(0)

    await usuario.click(
      within(tarjeta).getByRole('button', {
        name: 'Aplicar cambio pendiente de la tarjeta atareao',
      }),
    )
    // La confirmación lista solo el que corría y las tarjetas afectadas:
    // texto exacto, que una regex con el nombre casa con medio panel.
    expect(
      await screen.findByText(
        'Se reiniciarán solo los servicios afectados que ya corrían: web.container. Tarjetas afectadas: atareao. Un servicio parado no se levanta por aplicar.',
      ),
    ).toBeInTheDocument()
    await usuario.click(screen.getByRole('button', { name: 'Sí, aplicar' }))

    await waitFor(() =>
      expect(vi.mocked(accionDeEntidad)).toHaveBeenCalledWith('web.container', 'restart'),
    )
    expect(vi.mocked(accionDeEntidad)).not.toHaveBeenCalledWith('api.container', 'restart')
    expect(
      await screen.findByText(
        'Cambio pendiente de la tarjeta atareao aplicado: web.container: bien.',
      ),
    ).toBeInTheDocument()
  })

  it('pendiente desconocido se enseña sin botón de aplicar', async () => {
    vi.mocked(obtenerModelo).mockResolvedValue(
      modeloDelPanel({
        services: [
          servicioDelModelo({
            id: 'web.container',
            pending_change: { status: 'unknown', affected_cards: [], affected_services: [] },
          }),
        ],
      }),
    )

    montar()

    // La marca se enseña en la tarjeta y en el servicio: se acota al
    // servicio, que una consulta suelta casaría con las dos.
    const servicio = await screen.findByRole('listitem', {
      name: 'Servicio web.container',
    })
    expect(within(servicio).getByText('Cambio pendiente: desconocido')).toBeInTheDocument()
    expect(
      screen.queryByRole('button', { name: /aplicar cambio pendiente/i }),
    ).not.toBeInTheDocument()
  })

  it('la ficha lista las copias previas con fecha y quién guardó', async () => {
    const usuario = userEvent.setup()
    cargarUnidades.mockResolvedValue([unidad({ name: 'web.service' })])
    vi.mocked(listarCopias).mockResolvedValue([
      {
        id: 'copia-1',
        created_at: 1767000000,
        actor: 'lorenzo',
        fingerprint: { size: 10, modified_at: 1, digest: 'abc' },
      },
    ])

    montar()

    await usuario.click(
      await screen.findByRole('button', { name: 'Ficha del servicio web.container' }),
    )

    expect(await screen.findByText('Copias previas')).toBeInTheDocument()
    expect(await screen.findByText(/guardó lorenzo/)).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Restaurar' })).toBeInTheDocument()
  })
})

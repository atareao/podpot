import { act, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App as AppDeAntd } from 'antd'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { unidad } from '../../tests/fixtures'
import { EventSourceFalso } from '../../tests/eventSourceFalso'
import { ErrorDeApi } from '../api/envelope'
import { accionDeUnidad, listarUnidades } from '../api/units'
import { borrarQuadlet, crearQuadlet, editarQuadlet, obtenerQuadlet } from '../api/quadlets'
import { irAReautenticar } from '../api/sesion'
import { guardarBorrador, leerBorrador } from '../lib/borradorDeEdicion'
import type { QuadletAfectada, QuadletDetalle } from '../types/api'
import Unidades from './unidades'

// La capa de red se dobla entera: las pruebas de pantalla no hablan con la API.
vi.mock('../api/units', () => ({
  listarUnidades: vi.fn(),
  accionDeUnidad: vi.fn(),
}))

vi.mock('../api/quadlets', () => ({
  crearQuadlet: vi.fn(),
  editarQuadlet: vi.fn(),
  borrarQuadlet: vi.fn(),
  obtenerQuadlet: vi.fn(),
}))

// El salto a reautenticarse es una navegación: se dobla para medir el
// retorno pedido sin salir de la página de prueba.
vi.mock('../api/sesion', () => ({
  irAReautenticar: vi.fn(),
}))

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
        <Unidades />
      </AppDeAntd>
    </QueryClientProvider>,
  )
}

/** Promesa que el test resuelve a mano, para observar el estado de carga. */
function diferido<T>() {
  let resolver!: (valor: T) => void
  const promesa = new Promise<T>((resolverla) => {
    resolver = resolverla
  })
  return { promesa, resolver: (valor: T) => resolver(valor) }
}

beforeEach(() => {
  vi.resetAllMocks()
  EventSourceFalso.reset()
  sessionStorage.clear()
  window.history.replaceState(null, '', '/')
})

describe('pantalla de quadlets', () => {
  it('lista cada quadlet con su estado', async () => {
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', active_state: 'active', sub_state: 'running' }),
      unidad({ name: 'db.service', active_state: 'failed', sub_state: 'failed' }),
    ])

    montar()

    expect(await screen.findByText('web.service')).toBeInTheDocument()
    expect(screen.getByText('db.service')).toBeInTheDocument()
    // El resumen también dice «En ejecución»: el estado se comprueba dentro de
    // la tarjeta de la unidad, no en el panel de métricas.
    expect(
      within(screen.getByRole('listitem', { name: 'Unidad web.container' })).getByText(
        'En ejecución',
      ),
    ).toBeInTheDocument()
    expect(
      within(screen.getByRole('listitem', { name: 'Unidad db.container' })).getByText('Fallida'),
    ).toBeInTheDocument()
  })

  it('muestra un aviso cuando no hay quadlets', async () => {
    vi.mocked(listarUnidades).mockResolvedValue([])

    montar()

    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()
  })

  it('ante un error de carga lo explica y permite reintentar', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockRejectedValueOnce(new ErrorDeApi(500, 'internal_error', 'no se pudo hablar con systemd'))
      .mockResolvedValueOnce([unidad({ name: 'web.service' })])

    montar()

    expect(await screen.findByText('No se pudieron cargar las quadlets')).toBeInTheDocument()
    expect(screen.getByText('no se pudo hablar con systemd')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Reintentar' }))

    expect(await screen.findByText('web.service')).toBeInTheDocument()
  })

  it('arranca una quadlet, avisa del resultado y refresca el estado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([
        unidad({ name: 'web.service', active_state: 'inactive', sub_state: 'dead' }),
      ])
      .mockResolvedValueOnce([
        unidad({ name: 'web.service', active_state: 'active', sub_state: 'running' }),
      ])
    vi.mocked(accionDeUnidad).mockResolvedValue({ name: 'web.service', active_state: 'active' })

    montar()

    expect(await screen.findByText('Parada')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Arrancar web.container' }))

    expect(await screen.findByText(/Quadlet «web.container» arrancada/i)).toBeInTheDocument()
    expect(vi.mocked(accionDeUnidad)).toHaveBeenCalledWith('web.service', 'start')
    // El refresco vuelve a pedir la lista y termina mostrando el estado nuevo
    // en la tarjeta (el resumen de métricas repite la misma etiqueta).
    await waitFor(() =>
      expect(
        within(screen.getByRole('listitem', { name: 'Unidad web.container' })).getByText(
          'En ejecución',
        ),
      ).toBeInTheDocument(),
    )
    await waitFor(() => expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(2))
  })

  it('un error de acción avisa y mantiene el estado real de la unidad', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', active_state: 'inactive', sub_state: 'dead' }),
    ])
    vi.mocked(accionDeUnidad).mockRejectedValue(
      new ErrorDeApi(409, 'unit_conflict', 'la unidad está en transición'),
    )

    montar()

    expect(await screen.findByText('Parada')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Arrancar web.container' }))

    expect(await screen.findByText('la unidad está en transición')).toBeInTheDocument()
    // Sin refresco: la tabla sigue enseñando el estado real de la unidad.
    expect(screen.getByText('Parada')).toBeInTheDocument()
    expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(1)
  })

  it('crea una quadlet desde el formulario, avisa y refresca el listado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([])
      .mockResolvedValueOnce([unidad({ name: 'web.service' })])
    vi.mocked(crearQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()

    await usuario.type(screen.getByLabelText('Nombre'), 'web')
    await usuario.type(screen.getByLabelText('Imagen'), 'docker.io/library/nginx')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    expect(await screen.findByText(/«web.container» creada/i)).toBeInTheDocument()
    expect(vi.mocked(crearQuadlet)).toHaveBeenCalledWith({
      name: 'web',
      kind: 'container',
      image: 'docker.io/library/nginx',
    })
    // El refresco vuelve a pedir la lista y termina mostrando la quadlet nueva.
    expect(await screen.findByText('web.service')).toBeInTheDocument()
    await waitFor(() => expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(2))
  })

  it('un error de creación (colisión) muestra el mensaje y no refresca el listado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([])
    vi.mocked(crearQuadlet).mockRejectedValue(
      new ErrorDeApi(409, 'duplicate', 'ya existe una quadlet «web»'),
    )

    montar()

    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()

    await usuario.type(screen.getByLabelText('Nombre'), 'web')
    await usuario.type(screen.getByLabelText('Imagen'), 'nginx')
    await usuario.click(screen.getByRole('button', { name: 'Crear' }))

    expect(await screen.findByText('ya existe una quadlet «web»')).toBeInTheDocument()
    // Sin refresco como si hubiera tenido éxito.
    expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(1)
  })
})

describe('edición de quadlets desde el panel', () => {
  const contenedor: QuadletDetalle = {
    name: 'web',
    kind: 'container',
    image: 'docker.io/library/nginx',
  }

  it('al pulsar «Editar» pide la definición y precarga el tipo y los campos reales', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue(contenedor)

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))

    // La definición se pide por nombre de fichero, no por nombre de unidad.
    await waitFor(() => expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith('web.container', expect.anything()))
    // El tipo y los campos salen del GET: nombre e imagen precargados.
    expect(screen.getByLabelText('Nombre')).toHaveValue('web')
    expect(screen.getByLabelText('Imagen')).toHaveValue('docker.io/library/nginx')
  })

  it('precarga el tipo que devuelve la definición', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({
        name: 'web-data-volume.service',
        file_name: 'web-data.volume',
        unit_file_state: 'generated',
      }),
    ])
    // Un volumen no pide imagen: si el formulario la pidiera, no vendría del GET.
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web-data', kind: 'volume' })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web-data.volume' }))

    // El tipo sale de la definición leída y el fichero, de la API.
    await waitFor(() =>
      expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith('web-data.volume', expect.anything()),
    )
    expect(await screen.findByLabelText('Nombre')).toHaveValue('web-data')
    expect(screen.queryByLabelText('Imagen')).not.toBeInTheDocument()
    expect(screen.getByLabelText('Tipo de quadlet')).toBeDisabled()
  })

  it('mientras llega la definición avisa de que está cargando y aún no abre el formulario', async () => {
    const usuario = userEvent.setup()
    const definicion = diferido<QuadletDetalle>()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockReturnValue(definicion.promesa)

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))

    expect(await screen.findByText(/cargando la quadlet/i)).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Guardar' })).not.toBeInTheDocument()

    definicion.resolver(contenedor)

    expect(await screen.findByRole('button', { name: 'Guardar' })).toBeInTheDocument()
  })

  it('si la definición no se puede leer, muestra el error de la API y no abre el formulario', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockRejectedValue(
      new ErrorDeApi(404, 'not_found', 'no existe la quadlet «web.container»'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))

    expect(await screen.findByText('no existe la quadlet «web.container»')).toBeInTheDocument()
    // Sin formulario con valores inventados: ni Guardar ni campos.
    expect(screen.queryByRole('button', { name: 'Guardar' })).not.toBeInTheDocument()
    expect(screen.queryByLabelText('Nombre')).not.toBeInTheDocument()
    expect(screen.queryByLabelText('Imagen')).not.toBeInTheDocument()
  })

  it('guarda con PATCH sobre el nombre de fichero y refresca el listado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([unidad({ name: 'web.service', unit_file_state: 'generated' })])
      .mockResolvedValueOnce([unidad({ name: 'web.service' })])
    vi.mocked(obtenerQuadlet).mockResolvedValue(contenedor)
    vi.mocked(editarQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Guardar' }))

    expect(await screen.findByText(/«web.container» editada/i)).toBeInTheDocument()
    // El identificador de la ruta es el nombre de fichero, no el de unidad.
    expect(vi.mocked(editarQuadlet)).toHaveBeenCalledWith('web.container', {
      name: 'web',
      kind: 'container',
      image: 'docker.io/library/nginx',
    })
    await waitFor(() => expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(2))
  })

  it('conserva los campos que el formulario no expone y devolvió la definición', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({
      ...contenedor,
      publish_ports: ['8080:80'],
      volumes: ['datos:/var/lib/datos'],
      environments: ['TZ=Europe/Madrid'],
      container_name: 'web-prod',
    })
    vi.mocked(editarQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Guardar' }))

    // El PATCH reemplaza el struct entero: lo que el formulario no muestra se
    // devuelve tal cual para no borrarlo del fichero.
    await waitFor(() =>
      expect(vi.mocked(editarQuadlet)).toHaveBeenCalledWith('web.container', {
        name: 'web',
        kind: 'container',
        image: 'docker.io/library/nginx',
        container_name: 'web-prod',
        publish_ports: ['8080:80'],
        volumes: ['datos:/var/lib/datos'],
        environments: ['TZ=Europe/Madrid'],
      }),
    )
  })

  it('un error de edición muestra el mensaje de la API y no refresca el listado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue(contenedor)
    vi.mocked(editarQuadlet).mockRejectedValue(
      new ErrorDeApi(400, 'invalid_value', 'la imagen no admite saltos de línea'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Guardar' }))

    expect(await screen.findByText('la imagen no admite saltos de línea')).toBeInTheDocument()
    // Sin refresco: sigue en modo edición para poder corregir.
    expect(screen.getByRole('button', { name: 'Guardar' })).toBeInTheDocument()
    expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(1)
  })

  it('cancelar la edición vuelve al formulario de creación sin llamar a la API', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue(contenedor)

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Cancelar' }))

    expect(await screen.findByRole('button', { name: 'Crear' })).toBeInTheDocument()
    expect(vi.mocked(editarQuadlet)).not.toHaveBeenCalled()
  })

  it('deshabilita las acciones de fila mientras se lee la definición y mientras se guarda', async () => {
    const usuario = userEvent.setup()
    const definicion = diferido<QuadletDetalle>()
    const guardado = diferido<QuadletAfectada>()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({
        name: 'web.service',
        active_state: 'inactive',
        sub_state: 'dead',
        unit_file_state: 'generated',
      }),
    ])
    vi.mocked(obtenerQuadlet).mockReturnValue(definicion.promesa)
    vi.mocked(editarQuadlet).mockReturnValue(guardado.promesa)

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))

    // Con una lectura en vuelo no se encadenan operaciones sobre esa fila.
    expect(screen.getByRole('button', { name: 'Arrancar web.container' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Editar web.container' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Borrar web.container' })).toBeDisabled()

    definicion.resolver(contenedor)
    await usuario.click(await screen.findByRole('button', { name: 'Guardar' }))

    // Y con un guardado en vuelo, tampoco.
    expect(screen.getByRole('button', { name: 'Borrar web.container' })).toBeDisabled()

    guardado.resolver({ file_name: 'web.container', unit_name: 'web.service', kind: 'container' })
    expect(await screen.findByText(/«web.container» editada/i)).toBeInTheDocument()
  })
})

describe('identidad publicada por la API', () => {
  it('edita usando el file_name publicado, sin invertir el nombre de unidad', async () => {
    const usuario = userEvent.setup()
    // `web-volume.service` no permite reconstruir el fichero: la inversa
    // resolvería al volumen `web.volume`, pero el fichero real es otro.
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({
        name: 'web-volume.service',
        file_name: 'web-volume.container',
        unit_file_state: 'generated',
      }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({
      name: 'web-volume',
      kind: 'container',
      image: 'nginx',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web-volume.container' }))

    // La definición se lee por el fichero que publicó la API.
    await waitFor(() =>
      expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith(
        'web-volume.container',
        expect.anything(),
      ),
    )
  })

  it('el título de la tarjeta de edición usa el file_name publicado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', file_name: 'web.container', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({
      name: 'web',
      kind: 'container',
      image: 'docker.io/library/nginx',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))

    // La identidad visible es el fichero, no el nombre de unidad.
    const titulo = await screen.findByText('Editar quadlet «web.container»')
    expect(titulo).toBeInTheDocument()
    expect(titulo).not.toHaveTextContent('web.service')
    expect(screen.queryByText('Editar quadlet «web.service»')).not.toBeInTheDocument()
  })

  it('borra usando el file_name publicado, sin invertir el nombre de unidad', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([
        unidad({
          name: 'web-volume.service',
          file_name: 'web-volume.container',
          unit_file_state: 'generated',
        }),
      ])
      .mockResolvedValueOnce([])
    vi.mocked(obtenerQuadlet).mockResolvedValue({
      name: 'web-volume',
      kind: 'container',
      image: 'nginx',
    })
    vi.mocked(borrarQuadlet).mockResolvedValue({
      file_name: 'web-volume.container',
      unit_name: 'web-volume.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web-volume.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    expect(await screen.findByText(/«web-volume.container» borrada/i)).toBeInTheDocument()
    expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith(
      'web-volume.container',
      expect.anything(),
    )
    expect(vi.mocked(borrarQuadlet)).toHaveBeenCalledWith('web-volume.container')
  })
})

describe('dos quadlets con el mismo nombre de unidad', () => {
  it('edita el file_name correcto de cada una', async () => {
    const usuario = userEvent.setup()
    // Un contenedor `web-volume` y un volumen `web` comparten la unidad
    // `web-volume.service`; el panel debe operar sobre el fichero de cada fila.
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({
        name: 'web-volume.service',
        file_name: 'web-volume.container',
        unit_file_state: 'generated',
      }),
      unidad({ name: 'web-volume.service', file_name: 'web.volume', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'x', kind: 'container', image: 'nginx' })

    montar()

    // Cada fila lleva su `file_name` en el nombre accesible del botón: ya no
    // comparten «Editar web-volume.service».
    const botonContenedor = await screen.findByRole('button', {
      name: 'Editar web-volume.container',
    })
    const botonVolumen = await screen.findByRole('button', { name: 'Editar web.volume' })

    await usuario.click(botonContenedor)
    await waitFor(() =>
      expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith(
        'web-volume.container',
        expect.anything(),
      ),
    )

    // Se cierra la edición y se abre la de la otra fila: cada una por su fichero.
    await usuario.click(await screen.findByRole('button', { name: 'Cancelar' }))
    await usuario.click(botonVolumen)
    await waitFor(() =>
      expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith('web.volume', expect.anything()),
    )
  })
})

describe('borrado de quadlets desde el panel', () => {
  it('pide confirmación antes de borrar y no envía petición si se cancela', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))

    expect(await screen.findByText('¿Borrar la quadlet «web.container»?')).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Cancelar' }))

    // Ni verificación ni borrado: cancelar no sale de la fila.
    expect(vi.mocked(obtenerQuadlet)).not.toHaveBeenCalled()
    expect(vi.mocked(borrarQuadlet)).not.toHaveBeenCalled()
    expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(1)
  })

  it('verifica la identidad con un GET antes de enviar el DELETE, y luego borra', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([unidad({ name: 'web.service', unit_file_state: 'generated' })])
      .mockResolvedValueOnce([])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web', kind: 'container' })
    vi.mocked(borrarQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    expect(await screen.findByText(/«web.container» borrada/i)).toBeInTheDocument()
    expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith('web.container', expect.anything())
    expect(vi.mocked(borrarQuadlet)).toHaveBeenCalledWith('web.container')
    // Primero la verificación, después el borrado: nunca al revés.
    expect(vi.mocked(obtenerQuadlet).mock.invocationCallOrder[0]).toBeLessThan(
      vi.mocked(borrarQuadlet).mock.invocationCallOrder[0] ?? 0,
    )
  })

  it('si la verificación falla no envía el DELETE y muestra el error', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({
        name: 'web-volume.service',
        file_name: 'web-volume.container',
        unit_file_state: 'generated',
      }),
    ])
    // El fichero publicado no existe (se borró fuera del panel): el DELETE no sale.
    vi.mocked(obtenerQuadlet).mockRejectedValue(
      new ErrorDeApi(404, 'not_found', 'no existe la quadlet «web-volume.container»'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web-volume.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    expect(
      await screen.findByText('no existe la quadlet «web-volume.container»'),
    ).toBeInTheDocument()
    expect(vi.mocked(borrarQuadlet)).not.toHaveBeenCalled()
    expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(1)
  })

  it('borra al confirmar y refresca el listado sin la quadlet', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([unidad({ name: 'web.service', unit_file_state: 'generated' })])
      .mockResolvedValueOnce([])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web', kind: 'container' })
    vi.mocked(borrarQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    expect(await screen.findByText(/«web.container» borrada/i)).toBeInTheDocument()
    expect(vi.mocked(borrarQuadlet)).toHaveBeenCalledWith('web.container')
    await waitFor(() => expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(2))
    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()
  })

  it('borrar la quadlet que se está editando cierra el formulario', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([unidad({ name: 'web.service', unit_file_state: 'generated' })])
      .mockResolvedValueOnce([])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web', kind: 'container', image: 'nginx' })
    vi.mocked(borrarQuadlet).mockResolvedValue({
      file_name: 'web.container',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))
    expect(await screen.findByRole('button', { name: 'Guardar' })).toBeInTheDocument()

    await usuario.click(screen.getByRole('button', { name: 'Borrar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    // El formulario que editaba esa quadlet ya no tiene nada que editar.
    expect(await screen.findByRole('button', { name: 'Crear' })).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Guardar' })).not.toBeInTheDocument()
  })

  it('un error de borrado muestra el mensaje de la API y no refresca el listado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web', kind: 'container' })
    vi.mocked(borrarQuadlet).mockRejectedValue(
      new ErrorDeApi(404, 'not_found', 'no existe la quadlet «web.container»'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    expect(await screen.findByText('no existe la quadlet «web.container»')).toBeInTheDocument()
    expect(vi.mocked(listarUnidades)).toHaveBeenCalledTimes(1)
  })

  it('si el file_name llega vacío, el aviso de borrado usa el nombre de unidad', async () => {
    const usuario = userEvent.setup()
    // Prueba defensiva de UI: el contrato publica `file_name` no nulo, pero si
    // llega vacío la identidad cae al nombre de unidad y el aviso no muestra
    // el literal `null`.
    vi.mocked(listarUnidades)
      .mockResolvedValueOnce([unidad({ name: 'web.service', file_name: '' })])
      .mockResolvedValueOnce([])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web', kind: 'container' })
    vi.mocked(borrarQuadlet).mockResolvedValue({
      file_name: '',
      unit_name: 'web.service',
      kind: 'container',
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.service' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    expect(await screen.findByText('Quadlet «web.service» borrada.')).toBeInTheDocument()
    expect(screen.queryAllByText(/null/i)).toHaveLength(0)
    expect(vi.mocked(obtenerQuadlet)).toHaveBeenCalledWith('', expect.anything())
    expect(vi.mocked(borrarQuadlet)).toHaveBeenCalledWith('')
  })
})

describe('visor de logs desde el panel', () => {
  it('abre el visor de la unidad al pulsar «Logs» y se suscribe a su canal', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([unidad({ name: 'web.service' })])

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Logs web.container' }))

    expect(await screen.findByText('Registros de web.service')).toBeInTheDocument()
    // El canal de logs usa el nombre de unidad; la última suscripción es la suya
    // (la primera es la del listado en vivo, abierta al montar la pantalla).
    const fuente = EventSourceFalso.instancias.at(-1)!
    expect(fuente.url).toBe('/api/v1/units/web.service/logs/stream')
  })
})

describe('acciones masivas por stack', () => {
  /** Cinco unidades del stack `db`: dos paradas, dos en marcha y una fallida. */
  function stackMixto() {
    return [
      unidad({ name: 'db-0.service', stack: 'db', active_state: 'inactive', sub_state: 'dead' }),
      unidad({ name: 'db-1.service', stack: 'db', active_state: 'active', sub_state: 'running' }),
      unidad({ name: 'db-2.service', stack: 'db', active_state: 'inactive', sub_state: 'dead' }),
      unidad({ name: 'db-3.service', stack: 'db', active_state: 'failed', sub_state: 'failed' }),
      unidad({ name: 'db-4.service', stack: 'db', active_state: 'active', sub_state: 'running' }),
    ]
  }

  function nombresAccionados(): string[] {
    return vi
      .mocked(accionDeUnidad)
      .mock.calls.map(([name, accion]) => (accion === 'start' ? name : `ERROR:${name}`))
  }

  function accionesEnviadas(): string[] {
    return vi
      .mocked(accionDeUnidad)
      .mock.calls.map(([name, accion]) => `${accion}:${name}`)
  }

  function avisos(): HTMLElement[] {
    return Array.from(document.querySelectorAll<HTMLElement>('.ant-notification-notice'))
  }

  it('arranca solo las unidades paradas o fallidas y avisa una sola vez', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue(stackMixto())
    vi.mocked(accionDeUnidad).mockResolvedValue({ name: 'db.service', active_state: 'active' })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Arrancar todo en el stack db' }))

    await waitFor(() => expect(avisos()).toHaveLength(1))
    expect(avisos()[0]).toHaveTextContent(/Stack db: 3 arrancadas, 0 fallos/i)
    expect(nombresAccionados().sort()).toEqual([
      'db-0.service',
      'db-2.service',
      'db-3.service',
    ])
  })

  it('un fallo parcial no interrumpe las demás peticiones y se avisa agregado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue(stackMixto())
    vi.mocked(accionDeUnidad).mockImplementation((name) => {
      if (name === 'db-2.service') {
        return Promise.reject(new ErrorDeApi(409, 'unit_conflict', 'la unidad está en transición'))
      }
      return Promise.resolve({ name, active_state: 'active' })
    })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Arrancar todo en el stack db' }))

    await waitFor(() => expect(avisos()).toHaveLength(1))
    expect(avisos()[0]).toHaveTextContent(/Stack db: 2 arrancadas, 1 fallo/i)
    expect(nombresAccionados().sort()).toEqual([
      'db-0.service',
      'db-2.service',
      'db-3.service',
    ])
  })

  it('para solo las unidades en marcha y omite las ya paradas', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue(stackMixto())
    vi.mocked(accionDeUnidad).mockResolvedValue({ name: 'db.service', active_state: 'inactive' })

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Parar todo en el stack db' }))

    await waitFor(() => expect(avisos()).toHaveLength(1))
    expect(avisos()[0]).toHaveTextContent(/Stack db: 2 paradas, 0 fallos/i)
    expect(accionesEnviadas().sort()).toEqual(['stop:db-1.service', 'stop:db-4.service'])
  })

  it('deshabilita arrancar cuando todas las unidades ya están en marcha', async () => {
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'db-0.service', stack: 'db', active_state: 'active' }),
      unidad({ name: 'db-1.service', stack: 'db', active_state: 'activating' }),
    ])

    montar()

    expect(
      await screen.findByRole('button', { name: 'Arrancar todo en el stack db' }),
    ).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Parar todo en el stack db' })).toBeEnabled()
  })

  it('deshabilita parar cuando ninguna unidad está en marcha', async () => {
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'db-0.service', stack: 'db', active_state: 'inactive' }),
      unidad({ name: 'db-1.service', stack: 'db', active_state: 'failed' }),
    ])

    montar()

    expect(await screen.findByRole('button', { name: 'Parar todo en el stack db' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Arrancar todo en el stack db' })).toBeEnabled()
  })

  it('actualiza el contador del stack de (0/0) a (1/1) con un evento SSE', async () => {
    vi.mocked(listarUnidades).mockResolvedValue([])

    montar()

    expect(await screen.findByText('No hay quadlets')).toBeInTheDocument()

    act(() => {
      EventSourceFalso.instancias[0]!.emitir('units', {
        data: [unidad({ name: 'db.service', stack: 'db', active_state: 'active' })],
      })
    })

    expect(await screen.findByText('(1/1)')).toBeInTheDocument()
    expect(screen.getByRole('status')).toHaveAttribute(
      'aria-label',
      'Stack db: 1 de 1 elementos en marcha, estado correcto',
    )
  })

  it('guardar con reauth_required guarda el borrador y salta a reautenticarse', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({
      name: 'web',
      kind: 'container',
      image: 'docker.io/library/nginx',
    })
    vi.mocked(editarQuadlet).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'hace más de 15 minutos'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Editar web.container' }))
    const imagen = await screen.findByLabelText('Imagen')
    await usuario.clear(imagen)
    await usuario.type(imagen, 'nginx:borrador')
    await usuario.click(screen.getByRole('button', { name: 'Guardar' }))

    await waitFor(() =>
      expect(vi.mocked(irAReautenticar)).toHaveBeenCalledWith('/?editar=web.container'),
    )
    expect(leerBorrador('web.container')).toEqual({
      name: 'web',
      kind: 'container',
      image: 'nginx:borrador',
    })
    expect(vi.mocked(editarQuadlet)).toHaveBeenCalledTimes(1)
  })

  it('al volver de reautenticarse restaura el borrador y no guarda solo', async () => {
    guardarBorrador('web.container', {
      name: 'web',
      kind: 'container',
      image: 'nginx:borrador',
    })
    window.history.replaceState(null, '', '/?editar=web.container')
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({
      name: 'web',
      kind: 'container',
      image: 'docker.io/library/nginx',
    })

    montar()

    // Se espera al formulario de edición —su botón es Guardar—, no a la
    // etiqueta Imagen: la del formulario de creación ya está en pantalla al
    // montar, y capturar ese nodo dejaría la aserción mirando un campo
    // desmontado en cuanto la vuelta abre la edición.
    expect(await screen.findByRole('button', { name: 'Guardar' })).toBeInTheDocument()
    expect(screen.getByLabelText('Imagen')).toHaveValue('nginx:borrador')
    expect(
      await screen.findByText(/revisa el borrador y guarda de nuevo/i),
    ).toBeInTheDocument()
    expect(vi.mocked(editarQuadlet)).not.toHaveBeenCalled()
    expect(window.location.search).toBe('')
  })

  it('borrar con reauth_required salta a reautenticarse y no reejecuta el borrado', async () => {
    const usuario = userEvent.setup()
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])
    vi.mocked(obtenerQuadlet).mockResolvedValue({ name: 'web', kind: 'container' })
    vi.mocked(borrarQuadlet).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'hace más de 15 minutos'),
    )

    montar()

    await usuario.click(await screen.findByRole('button', { name: 'Borrar web.container' }))
    await usuario.click(await screen.findByRole('button', { name: 'Sí, borrar' }))

    await waitFor(() =>
      expect(vi.mocked(irAReautenticar)).toHaveBeenCalledWith('/?reautenticado=1'),
    )
    expect(vi.mocked(borrarQuadlet)).toHaveBeenCalledTimes(1)
  })

  it('al volver reautenticado avisa de confirmar de nuevo y no borra solo', async () => {
    window.history.replaceState(null, '', '/?reautenticado=1')
    vi.mocked(listarUnidades).mockResolvedValue([
      unidad({ name: 'web.service', unit_file_state: 'generated' }),
    ])

    montar()

    expect(
      await screen.findByText(/confirma de nuevo la acción delicada/i),
    ).toBeInTheDocument()
    expect(vi.mocked(borrarQuadlet)).not.toHaveBeenCalled()
    expect(window.location.search).toBe('')
  })
})

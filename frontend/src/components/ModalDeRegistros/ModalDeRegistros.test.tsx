import { act, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { EventSourceFalso } from '../../../tests/eventSourceFalso'
import { ConIdioma } from '../../../tests/idioma'
import { servicioDelModelo, tarjetaDelModelo } from '../../../tests/fixtures'
import type { LineaDeRegistro } from '../../types/api'
import { ModalDeRegistros } from './ModalDeRegistros'

/**
 * Contrato del visor de tarjeta: un solo canal por tarjeta, líneas
 * con servicio y origen, filtro por servicio, búsqueda sobre lo
 * cargado, descarga de lo visible, degradado y `LogDriver=` dichos.
 */

const tarjeta = tarjetaDelModelo({
  id: 'label:atareao',
  name: 'atareao',
  service_ids: ['web.container', 'db.container'],
})
const servicios = [
  servicioDelModelo({ id: 'web.container', card_id: 'label:atareao', card_name: 'atareao' }),
  servicioDelModelo({
    id: 'db.container',
    card_id: 'label:atareao',
    card_name: 'atareao',
    log_driver: 'k8s-file',
  }),
]

function linea(
  sequence: number,
  service_file: string,
  texto: string,
  origin: LineaDeRegistro['origin'] = 'journal',
): LineaDeRegistro {
  return {
    sequence,
    timestamp_ms: 1_767_139_200_000,
    service_file,
    unit: service_file.replace('.container', '.service'),
    origin,
    line: texto,
    truncated: false,
  }
}

function montar(servicioInicial: string | null = null) {
  const onCerrar = vi.fn()
  const vista = render(
    <ConIdioma>
      <ModalDeRegistros
        abierto
        tarjeta={tarjeta}
        servicios={servicios}
        servicioInicial={servicioInicial}
        onCerrar={onCerrar}
      />
    </ConIdioma>,
  )
  return { onCerrar, ...vista }
}

beforeEach(() => {
  EventSourceFalso.reset()
})

describe('ModalDeRegistros', () => {
  it('abre el canal de la tarjeta y pinta líneas con servicio y origen', async () => {
    montar()
    expect(
      await screen.findByText('Registros de la tarjeta atareao'),
    ).toBeInTheDocument()
    const fuente = EventSourceFalso.instancias.at(-1)!
    expect(fuente.url).toBe('/api/v1/model/cards/label%3Aatareao/logs/stream')
    act(() => {
      fuente.emitir('log-state', { data: { state: 'ok' } })
      fuente.emitir('log', { data: linea(1, 'web.container', 'arranca web') })
      fuente.emitir('log', { data: linea(2, 'db.container', 'arranca db') })
      fuente.emitir('log', { data: linea(3, 'web.container', 'Pulling image', 'action') })
    })
    const registro = await screen.findByRole('log', {
      name: 'Registros de la tarjeta atareao',
    })
    expect(await within(registro).findByText('arranca web')).toBeInTheDocument()
    expect(within(registro).getByText('arranca db')).toBeInTheDocument()
    expect(within(registro).getByText('Pulling image')).toBeInTheDocument()
    expect(within(registro).getByText('acción · web.container')).toBeInTheDocument()
  })

  it('filtra por servicio y busca sobre lo cargado', async () => {
    const usuario = userEvent.setup()
    montar()
    const fuente = EventSourceFalso.instancias.at(-1)!
    act(() => {
      fuente.emitir('log', { data: linea(1, 'web.container', 'arranca web') })
      fuente.emitir('log', { data: linea(2, 'db.container', 'arranca db') })
    })
    const registro = await screen.findByRole('log', {
      name: 'Registros de la tarjeta atareao',
    })
    expect(await within(registro).findByText('arranca db')).toBeInTheDocument()

    await usuario.selectOptions(
      screen.getByLabelText('Filtrar por servicio'),
      'web.container',
    )
    expect(within(registro).getByText('arranca web')).toBeInTheDocument()
    expect(within(registro).queryByText('arranca db')).not.toBeInTheDocument()

    await usuario.selectOptions(screen.getByLabelText('Filtrar por servicio'), '')
    await usuario.type(screen.getByLabelText('Buscar en registros'), 'db')
    expect(within(registro).queryByText('arranca web')).not.toBeInTheDocument()
    expect(within(registro).getByText('arranca db')).toBeInTheDocument()
  })

  it('abierto desde un servicio arranca filtrado a él', async () => {
    montar('db.container')
    const fuente = EventSourceFalso.instancias.at(-1)!
    act(() => {
      fuente.emitir('log', { data: linea(1, 'web.container', 'arranca web') })
      fuente.emitir('log', { data: linea(2, 'db.container', 'arranca db') })
    })
    const registro = await screen.findByRole('log', {
      name: 'Registros de la tarjeta atareao',
    })
    expect(await within(registro).findByText('arranca db')).toBeInTheDocument()
    expect(within(registro).queryByText('arranca web')).not.toBeInTheDocument()
    expect(screen.getByLabelText('Filtrar por servicio')).toHaveValue('db.container')
  })

  it('enseña el degradado con el montaje y la marca de LogDriver', async () => {
    montar()
    const fuente = EventSourceFalso.instancias.at(-1)!
    act(() => {
      fuente.emitir('log-state', {
        data: {
          state: 'degraded',
          reason: 'no se encontró ningún directorio de journal',
          missing_mount: 'Volume=/run/log/journal:/run/log/journal:ro',
        },
      })
    })
    expect(
      await screen.findByText('no se encontró ningún directorio de journal'),
    ).toBeInTheDocument()
    expect(
      screen.getByText('Volume=/run/log/journal:/run/log/journal:ro'),
    ).toBeInTheDocument()
    expect(
      screen.getByText(/db\.container \(LogDriver=k8s-file\)/),
    ).toBeInTheDocument()
  })

  it('descarga lo visible generado en el cliente', async () => {
    const usuario = userEvent.setup()
    const crearUrl = vi.fn(() => 'blob:registros')
    const revocarUrl = vi.fn()
    vi.stubGlobal('URL', { ...URL, createObjectURL: crearUrl, revokeObjectURL: revocarUrl })
    const clic = vi
      .spyOn(HTMLAnchorElement.prototype, 'click')
      .mockImplementation(() => undefined)
    montar()
    const fuente = EventSourceFalso.instancias.at(-1)!
    act(() => {
      fuente.emitir('log', { data: linea(1, 'web.container', 'arranca web') })
    })
    expect(await screen.findByText('arranca web')).toBeInTheDocument()
    await usuario.click(screen.getByRole('button', { name: 'Descargar lo visible' }))
    expect(crearUrl).toHaveBeenCalledTimes(1)
    expect(clic).toHaveBeenCalledTimes(1)
    clic.mockRestore()
    vi.unstubAllGlobals()
  })

  it('cerrado no abre canal y al cerrar se da de baja', async () => {
    const { rerender } = render(
      <ConIdioma>
        <ModalDeRegistros
          abierto={false}
          tarjeta={tarjeta}
          servicios={servicios}
          onCerrar={vi.fn()}
        />
      </ConIdioma>,
    )
    expect(EventSourceFalso.instancias).toHaveLength(0)
    rerender(
      <ConIdioma>
        <ModalDeRegistros abierto tarjeta={tarjeta} servicios={servicios} onCerrar={vi.fn()} />
      </ConIdioma>,
    )
    const fuente = EventSourceFalso.instancias.at(-1)!
    expect(fuente.cerrado).toBe(false)
    rerender(
      <ConIdioma>
        <ModalDeRegistros
          abierto={false}
          tarjeta={tarjeta}
          servicios={servicios}
          onCerrar={vi.fn()}
        />
      </ConIdioma>,
    )
    expect(fuente.cerrado).toBe(true)
  })
})

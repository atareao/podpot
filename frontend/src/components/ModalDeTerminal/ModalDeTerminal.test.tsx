import { act, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { diagnosticarTerminal } from '../../api/terminal'
import { ErrorDeApi } from '../../api/envelope'
import { ConIdioma } from '../../../tests/idioma'
import { ModalDeTerminal } from './ModalDeTerminal'

interface InstanciaFalsa {
  cols: number
  rows: number
  abiertaEn: HTMLElement | null
  escrita: Uint8Array[]
  enfocada: boolean
  dispuesta: boolean
  alTeclear: ((datos: string) => void) | null
  alRedimensionar: ((tamano: { cols: number; rows: number }) => void) | null
}

const doble = vi.hoisted(() => ({
  instancias: [] as InstanciaFalsa[],
  ajustes: [] as { ajustes: number }[],
}))

vi.mock('@xterm/xterm', () => ({
  Terminal: class {
    cols = 100
    rows = 30
    abiertaEn: HTMLElement | null = null
    escrita: Uint8Array[] = []
    enfocada = false
    dispuesta = false
    alTeclear: ((datos: string) => void) | null = null
    alRedimensionar: ((tamano: { cols: number; rows: number }) => void) | null = null

    constructor() {
      doble.instancias.push(this)
    }

    loadAddon(): void {}
    open(elemento: HTMLElement): void {
      this.abiertaEn = elemento
    }
    resize(cols: number, rows: number): void {
      this.cols = cols
      this.rows = rows
    }
    write(datos: Uint8Array): void {
      this.escrita.push(datos)
    }
    focus(): void {
      this.enfocada = true
    }
    dispose(): void {
      this.dispuesta = true
    }
    onData(escucha: (datos: string) => void): { dispose: () => void } {
      this.alTeclear = escucha
      return { dispose: () => {} }
    }
    onResize(
      escucha: (tamano: { cols: number; rows: number }) => void,
    ): { dispose: () => void } {
      this.alRedimensionar = escucha
      return { dispose: () => {} }
    }
  },
}))

vi.mock('@xterm/addon-fit', () => ({
  FitAddon: class {
    ajustes = 0

    constructor() {
      doble.ajustes.push(this)
    }

    fit(): void {
      this.ajustes += 1
    }
  },
}))

vi.mock('@xterm/xterm/css/xterm.css', () => ({}))

vi.mock('../../api/terminal', () => ({
  urlDeTerminal: (archivo: string, cols: number, rows: number) =>
    `ws://127.0.0.1:8080/api/v1/model/entities/${archivo}/terminal/stream?cols=${cols}&rows=${rows}`,
  diagnosticarTerminal: vi.fn(),
}))

type Escucha = (evento: { data?: unknown }) => void

class SocketFalso {
  static readonly OPEN = 1
  static instancias: SocketFalso[] = []

  readonly url: string
  binaryType = ''
  readyState = SocketFalso.OPEN
  enviados: unknown[] = []
  cerrados = 0
  private escuchas = new Map<string, Escucha[]>()

  constructor(url: string) {
    this.url = url
    SocketFalso.instancias.push(this)
  }

  addEventListener(tipo: string, escucha: Escucha): void {
    const lista = this.escuchas.get(tipo) ?? []
    lista.push(escucha)
    this.escuchas.set(tipo, lista)
  }

  send(datos: unknown): void {
    this.enviados.push(datos)
  }

  close(): void {
    this.cerrados += 1
    this.readyState = 3
  }

  emitir(tipo: string, data?: unknown): void {
    for (const escucha of this.escuchas.get(tipo) ?? []) {
      escucha({ data })
    }
  }
}

class ObservadorFalso {
  static instancias: ObservadorFalso[] = []
  private readonly alCambiar: () => void

  constructor(alCambiar: () => void) {
    this.alCambiar = alCambiar
    ObservadorFalso.instancias.push(this)
  }

  observe(): void {}
  disconnect(): void {}
  disparar(): void {
    this.alCambiar()
  }
}

/**
 * La salida binaria tal como la entrega el navegador: un
 * `ArrayBuffer` del realm de la página, que es el que el puente
 * reconoce con `instanceof`. En este entorno `TextEncoder` y
 * `ArrayBuffer` viven en realms distintos —Node frente a jsdom— y
 * el buffer de `encode` no pasa ese `instanceof`: se copia a un
 * buffer de este realm, como haría el navegador al entregar el
 * mensaje, o el puente lo descarta en silencio y no se prueba nada.
 */
function salidaBinaria(texto: string): ArrayBuffer {
  const bytes = new TextEncoder().encode(texto)
  const buffer = new ArrayBuffer(bytes.byteLength)
  new Uint8Array(buffer).set(bytes)
  return buffer
}

beforeEach(() => {
  doble.instancias.length = 0
  doble.ajustes.length = 0
  SocketFalso.instancias = []
  ObservadorFalso.instancias = []
  vi.stubGlobal('WebSocket', SocketFalso)
  vi.stubGlobal('ResizeObserver', ObservadorFalso)
  vi.mocked(diagnosticarTerminal).mockReset()
})

afterEach(() => {
  vi.unstubAllGlobals()
})

async function montar(onReautenticar = vi.fn()) {
  const onCerrar = vi.fn()
  const vista = render(
    <ConIdioma>
      <ModalDeTerminal
        archivo="web.container"
        onCerrar={onCerrar}
        onReautenticar={onReautenticar}
      />
    </ConIdioma>,
  )
  const dialogo = await screen.findByRole('dialog')
  await within(dialogo).findByText('Terminal de web.container')
  await within(dialogo).findByText('Abriendo la terminal de web.container…')
  const socket = SocketFalso.instancias[0]!
  const terminal = doble.instancias[0]!
  return { dialogo, socket, terminal, onCerrar, onReautenticar, ...vista }
}

describe('diálogo de terminal', () => {
  it('abre con el tamaño en la query y puentea entrada, salida y redimensionado', async () => {
    const usuario = userEvent.setup()
    const { dialogo, socket, terminal, onCerrar } = await montar()

    expect(socket.url).toContain('/web.container/terminal/stream?cols=100&rows=30')
    expect(terminal.abiertaEn).not.toBeNull()

    act(() => {
      socket.emitir('message', JSON.stringify({ type: 'ready', shell: '/bin/sh' }))
    })
    expect(
      await within(dialogo).findByText(
        'Sesión abierta con /bin/sh. Cerrar el diálogo mata la sesión.',
      ),
    ).toBeInTheDocument()
    expect(terminal.enfocada).toBe(true)

    const salida = salidaBinaria('salida')
    act(() => {
      socket.emitir('message', salida)
    })
    expect(terminal.escrita).toEqual([new Uint8Array(salida)])

    act(() => {
      terminal.alTeclear?.('ls\n')
    })
    expect(socket.enviados).toContainEqual(new TextEncoder().encode('ls\n'))

    act(() => {
      terminal.alRedimensionar?.({ cols: 120, rows: 40 })
    })
    expect(socket.enviados).toContainEqual(
      JSON.stringify({ type: 'resize', cols: 120, rows: 40 }),
    )

    const ajustesAntes = doble.ajustes[0]!.ajustes
    act(() => {
      ObservadorFalso.instancias[0]!.disparar()
    })
    expect(doble.ajustes[0]!.ajustes).toBeGreaterThan(ajustesAntes)

    await usuario.click(within(dialogo).getByRole('button', { name: 'Cerrar' }))
    expect(onCerrar).toHaveBeenCalledTimes(1)
  })

  it('cerrar el diálogo desmonta la vista y cierra el socket', async () => {
    const { socket, terminal, unmount } = await montar()
    act(() => {
      socket.emitir('message', JSON.stringify({ type: 'ready', shell: '/bin/bash' }))
    })
    await screen.findByText('Sesión abierta con /bin/bash. Cerrar el diálogo mata la sesión.')

    unmount()

    expect(socket.cerrados).toBeGreaterThan(0)
    expect(terminal.dispuesta).toBe(true)
  })

  it('sin shell se dice con el motivo diagnosticado, sin fingir sesión', async () => {
    vi.mocked(diagnosticarTerminal).mockRejectedValue(
      new ErrorDeApi(
        422,
        'terminal_no_shell',
        'el contenedor no tiene ninguna shell de la lista (/bin/bash, /bin/sh, /bin/ash): no se inventa una',
      ),
    )
    const { dialogo, socket } = await montar()

    act(() => {
      socket.emitir('close')
    })

    expect(
      await within(dialogo).findByText('La terminal no se pudo abrir'),
    ).toBeInTheDocument()
    expect(
      within(dialogo).getByText(
        'el contenedor no tiene ninguna shell de la lista (/bin/bash, /bin/sh, /bin/ash): no se inventa una',
      ),
    ).toBeInTheDocument()
    expect(diagnosticarTerminal).toHaveBeenCalledWith('web.container')
    expect(SocketFalso.instancias).toHaveLength(1)
  })

  it('sin reautenticación reciente guía al step-up sin abrir sola', async () => {
    vi.mocked(diagnosticarTerminal).mockRejectedValue(
      new ErrorDeApi(403, 'reauth_required', 'hace falta reautenticarse'),
    )
    const usuario = userEvent.setup()
    const onReautenticar = vi.fn()
    const { dialogo, socket } = await montar(onReautenticar)

    act(() => {
      socket.emitir('close')
    })

    const boton = await within(dialogo).findByRole('button', { name: 'Reautenticarse' })
    await usuario.click(boton)
    expect(onReautenticar).toHaveBeenCalledTimes(1)
    expect(SocketFalso.instancias).toHaveLength(1)
  })

  it('el contenedor parado a mitad cierra dicho y no reconecta', async () => {
    const { dialogo, socket } = await montar()
    act(() => {
      socket.emitir('message', JSON.stringify({ type: 'ready', shell: '/bin/sh' }))
    })
    await within(dialogo).findByText(
      'Sesión abierta con /bin/sh. Cerrar el diálogo mata la sesión.',
    )

    act(() => {
      socket.emitir(
        'message',
        JSON.stringify({
          type: 'closed',
          reason: 'container_stopped',
          message: 'el contenedor se paró y la terminal se cerró con él',
        }),
      )
    })

    expect(
      await within(dialogo).findByText(
        'Terminal cerrada: el contenedor se paró y la terminal se cerró con él',
      ),
    ).toBeInTheDocument()
    expect(SocketFalso.instancias).toHaveLength(1)
  })
})

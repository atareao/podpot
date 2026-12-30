import { useEffect, useRef, useState } from 'react'
import { Alert, Button, Space, Spin, Typography } from 'antd'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import '@xterm/xterm/css/xterm.css'
import { diagnosticarTerminal, urlDeTerminal } from '../../api/terminal'
import { esErrorDeReautenticacion } from '../../api/envelope'
import { mensajeDeError } from '../../api/errores'

export interface TerminalDiferidaProps {
  /** Archivo del servicio: la identidad que resuelve el modelo. */
  archivo: string
  /** Guía al step-up cuando falta reautenticación reciente. */
  onReautenticar?: () => void
}

type EstadoDeTerminal =
  | { tipo: 'conectando' }
  | { tipo: 'abierta'; shell: string }
  | { tipo: 'cerrada'; mensaje: string }
  | { tipo: 'rechazada'; mensaje: string; reautenticar: boolean }

/** Cotas del tamaño que el backend acepta, en la query y al redimensionar. */
const COLUMNAS_MIN = 2
const COLUMNAS_MAX = 500
const FILAS_MIN = 1
const FILAS_MAX = 300

function acotar(valor: number, minimo: number, maximo: number): number {
  return Math.min(maximo, Math.max(minimo, Math.floor(valor)))
}

/** El evento de control del servidor, si el texto lo es. */
function controlDeServidor(
  texto: string,
): { tipo: 'ready'; shell: string } | { tipo: 'closed'; mensaje: string } | null {
  let datos: unknown
  try {
    datos = JSON.parse(texto) as unknown
  } catch {
    return null
  }
  if (typeof datos !== 'object' || datos === null) return null
  const evento = datos as Record<string, unknown>
  if (evento.type === 'ready' && typeof evento.shell === 'string') {
    return { tipo: 'ready', shell: evento.shell }
  }
  if (evento.type === 'closed' && typeof evento.message === 'string') {
    return { tipo: 'closed', mensaje: evento.message }
  }
  return null
}

/**
 * La vista de terminal, en carga diferida: xterm.js, su addon de
 * ajuste y su CSS solo entran al abrir el primer diálogo.
 *
 * Al montar ajusta la terminal al contenedor y abre el WebSocket con
 * ese tamaño en la query. Binario es la tty tal cual en ambas
 * direcciones; texto JSON es control —`ready` con la shell, `closed`
 * con el motivo y el redimensionado que se manda al cambiar el
 * tamaño—. Desmontar cierra el socket, y el backend mata la sesión
 * al ver el cierre: no hay terminal minimizada ni reconexión sola.
 *
 * Si el socket se cierra antes del `ready`, el navegador no enseña
 * el cuerpo del rechazo: se pregunta al diagnóstico y se enseña su
 * motivo exacto, guiando a reautenticarse si es eso lo que falta.
 */
export default function TerminalDiferida({ archivo, onReautenticar }: TerminalDiferidaProps) {
  const contenedor = useRef<HTMLDivElement>(null)
  const [estado, setEstado] = useState<EstadoDeTerminal>({ tipo: 'conectando' })
  const reautenticarRef = useRef(onReautenticar)
  useEffect(() => {
    reautenticarRef.current = onReautenticar
  }, [onReautenticar])

  useEffect(() => {
    const elemento = contenedor.current
    if (elemento === null) return

    let desmontado = false
    let listo = false
    let cerradaPorServidor = false

    const terminal = new Terminal({
      cursorBlink: true,
      fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace',
      fontSize: 14,
      scrollback: 1000,
      theme: { background: '#1f1f1f' },
    })
    const ajuste = new FitAddon()
    terminal.loadAddon(ajuste)
    terminal.open(elemento)
    ajuste.fit()
    const cols = acotar(terminal.cols, COLUMNAS_MIN, COLUMNAS_MAX)
    const rows = acotar(terminal.rows, FILAS_MIN, FILAS_MAX)
    if (cols !== terminal.cols || rows !== terminal.rows) {
      terminal.resize(cols, rows)
    }

    const socket = new WebSocket(urlDeTerminal(archivo, cols, rows))
    socket.binaryType = 'arraybuffer'

    const entrada = terminal.onData((datos) => {
      if (socket.readyState === WebSocket.OPEN) {
        socket.send(new TextEncoder().encode(datos))
      }
    })
    const redimensionado = terminal.onResize(({ cols: columnas, rows: filas }) => {
      if (socket.readyState === WebSocket.OPEN) {
        socket.send(
          JSON.stringify({
            type: 'resize',
            cols: acotar(columnas, COLUMNAS_MIN, COLUMNAS_MAX),
            rows: acotar(filas, FILAS_MIN, FILAS_MAX),
          }),
        )
      }
    })

    const observador =
      typeof ResizeObserver === 'undefined'
        ? null
        : new ResizeObserver(() => {
            ajuste.fit()
          })
    observador?.observe(elemento)

    const diagnosticar = async (): Promise<void> => {
      try {
        const diagnostico = await diagnosticarTerminal(archivo)
        if (desmontado) return
        setEstado({
          tipo: 'rechazada',
          mensaje: `La terminal no se pudo abrir. El diagnóstico dice que ahora abriría con ${diagnostico.shell}: cierra el diálogo y vuelve a intentarlo.`,
          reautenticar: false,
        })
      } catch (error) {
        if (desmontado) return
        setEstado({
          tipo: 'rechazada',
          mensaje: mensajeDeError(error),
          reautenticar: esErrorDeReautenticacion(error),
        })
      }
    }

    socket.addEventListener('message', (evento: MessageEvent) => {
      if (desmontado) return
      if (evento.data instanceof ArrayBuffer) {
        terminal.write(new Uint8Array(evento.data))
        return
      }
      if (typeof evento.data !== 'string') return
      const control = controlDeServidor(evento.data)
      if (control === null) return
      if (control.tipo === 'ready') {
        listo = true
        setEstado({ tipo: 'abierta', shell: control.shell })
        terminal.focus()
        return
      }
      cerradaPorServidor = true
      setEstado({ tipo: 'cerrada', mensaje: control.mensaje })
      socket.close()
    })
    socket.addEventListener('close', () => {
      if (desmontado || cerradaPorServidor) return
      if (!listo) {
        void diagnosticar()
        return
      }
      setEstado({ tipo: 'cerrada', mensaje: 'La conexión de terminal se cerró.' })
    })

    return () => {
      desmontado = true
      observador?.disconnect()
      entrada.dispose()
      redimensionado.dispose()
      socket.close()
      terminal.dispose()
    }
  }, [archivo])

  return (
    <div>
      <div style={{ marginBottom: 12 }} role="status" aria-label={`Estado de la terminal de ${archivo}`}>
        {estado.tipo === 'conectando' && (
          <Space size="small">
            <Spin size="small" aria-hidden="true" />
            <Typography.Text>Abriendo la terminal de {archivo}…</Typography.Text>
          </Space>
        )}
        {estado.tipo === 'abierta' && (
          <Typography.Text type="secondary">
            Sesión abierta con {estado.shell}. Cerrar el diálogo mata la sesión.
          </Typography.Text>
        )}
        {estado.tipo === 'cerrada' && (
          <Alert type="warning" showIcon message={`Terminal cerrada: ${estado.mensaje}`} />
        )}
        {estado.tipo === 'rechazada' && (
          <Alert
            type="error"
            showIcon
            message="La terminal no se pudo abrir"
            description={estado.mensaje}
            action={
              estado.reautenticar ? (
                <Button size="small" onClick={() => reautenticarRef.current?.()}>
                  Reautenticarse
                </Button>
              ) : undefined
            }
          />
        )}
      </div>
      <div
        ref={contenedor}
        className="podpot-terminal"
        role="application"
        aria-label={`Terminal de ${archivo}`}
      />
    </div>
  )
}

import { useEffect, useMemo, useState } from 'react'
import { Select, Space } from 'antd'
import type { ActiveState, QuadletUnit, TipoDeQuadlet } from '../../types/api'

export interface FiltrosDeBusqueda {
  kind?: TipoDeQuadlet
  active_state?: ActiveState
}

export interface BarraDeBusquedaProps {
  /** Instantánea de unidades sobre la que se aplican búsqueda y filtros. */
  unidades: QuadletUnit[]
  /** Filtros ya seleccionados en otra parte del panel. */
  filtros?: FiltrosDeBusqueda
  /** Notifica la lista resultante, también al montar. */
  onResultados: (resultados: QuadletUnit[]) => void
}

/** Retardo de la búsqueda: escribir no debe filtrar a cada pulsación. */
const RETARDO_MS = 250

/** Los campos de texto sobre los que busca el cuadro. */
function coinciden(unidad: QuadletUnit, texto: string): boolean {
  if (texto === '') return true
  const campos = [unidad.file_name, unidad.name, unidad.stack, unidad.kind ?? '']
  return campos.some((campo) => campo.toLocaleLowerCase().includes(texto))
}

/** Opciones del `Select` de tipo de quadlet. */
const OPCIONES_TIPO: Array<{ value: TipoDeQuadlet; label: string }> = [
  { value: 'container', label: 'Contenedor (.container)' },
  { value: 'volume', label: 'Volumen (.volume)' },
  { value: 'network', label: 'Red (.network)' },
  { value: 'pod', label: 'Pod (.pod)' },
]

/** Opciones del `Select` de estado de unidad. */
const OPCIONES_ESTADO: Array<{ value: ActiveState; label: string }> = [
  { value: 'active', label: 'Ejecutándose (active)' },
  { value: 'inactive', label: 'Parada (inactive)' },
  { value: 'failed', label: 'Fallida (failed)' },
  { value: 'activating', label: 'Activando (activating)' },
  { value: 'reloading', label: 'Recargando (reloading)' },
  { value: 'deactivating', label: 'Desactivando (deactivating)' },
  { value: 'maintenance', label: 'Mantenimiento (maintenance)' },
]

/**
 * Cuadro de búsqueda con filtros inmediatos: el texto se aplica con debounce,
 * `filtros` se refleja en cuanto cambia y los `Select` de tipo y estado se
 * aplican al instante. El listado resultante se publica hacia el componente
 * que pinta las filas. Los tres controles comparten una misma línea horizontal.
 */
export function BarraDeBusqueda({ unidades, filtros, onResultados }: BarraDeBusquedaProps) {
  const [texto, setTexto] = useState('')
  const [textoAplicado, setTextoAplicado] = useState('')
  const [tipoSeleccionado, setTipoSeleccionado] = useState<TipoDeQuadlet | undefined>(undefined)
  const [estadoSeleccionado, setEstadoSeleccionado] = useState<ActiveState | undefined>(undefined)

  useEffect(() => {
    const temporizador = window.setTimeout(() => setTextoAplicado(texto), RETARDO_MS)
    return () => window.clearTimeout(temporizador)
  }, [texto])

  const kind = tipoSeleccionado ?? filtros?.kind
  const estado = estadoSeleccionado ?? filtros?.active_state
  const resultados = useMemo(() => {
    const busqueda = textoAplicado.trim().toLocaleLowerCase()
    return unidades.filter(
      (unidad) =>
        (kind === undefined || unidad.kind === kind) &&
        (estado === undefined || unidad.active_state === estado) &&
        coinciden(unidad, busqueda),
    )
  }, [unidades, kind, estado, textoAplicado])

  useEffect(() => {
    onResultados(resultados)
  }, [resultados, onResultados])

  return (
    <Space size="middle" wrap align="center">
      <input
        type="text"
        aria-label="Buscar unidades"
        placeholder="Buscar unidades"
        value={texto}
        onChange={(evento) => setTexto(evento.target.value)}
        style={{ width: '100%', maxWidth: 360, padding: '8px 12px', boxSizing: 'border-box' }}
      />
      <Select
        aria-label="Tipo de unidad"
        placeholder="Tipo"
        value={tipoSeleccionado}
        onChange={(valor) => setTipoSeleccionado(valor ?? undefined)}
        options={OPCIONES_TIPO}
        style={{ minWidth: 160 }}
      />
      <Select
        aria-label="Estado de unidad"
        placeholder="Estado"
        value={estadoSeleccionado}
        onChange={(valor) => setEstadoSeleccionado(valor ?? undefined)}
        options={OPCIONES_ESTADO}
        style={{ minWidth: 180 }}
      />
      {resultados.length === 0 && (
        <p style={{ color: 'var(--ant-color-text-secondary, #595959)', margin: '8px 0 0' }}>
          No hay unidades que coincidan con los filtros
        </p>
      )}
    </Space>
  )
}

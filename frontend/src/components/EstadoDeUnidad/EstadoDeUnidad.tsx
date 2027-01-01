import { Badge } from 'antd'
import { useIdioma } from '../../i18n/Idioma'
import type { Clave } from '../../i18n/tipos'
import type { ActiveState } from '../../types/api'

type EstadoDeBadge = 'success' | 'processing' | 'default' | 'error' | 'warning'

interface DescripcionDeEstado {
  status: EstadoDeBadge
  clave: Clave
}

const ESTADOS: Record<ActiveState, DescripcionDeEstado> = {
  active: { status: 'success', clave: 'cards.state.active' },
  activating: { status: 'processing', clave: 'cards.state.activating' },
  reloading: { status: 'processing', clave: 'cards.state.reloading' },
  deactivating: { status: 'processing', clave: 'cards.state.deactivating' },
  inactive: { status: 'default', clave: 'cards.state.inactive' },
  failed: { status: 'error', clave: 'cards.state.failed' },
  maintenance: { status: 'warning', clave: 'cards.state.maintenance' },
}

export interface EstadoDeUnidadProps {
  /** `active_state` de la unidad. */
  estado: string
}

/**
 * El estado de una quadlet como etiqueta de color. Un valor que no conozca el
 * panel se muestra tal cual: mejor un texto sin traducir que un hueco en blanco.
 */
export function EstadoDeUnidad({ estado }: EstadoDeUnidadProps) {
  const { t } = useIdioma()
  const descripcion = ESTADOS[estado as ActiveState]
  return (
    <Badge
      status={descripcion?.status ?? 'default'}
      text={descripcion !== undefined ? t(descripcion.clave) : estado}
    />
  )
}

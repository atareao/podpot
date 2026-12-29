import type { ActiveState, QuadletUnit, TipoDeQuadlet } from '../types/api'
import type {
  InstantaneaDelModelo,
  RecursoDelModelo,
  ServicioDelModelo,
} from '../types/modelo'

/**
 * Traducción de una entidad del modelo a la forma de unidad que los
 * manejadores actuales ya saben operar.
 *
 * No se reconstruye ningún nombre: la unidad sale de
 * `systemd.expected_unit` y el archivo de la identidad del modelo. Los
 * cinco tipos gobernados —`.image` y `.build` incluidos desde la página
 * de creación— conservan su `kind`; cualquier otro llega como `null`.
 */
function tipoCreable(kind: string): TipoDeQuadlet | null {
  return kind === 'container' ||
    kind === 'volume' ||
    kind === 'network' ||
    kind === 'image' ||
    kind === 'build'
    ? kind
    : null
}

export function unidadDeServicio(servicio: ServicioDelModelo): QuadletUnit {
  return {
    name: servicio.systemd.expected_unit,
    file_name: servicio.id,
    kind: 'container',
    active_state: (servicio.systemd.active_state ?? 'inactive') as ActiveState,
    sub_state: servicio.systemd.sub_state ?? '',
    unit_file_state: servicio.systemd.unit_file_state ?? '',
    stack: servicio.card_name,
    protected: servicio.protected,
  }
}

export function unidadDeRecurso(recurso: RecursoDelModelo): QuadletUnit {
  return {
    name: recurso.systemd.expected_unit,
    file_name: recurso.id,
    kind: tipoCreable(recurso.kind),
    active_state: (recurso.systemd.active_state ?? 'inactive') as ActiveState,
    sub_state: recurso.systemd.sub_state ?? '',
    unit_file_state: recurso.systemd.unit_file_state ?? '',
    stack: recurso.name,
    protected: false,
  }
}

/** Servicios y recursos como unidades operables, en orden del modelo. */
export function unidadesDelModelo(modelo: InstantaneaDelModelo): QuadletUnit[] {
  return [
    ...modelo.services.map(unidadDeServicio),
    ...modelo.resources.map(unidadDeRecurso),
  ]
}

import type {
  ExternoDelModelo,
  InstantaneaDelModelo,
  NoGobernadoDelModelo,
  RecursoDelModelo,
  ServicioDelModelo,
  TarjetaDelModelo,
} from '../types/modelo'

/**
 * Filtros del panel del modelo: búsqueda, tipo y estado, combinables.
 *
 * El tipo acota la zona: `container` deja tarjetas y servicios, un tipo
 * de recurso deja solo esos recursos, `external` los externos y
 * `unsupported` los no gobernados. El estado casa con el agregado de
 * la tarjeta, el estado del servicio, el del recurso o el del
 * externo. La búsqueda casa por tarjeta, servicio, recurso, externo y
 * nombre de archivo.
 */
export interface FiltrosDelModelo {
  busqueda: string
  tipo: string | null
  estado: string | null
}

/** Una tarjeta visible con los servicios que pasan los filtros. */
export interface TarjetaVisible {
  tarjeta: TarjetaDelModelo
  servicios: ServicioDelModelo[]
}

/** Lo que queda visible de la instantánea tras filtrar. */
export interface ModeloFiltrado {
  tarjetas: TarjetaVisible[]
  recursos: RecursoDelModelo[]
  externos: ExternoDelModelo[]
  noGobernados: NoGobernadoDelModelo[]
}

const TIPOS_DE_RECURSO = new Set(['volume', 'network', 'image', 'build'])

/**
 * Estados que solo existen como agregado de tarjeta: filtrar por uno
 * enseña la tarjeta entera. `failed` no está: también es estado de
 * servicio, y filtrar por él debe dejar solo los fallidos.
 */
const ESTADOS_DE_TARJETA = new Set(['all_running', 'all_stopped', 'mixed', 'blocked'])

function normalizar(texto: string): string {
  return texto.trim().toLocaleLowerCase()
}

function casa(busqueda: string, campos: (string | undefined)[]): boolean {
  if (busqueda === '') return true
  return campos.some(
    (campo) => campo !== undefined && campo.toLocaleLowerCase().includes(busqueda),
  )
}

function casaServicio(servicio: ServicioDelModelo, busqueda: string): boolean {
  return casa(busqueda, [
    servicio.id,
    servicio.name,
    servicio.card_name,
    servicio.image,
    servicio.systemd.expected_unit,
    servicio.podman.name,
    servicio.podman.expected_name,
  ])
}

function casaRecurso(recurso: RecursoDelModelo, busqueda: string): boolean {
  return casa(busqueda, [
    recurso.id,
    recurso.name,
    recurso.kind,
    recurso.image,
    recurso.systemd.expected_unit,
    recurso.podman.name,
    recurso.podman.expected_name,
    ...recurso.used_by.flatMap((uso) => [uso.service_id, uso.card_name]),
  ])
}

/** Tipos que el filtro ofrece, según lo que la instantánea trae. */
export function tiposDelModelo(modelo: InstantaneaDelModelo): string[] {
  const tipos = new Set<string>()
  if (modelo.services.length > 0) tipos.add('container')
  for (const recurso of modelo.resources) tipos.add(recurso.kind)
  if (modelo.externals.length > 0) tipos.add('external')
  if (modelo.unsupported_files.length > 0) tipos.add('unsupported')
  return [...tipos].sort()
}

/** Estados que el filtro ofrece, según lo que la instantánea trae. */
export function estadosDelModelo(modelo: InstantaneaDelModelo): string[] {
  const estados = new Set<string>()
  for (const tarjeta of modelo.cards) estados.add(tarjeta.state)
  for (const servicio of modelo.services) estados.add(servicio.state)
  for (const recurso of modelo.resources) estados.add(recurso.state)
  for (const externo of modelo.externals) {
    if (externo.state !== undefined) estados.add(externo.state)
  }
  return [...estados].sort()
}

/**
 * Aplica los filtros a la instantánea sin mutarla. El orden es el del
 * modelo: filtrar nunca reordena.
 */
export function filtrarModelo(
  modelo: InstantaneaDelModelo,
  filtros: FiltrosDelModelo,
): ModeloFiltrado {
  const busqueda = normalizar(filtros.busqueda)
  const { tipo, estado } = filtros
  const serviciosPorId = new Map(modelo.services.map((servicio) => [servicio.id, servicio]))
  const recursosPorId = new Map(modelo.resources.map((recurso) => [recurso.id, recurso]))

  const tarjetas: TarjetaVisible[] = []
  if (tipo === null || tipo === 'container') {
    for (const tarjeta of modelo.cards) {
      const todos = tarjeta.service_ids
        .map((id) => serviciosPorId.get(id))
        .filter((servicio): servicio is ServicioDelModelo => servicio !== undefined)
      const tarjetaCasaBusqueda = casa(busqueda, [tarjeta.name, tarjeta.id])
      const tarjetaCasaEstado =
        estado === null ||
        (ESTADOS_DE_TARJETA.has(estado) && tarjeta.state === estado)
      const servicios = todos.filter(
        (servicio) =>
          (tarjetaCasaBusqueda || casaServicio(servicio, busqueda)) &&
          (tarjetaCasaEstado || servicio.state === estado),
      )
      // La tarjeta también aparece si la búsqueda casa con un recurso
      // que referencia: quien busca el volumen quiere ver dónde vive.
      const recursoCasa =
        busqueda !== '' &&
        tarjeta.resource_ids.some((id) => {
          const recurso = recursosPorId.get(id)
          return recurso !== undefined && casaRecurso(recurso, busqueda)
        })
      if (servicios.length > 0 || (recursoCasa && tarjetaCasaEstado)) {
        tarjetas.push({ tarjeta, servicios: servicios.length > 0 ? servicios : todos })
      }
    }
  }

  const tarjetasVisibles = new Set(tarjetas.map(({ tarjeta }) => tarjeta.id))
  const recursos = modelo.resources.filter((recurso) => {
    if (tipo !== null && !TIPOS_DE_RECURSO.has(tipo)) return false
    if (tipo !== null && recurso.kind !== tipo) return false
    if (estado !== null && recurso.state !== estado) return false
    if (casaRecurso(recurso, busqueda)) return true
    // Buscar una tarjeta enseña también los recursos que referencia.
    return recurso.used_by.some((uso) => tarjetasVisibles.has(uso.card_id)) && busqueda !== ''
  })

  const externos = modelo.externals.filter(
    (externo) =>
      (tipo === null || tipo === 'external') &&
      (estado === null || externo.state === estado) &&
      casa(busqueda, [externo.id, externo.name, externo.kind, externo.image]),
  )

  const noGobernados = modelo.unsupported_files.filter(
    (archivo) =>
      (tipo === null || tipo === 'unsupported') &&
      estado === null &&
      casa(busqueda, [archivo.file_name, archivo.path]),
  )

  return { tarjetas, recursos, externos, noGobernados }
}

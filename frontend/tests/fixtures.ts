/**
 * Constructores de DTO para las pruebas. Rellenan los campos que no importan a
 * la prueba con valores válidos del contrato, para que cada test solo escriba lo
 * que está afirmando.
 */

import type { QuadletUnit } from '../src/types/api'
import type {
  CambioPendiente,
  ExternoDelModelo,
  InstantaneaDelModelo,
  RecursoDelModelo,
  ServicioDelModelo,
  TarjetaDelModelo,
  TrabajoDeAccion,
} from '../src/types/modelo'

/** Una unidad de prueba con la tarjeta en la que el modelo la pondría. */
export type UnidadDePrueba = QuadletUnit & { tarjeta: string }

export function unidad(
  campos: Partial<QuadletUnit> & { name: string; tarjeta?: string },
): UnidadDePrueba {
  return {
    // Valor por defecto del contrato: la API publica el nombre de fichero real.
    // Aquí solo se rellena con la forma más común (`<stem>.container`) para que
    // cada prueba escriba únicamente lo que afirma; no es una deducción de
    // producción. Los casos no triviales (volumen, red, imagen, colisión) pasan su
    // propio `file_name`.
    file_name: `${campos.name.replace(/\.service$/, '')}.container`,
    kind: 'container',
    active_state: 'active',
    sub_state: 'running',
    unit_file_state: 'generated',
    // Tarjeta por defecto solo para las pruebas: cada caso que afirme algo
    // sobre la agrupación pasa su propia `tarjeta` explícitamente.
    tarjeta: campos.name.replace(/\.service$/, ''),
    protected: false,
    ...campos,
  }
}

/**
 * Trabajo de acción con la forma que publica el canal
 * `GET /api/v1/jobs/stream` ya desenvuelta. Por defecto, un
 * reinicio en curso de la tarjeta `label:web` con su servicio en
 * curso; cada prueba sobrescribe lo que afirma. La identidad de
 * la tarjeta se deriva del objetivo salvo que se pase otra: el
 * fixture no supone una tarjeta distinta de la que nombra.
 */
export function trabajoDeAccion(
  campos: Partial<TrabajoDeAccion> = {},
): TrabajoDeAccion {
  const targetId = campos.target_id ?? 'label:web'
  return {
    id: 'job-1',
    kind: 'restart',
    actor: 'sin-sesion',
    target_type: 'card',
    target_id: targetId,
    card_ids: [targetId],
    state: 'running',
    elements: [
      { id: 'web.container', unit: 'web.service', status: 'running' },
    ],
    output: [],
    output_truncated: false,
    created_at_ms: 1,
    started_at_ms: 2,
    ...campos,
  }
}


/** Sin cambio pendiente, salvo sobrescritura. */
export function sinPendiente(): CambioPendiente {
  return { status: 'none', affected_cards: [], affected_services: [] }
}

/**
 * La marca de una tarjeta agrega la de sus servicios y la de los
 * recursos que referencia, como hace el modelo real: pendiente gana
 * a desconocido y las afectadas se unen sin repetir.
 */
function pendienteDeTarjeta(marcas: CambioPendiente[]): CambioPendiente {
  const tarjetas = new Set<string>()
  const servicios = new Set<string>()
  let desconocido = false
  for (const marca of marcas) {
    if (marca.status === 'pending') {
      marca.affected_cards.forEach((tarjeta) => tarjetas.add(tarjeta))
      marca.affected_services.forEach((servicio) => servicios.add(servicio))
    } else if (marca.status === 'unknown') {
      desconocido = true
    }
  }
  if (servicios.size > 0) {
    return {
      status: 'pending',
      affected_cards: [...tarjetas].sort(),
      affected_services: [...servicios].sort(),
    }
  }
  if (desconocido) {
    return { status: 'unknown', affected_cards: [], affected_services: [] }
  }
  return sinPendiente()
}

/** Un servicio del modelo con las tres verdades casando, salvo sobrescritura. */
export function servicioDelModelo(
  campos: Partial<ServicioDelModelo> & { id: string },
): ServicioDelModelo {
  const stem = campos.id.replace(/\.container$/, '')
  return {
    name: stem,
    card_id: `own:${campos.id}`,
    card_name: stem,
    protected: false,
    state: 'running',
    blocked: false,
    image: 'nginx',
    file: {
      file_name: campos.id,
      path: `/raiz/${campos.id}`,
      kind: 'container',
      valid: true,
      errors: [],
    },
    systemd: {
      expected_unit: `${stem}.service`,
      loaded: true,
      active_state: 'active',
      sub_state: 'running',
      unit_file_state: 'generated',
      load_state: 'loaded',
      origin_matches: true,
    },
    podman: {
      expected_name: `systemd-${stem}`,
      present: true,
      name: `systemd-${stem}`,
      state: 'running',
      image: 'nginx',
    },
    references: [],
    dependencies: [],
    auto_update_policy: {
      declared: 'none',
      effective: null,
      pending: false,
      warnings: [],
    },
    update_available: false,
    update_reverted: false,
    rollback: {
      status: 'none',
      message: 'no hay imagen anterior anotada de una actualización por podpot',
    },
    observation: { status: 'none' },
    pending_change: sinPendiente(),
    discrepancies: [],
    ...campos,
  }
}

/**
 * El resumen de política de una tarjeta se deriva de sus
 * servicios como hace el backend: mezclada dicha
 * mezclada, activos y pendientes por identidad.
 */
function politicaDeTarjeta(grupo: ServicioDelModelo[]) {
  const declaradas = [...new Set(grupo.map((s) => s.auto_update_policy.declared))]
  return {
    status: declaradas.length > 1 ? 'mixed' : (declaradas[0] ?? 'none'),
    active_services: grupo
      .filter((s) => ['registry', 'local'].includes(s.auto_update_policy.declared))
      .map((s) => s.id),
    pending_services: grupo
      .filter((s) => s.auto_update_policy.pending)
      .map((s) => s.id),
    warnings: [...new Set(grupo.flatMap((s) => s.auto_update_policy.warnings))],
  }
}

/** Un recurso del modelo creado y sin uso, salvo sobrescritura. */
export function recursoDelModelo(
  campos: Partial<RecursoDelModelo> & { id: string },
): RecursoDelModelo {
  const stem = campos.id.replace(/\.[^.]+$/, '')
  const kind = campos.id.split('.').at(-1) ?? 'volume'
  return {
    name: stem,
    kind,
    state: 'created',
    blocked: false,
    shared: false,
    shared_with: [],
    used_by: [],
    file: {
      file_name: campos.id,
      path: `/raiz/${campos.id}`,
      kind,
      valid: true,
      errors: [],
    },
    systemd: {
      expected_unit: `${stem}-${kind}.service`,
      loaded: true,
      active_state: 'active',
      sub_state: 'exited',
      unit_file_state: 'generated',
      load_state: 'loaded',
      origin_matches: true,
    },
    podman: {
      expected_name: `systemd-${stem}`,
      present: true,
      name: `systemd-${stem}`,
      state: 'created',
    },
    references: [],
    pending_change: sinPendiente(),
    discrepancies: [],
    ...campos,
  }
}

/** Una tarjeta del modelo con los servicios dados. */
export function tarjetaDelModelo(
  campos: Partial<TarjetaDelModelo> & { id: string; name: string },
): TarjetaDelModelo {
  return {
    own_card: campos.id.startsWith('own:'),
    protected: false,
    state: 'all_running',
    service_ids: [],
    resource_ids: [],
    shared_resource_ids: [],
    auto_update_policy: {
      status: 'none',
      active_services: [],
      pending_services: [],
      warnings: [],
    },
    update_available_services: [],
    reverted_services: [],
    observed_services: [],
    pending_change: sinPendiente(),
    discrepancies: [],
    ...campos,
  }
}

/** Un externo sin Quadlet. */
export function externoDelModelo(
  campos: Partial<ExternoDelModelo> & { id: string; name: string },
): ExternoDelModelo {
  return {
    kind: 'container',
    state: 'running',
    used_by: [],
    discrepancies: [
      {
        code: 'external_without_quadlet',
        message: 'objeto de Podman sin archivo Quadlet en la raíz descubierta',
        subject: campos.name,
      },
    ],
    ...campos,
  }
}

/**
 * Instantánea del modelo desde piezas: las tarjetas se derivan de los
 * servicios si no se pasan, agrupando por `card_id` como hace el
 * backend, para que cada prueba escriba solo lo que afirma.
 */
export function modeloDelPanel(
  campos: Partial<InstantaneaDelModelo> = {},
): InstantaneaDelModelo {
  const services = campos.services ?? []
  const resources = campos.resources ?? []
  let cards = campos.cards
  if (cards === undefined) {
    const porId = new Map<string, ServicioDelModelo[]>()
    for (const servicio of services) {
      const grupo = porId.get(servicio.card_id) ?? []
      grupo.push(servicio)
      porId.set(servicio.card_id, grupo)
    }
    cards = [...porId.entries()].map(([id, grupo]) => {
      const resourceIds = [
        ...new Set(
          grupo.flatMap((servicio) =>
            servicio.references
              .map((referencia) => referencia.target_id)
              .filter((destino): destino is string => destino !== undefined),
          ),
        ),
      ]
      return tarjetaDelModelo({
        id,
        name: grupo[0]!.card_name,
        protected: grupo.some((servicio) => servicio.protected),
        state: grupo.some((servicio) => servicio.state === 'failed')
          ? 'failed'
          : grupo.every((servicio) => servicio.state === 'running')
            ? 'all_running'
            : grupo.every((servicio) => servicio.state === 'stopped')
              ? 'all_stopped'
              : 'mixed',
        service_ids: grupo.map((servicio) => servicio.id),
        resource_ids: resourceIds,
        shared_resource_ids: resources
          .filter((recurso) => recurso.shared && resourceIds.includes(recurso.id))
          .map((recurso) => recurso.id),
        auto_update_policy: politicaDeTarjeta(grupo),
        update_available_services: grupo
          .filter((servicio) => servicio.update_available)
          .map((servicio) => servicio.id),
        reverted_services: grupo
          .filter((servicio) => servicio.update_reverted)
          .map((servicio) => servicio.id),
        observed_services: grupo
          .filter((servicio) => servicio.observation.status === 'watching')
          .map((servicio) => servicio.id),
        pending_change: pendienteDeTarjeta([
          ...grupo.map((servicio) => servicio.pending_change),
          ...resources
            .filter((recurso) => resourceIds.includes(recurso.id))
            .map((recurso) => recurso.pending_change),
        ]),
        discrepancies: grupo.flatMap((servicio) => servicio.discrepancies),
      })
    })
  }
  return {
    generated_at: 0,
    root: '/raiz',
    layers: {
      files: { status: 'ok' },
      systemd: { status: 'ok' },
      podman: { status: 'ok' },
    },
    cards,
    services,
    resources,
    externals: [],
    unsupported_files: [],
    discrepancies: [],
    self_identity: {
      status: 'none',
      source: 'none',
      detected: [],
      protected: services
        .filter((servicio) => servicio.protected)
        .map((servicio) => ({ unit: servicio.systemd.expected_unit, quadlet: servicio.id })),
      message: 'la unidad propia no está identificada en el fixture',
    },
    ...campos,
  }
}

/**
 * Instantánea equivalente a una lista de unidades de prueba:
 * contenedores como servicios en su tarjeta y el resto de tipos
 * gobernados como recursos. Solo para adaptar pruebas de pantalla que
 * afirman comportamiento conservado —edición, borrado, reautenticación—.
 */
export function modeloDesdeUnidades(unidades: UnidadDePrueba[]): InstantaneaDelModelo {
  const services: ServicioDelModelo[] = []
  const resources: RecursoDelModelo[] = []
  for (const unidad of unidades) {
    const enMarcha = unidad.active_state === 'active'
    const fallida = unidad.active_state === 'failed'
    if (unidad.kind !== null && unidad.kind !== 'container') {
      resources.push(
        recursoDelModelo({
          id: unidad.file_name,
          state: enMarcha ? 'created' : 'not_created',
          systemd: {
            expected_unit: unidad.name,
            loaded: true,
            active_state: unidad.active_state,
            sub_state: unidad.sub_state,
            unit_file_state: unidad.unit_file_state,
            load_state: 'loaded',
            origin_matches: true,
          },
        }),
      )
    } else {
      services.push(
        servicioDelModelo({
          id: unidad.file_name,
          card_id: `label:${unidad.tarjeta}`,
          card_name: unidad.tarjeta,
          protected: unidad.protected,
          state: fallida ? 'failed' : enMarcha ? 'running' : 'stopped',
          systemd: {
            expected_unit: unidad.name,
            loaded: true,
            active_state: unidad.active_state,
            sub_state: unidad.sub_state,
            unit_file_state: unidad.unit_file_state,
            load_state: 'loaded',
            origin_matches: true,
          },
          podman: {
            expected_name: `systemd-${unidad.file_name.replace(/\.container$/, '')}`,
            present: enMarcha,
            name: enMarcha
              ? `systemd-${unidad.file_name.replace(/\.container$/, '')}`
              : undefined,
            state: enMarcha ? 'running' : undefined,
            image: 'nginx',
          },
        }),
      )
    }
  }
  return modeloDelPanel({ services, resources })
}

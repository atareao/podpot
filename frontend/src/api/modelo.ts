import { peticion } from './client'
import type { AccionDeUnidad } from '../types/api'
import type {
  InstantaneaDelModelo,
  PlanDeBuild,
  PlanDeDown,
  PlanDeUpdate,
  RespuestaDeAccion,
  TrabajoDeAccion,
} from '../types/modelo'

/** `GET /api/v1/model`: la instantánea completa, reconstruida ahora. */
export function obtenerModelo(signal?: AbortSignal): Promise<InstantaneaDelModelo> {
  return peticion<InstantaneaDelModelo>('/model', { signal })
}

/**
 * `POST /api/v1/model/cards/{id}/{action}`: la tarjeta, solo sus
 * `.container`, como trabajo. Contesta `202` con el trabajo o el
 * bloqueo del preflight por servicio, sin trabajo.
 */
export function accionDeTarjeta(
  id: string,
  accion: AccionDeUnidad,
): Promise<RespuestaDeAccion> {
  return peticion<RespuestaDeAccion>(
    `/model/cards/${encodeURIComponent(id)}/${accion}`,
    { method: 'POST' },
  )
}

/**
 * `POST /api/v1/model/entities/{file}/{action}`: un servicio o un
 * recurso desde su ficha, por nombre de archivo, como trabajo.
 */
export function accionDeEntidad(
  archivo: string,
  accion: AccionDeUnidad,
): Promise<RespuestaDeAccion> {
  return peticion<RespuestaDeAccion>(
    `/model/entities/${encodeURIComponent(archivo)}/${accion}`,
    { method: 'POST' },
  )
}

/** `GET /api/v1/jobs/{id}`: el trabajo entero de la ventana. */
export function obtenerTrabajo(id: string): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(`/jobs/${encodeURIComponent(id)}`)
}

/**
 * `POST /api/v1/jobs/{id}/cancel`: cancela lo encolado; lo
 * empezado termina y contesta `409`.
 */
export function cancelarTrabajo(id: string): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(`/jobs/${encodeURIComponent(id)}/cancel`, {
    method: 'POST',
  })
}

/**
 * `POST /api/v1/model/cards/{id}/down/plan`: el plan exacto de
 * Down sin tocar nada. Pide reautenticación reciente siempre.
 */
export function planDownTarjeta(id: string): Promise<PlanDeDown> {
  return peticion<PlanDeDown>(
    `/model/cards/${encodeURIComponent(id)}/down/plan`,
    { method: 'POST', cuerpo: {} },
  )
}

/**
 * `POST /api/v1/model/cards/{id}/down`: ejecuta las listas
 * confirmadas del plan como trabajo; si la membresía cambió
 * desde el plan, el servidor bloquea sin ejecutar.
 */
export function ejecutarDownTarjeta(
  id: string,
  plan: PlanDeDown,
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(
    `/model/cards/${encodeURIComponent(id)}/down`,
    {
      method: 'POST',
      cuerpo: {
        services: plan.services.map((servicio) => servicio.service_id),
        networks_to_remove: plan.networks_to_remove.map((red) => red.id),
        networks_preserved: plan.networks_preserved.map(
          (red) => red.id ?? red.name,
        ),
        preserved: plan.preserved.map((conservado) => conservado.id),
      },
    },
  )
}

/** Desde dónde se pide Build: la tarjeta o la ficha del `.build`. */
export type DestinoDeBuild = 'tarjeta' | 'entidad'

function rutaDeBuild(destino: DestinoDeBuild, id: string): string {
  return destino === 'tarjeta'
    ? `/model/cards/${encodeURIComponent(id)}/build`
    : `/model/entities/${encodeURIComponent(id)}/build`
}

/**
 * `POST /api/v1/model/cards/{id}/build/plan` o
 * `POST /api/v1/model/entities/{file}/build/plan`: el plan
 * ligero de Build sin tocar nada, con aviso de compartido.
 */
export function planBuild(
  destino: DestinoDeBuild,
  id: string,
): Promise<PlanDeBuild> {
  return peticion<PlanDeBuild>(`${rutaDeBuild(destino, id)}/plan`, {
    method: 'POST',
    cuerpo: {},
  })
}

/**
 * Ejecuta la lista confirmada del plan de Build como trabajo;
 * si la membresía cambió desde el plan, el servidor bloquea
 * sin construir. Ningún contenedor se reinicia por construir.
 */
export function ejecutarBuild(
  destino: DestinoDeBuild,
  id: string,
  plan: PlanDeBuild,
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(rutaDeBuild(destino, id), {
    method: 'POST',
    cuerpo: { builds: plan.builds.map((build) => build.id) },
  })
}

/** Desde dónde se pide Update: la tarjeta o la ficha del `.image`. */
export type DestinoDeUpdate = 'tarjeta' | 'entidad'

function rutaDeUpdate(destino: DestinoDeUpdate, id: string): string {
  return destino === 'tarjeta'
    ? `/model/cards/${encodeURIComponent(id)}/update`
    : `/model/entities/${encodeURIComponent(id)}/update`
}

/**
 * `POST /api/v1/model/cards/{id}/update/plan` o
 * `POST /api/v1/model/entities/{file}/update/plan`: el plan de
 * Update sin tocar nada, con vías, fuentes deduplicadas,
 * compartidos y bloqueos por servicio. La propia en marcha
 * pide reautenticación reciente ya en el plan.
 */
export function planUpdate(
  destino: DestinoDeUpdate,
  id: string,
): Promise<PlanDeUpdate> {
  return peticion<PlanDeUpdate>(`${rutaDeUpdate(destino, id)}/plan`, {
    method: 'POST',
    cuerpo: {},
  })
}

/**
 * Ejecuta las listas confirmadas del plan de Update como
 * trabajo; si la membresía cambió desde el plan, el servidor
 * bloquea sin descargar. Solo se reinicia lo que corría y
 * cambió de digest; lo parado se queda parado.
 */
export function ejecutarUpdate(
  destino: DestinoDeUpdate,
  id: string,
  plan: PlanDeUpdate,
): Promise<TrabajoDeAccion> {
  return peticion<TrabajoDeAccion>(rutaDeUpdate(destino, id), {
    method: 'POST',
    cuerpo: {
      services: plan.services.map((servicio) => servicio.service_id),
      sources: plan.sources.map((fuente) => fuente.id),
      acknowledged_rollback_services: (plan.rollback_acknowledgements ?? []).map(
        (confirmacion) => confirmacion.service_id,
      ),
    },
  })
}

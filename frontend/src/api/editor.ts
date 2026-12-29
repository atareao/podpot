import { peticion } from './client'
import type {
  ContenidoAbierto,
  CopiaPrevia,
  EstadoGenerador,
  GuardadoDeContenido,
  GuardadoReferenciado,
  Huella,
  IdentidadReferencia,
  PlanDeEtiqueta,
  ReferenciadoAbierto,
  ResultadoEtiqueta,
} from '../types/editor'

/**
 * Cliente de la API de contenido del editor.
 *
 * Abrir un Quadlet no pide reautenticación reciente; guardar, crear
 * y restaurar sí, y abrir un referenciado también, porque puede
 * enseñar un secreto. El `403 reauth_required` llega como
 * `ErrorDeApi` con su código. Los desenlaces con detalle
 * —conflicto, rechazo del
 * generador, sin generador, recarga fallida— traen `details`.
 */

function rutaDeContenido(nombre: string): string {
  return `/editor/quadlets/${encodeURIComponent(nombre)}/content`
}

/** `GET …/content`: texto entero, huella, copias y estado del generador. */
export function abrirContenido(
  nombre: string,
  signal?: AbortSignal,
): Promise<ContenidoAbierto> {
  return peticion<ContenidoAbierto>(rutaDeContenido(nombre), { signal })
}

/** `PUT …/content`: guarda con la huella base con la que se abrió. */
export function guardarContenido(
  nombre: string,
  contenido: string,
  huellaBase: Huella,
): Promise<GuardadoDeContenido> {
  return peticion<GuardadoDeContenido>(rutaDeContenido(nombre), {
    method: 'PUT',
    cuerpo: { content: contenido, base_fingerprint: huellaBase },
  })
}

/** `POST …/content`: crea un archivo nuevo sin pisar y sin arrancar. */
export function crearContenido(
  nombre: string,
  contenido: string,
): Promise<GuardadoDeContenido> {
  return peticion<GuardadoDeContenido>(rutaDeContenido(nombre), {
    method: 'POST',
    cuerpo: { content: contenido },
  })
}

/** `GET /editor/generator`: si hay generador alcanzable y cuál falta. */
export function estadoDelGenerador(signal?: AbortSignal): Promise<EstadoGenerador> {
  return peticion<EstadoGenerador>('/editor/generator', { signal })
}

/** `GET …/backups`: las copias previas, la más nueva primero. */
export function listarCopias(nombre: string, signal?: AbortSignal): Promise<CopiaPrevia[]> {
  return peticion<CopiaPrevia[]>(
    `/editor/quadlets/${encodeURIComponent(nombre)}/backups`,
    { signal },
  )
}

/** `POST …/restore`: restaura una copia por el mismo pipeline. */
export function restaurarCopia(
  nombre: string,
  copiaId: string,
  huellaBase: Huella,
): Promise<GuardadoDeContenido> {
  return peticion<GuardadoDeContenido>(
    `/editor/quadlets/${encodeURIComponent(nombre)}/restore`,
    {
      method: 'POST',
      cuerpo: { backup_id: copiaId, base_fingerprint: huellaBase },
    },
  )
}

/** La consulta con la identidad declarada de un referenciado. */
function consultaDeReferencia(identidad: IdentidadReferencia): string {
  const consulta = new URLSearchParams({ key: identidad.key, value: identidad.value })
  return consulta.toString()
}

function rutaDeReferencia(identidad: IdentidadReferencia, cola: string): string {
  return `/editor/references/${encodeURIComponent(identidad.entity_id)}/${cola}`
}

/**
 * `GET …/references/{entity}/content`: abre un referenciado
 * declarado. Pide reautenticación reciente: puede enseñar un secreto.
 */
export function abrirReferenciado(
  identidad: IdentidadReferencia,
  signal?: AbortSignal,
): Promise<ReferenciadoAbierto> {
  return peticion<ReferenciadoAbierto>(
    `${rutaDeReferencia(identidad, 'content')}?${consultaDeReferencia(identidad)}`,
    { signal },
  )
}

/** `PUT …/references/{entity}/content`: guarda sin generador ni recarga. */
export function guardarReferenciado(
  identidad: IdentidadReferencia,
  contenido: string,
  huellaBase: Huella,
): Promise<GuardadoReferenciado> {
  return peticion<GuardadoReferenciado>(rutaDeReferencia(identidad, 'content'), {
    method: 'PUT',
    cuerpo: {
      key: identidad.key,
      value: identidad.value,
      content: contenido,
      base_fingerprint: huellaBase,
    },
  })
}

/** `GET …/references/{entity}/backups`: copias del referenciado. */
export function listarCopiasReferenciado(
  identidad: IdentidadReferencia,
  signal?: AbortSignal,
): Promise<CopiaPrevia[]> {
  return peticion<CopiaPrevia[]>(
    `${rutaDeReferencia(identidad, 'backups')}?${consultaDeReferencia(identidad)}`,
    { signal },
  )
}

/** `POST …/references/{entity}/restore`: restaura por el mismo camino. */
export function restaurarCopiaReferenciado(
  identidad: IdentidadReferencia,
  copiaId: string,
  huellaBase: Huella,
): Promise<GuardadoReferenciado> {
  return peticion<GuardadoReferenciado>(rutaDeReferencia(identidad, 'restore'), {
    method: 'POST',
    cuerpo: {
      key: identidad.key,
      value: identidad.value,
      backup_id: copiaId,
      base_fingerprint: huellaBase,
    },
  })
}

/**
 * `POST …/services/{file}/move/plan`: el plan exacto de mover un
 * servicio a una tarjeta o a tarjeta propia (`null`), sin escribir.
 * Pide reautenticación reciente como cualquier edición.
 */
export function planMoverServicio(
  nombre: string,
  destino: string | null,
): Promise<PlanDeEtiqueta> {
  return peticion<PlanDeEtiqueta>(
    `/editor/services/${encodeURIComponent(nombre)}/move/plan`,
    { method: 'POST', cuerpo: { destination_card: destino } },
  )
}

/**
 * `POST …/services/{file}/move`: ejecuta el plan enseñado con sus
 * huellas y si la unión al destino ya se enseñó. No reinicia nada.
 */
export function moverServicio(
  nombre: string,
  destino: string | null,
  plan: PlanDeEtiqueta,
): Promise<ResultadoEtiqueta> {
  return peticion<ResultadoEtiqueta>(
    `/editor/services/${encodeURIComponent(nombre)}/move`,
    {
      method: 'POST',
      cuerpo: {
        destination_card: destino,
        destination_existed: plan.destination_exists,
        files: plan.files,
      },
    },
  )
}

/**
 * `POST …/cards/{id}/rename/plan`: el plan exacto de renombrar una
 * tarjeta entera, con la lista de archivos y la unión si el nombre
 * destino ya existe. Sin escribir nada.
 */
export function planRenombrarTarjeta(
  tarjetaId: string,
  destino: string,
): Promise<PlanDeEtiqueta> {
  return peticion<PlanDeEtiqueta>(
    `/editor/cards/${encodeURIComponent(tarjetaId)}/rename/plan`,
    { method: 'POST', cuerpo: { destination_card: destino } },
  )
}

/**
 * `POST …/cards/{id}/rename`: ejecuta el plan enseñado con sus
 * huellas, una sola recarga y sin reiniciar contenedores.
 */
export function renombrarTarjeta(
  tarjetaId: string,
  destino: string,
  plan: PlanDeEtiqueta,
): Promise<ResultadoEtiqueta> {
  return peticion<ResultadoEtiqueta>(
    `/editor/cards/${encodeURIComponent(tarjetaId)}/rename`,
    {
      method: 'POST',
      cuerpo: {
        destination_card: destino,
        destination_existed: plan.destination_exists,
        files: plan.files,
      },
    },
  )
}

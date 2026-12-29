import { peticion } from './client'
import type {
  ContenidoAbierto,
  CopiaPrevia,
  EstadoGenerador,
  GuardadoDeContenido,
  Huella,
} from '../types/editor'

/**
 * Cliente de la API de contenido del editor.
 *
 * Abrir no pide reautenticación reciente; guardar, crear y restaurar
 * sí, y el `403 reauth_required` llega como `ErrorDeApi` con su
 * código. Los desenlaces con detalle —conflicto, rechazo del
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

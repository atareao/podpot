/**
 * Sesión del panel.
 *
 * El modo lo decide el backend: `GET /api/v1/health` publica `auth_mode`.
 *
 * - **`disabled`** (desarrollo, sin proveedor de identidad): no hay capa de
 *   sesión. Las rutas `/api/v1/auth/*` **no existen** —contestan `404`—, así que
 *   el panel no debe llamarlas. Estas funciones no se invocan en ese modo.
 * - **`oidc`**: `GET /api/v1/auth/session` devuelve la identidad con su
 *   ventana de autenticación reciente, `401` si no hay sesión o `403` si la
 *   identidad no está en la lista permitida.
 *
 * El login y el callback son **navegaciones** (`302`), no peticiones de datos:
 * se enlazan, no se hacen con `fetch`. La salida sí es una petición: `POST`.
 */

import { peticion } from './client'
import type { Health, Sesion } from '../types/api'

/** `GET /api/v1/health` — estado y modo de autenticación. */
export function obtenerSalud(): Promise<Health> {
  return peticion<Health>('/health')
}

/** `GET /api/v1/auth/session` — solo tiene sentido en modo `oidc`. */
export function obtenerSesion(): Promise<Sesion> {
  return peticion<Sesion>('/auth/session')
}

/** `POST /api/v1/auth/logout` — la salida; la siguiente lectura dará `401`. */
export function cerrarLaSesion(): Promise<null> {
  return peticion<null>('/auth/logout', { method: 'POST' })
}

/**
 * URL del login de reautenticación delicada con retorno local.
 *
 * El retorno lo valida el servidor —una sola barra inicial, sin barra
 * invertida ni controles— y un retorno externo o inválido cae a la raíz:
 * aquí solo se construye la consulta.
 */
export function urlDeReautenticacion(retorno: string): string {
  return `/api/v1/auth/login?reauth=1&return_to=${encodeURIComponent(retorno)}`
}

/**
 * Salta a reautenticarse: es una navegación, no una petición de datos.
 * Al volver, la acción delicada **no** se reejecuta sola: se confirma de
 * nuevo con la ventana reciente ya abierta.
 */
export function irAReautenticar(retorno: string): void {
  window.location.href = urlDeReautenticacion(retorno)
}

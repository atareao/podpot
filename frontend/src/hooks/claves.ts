/**
 * Claves de caché de React Query. Viven en un solo sitio para que invalidar sea
 * una operación deliberada y no una cadena escrita a mano en cada mutación.
 */
export const claves = {
  /** `GET /model` — la instantánea del modelo de tres verdades. */
  modelo: ['modelo'] as const,
  /** Definición de una quadlet concreta, por nombre de fichero. */
  quadlet: (fileName: string) => ['quadlet', fileName] as const,
  /** Copias previas de un archivo, por nombre de fichero. */
  copias: (archivo: string) => ['copias', archivo] as const,
  /** `GET /health` — estado y modo de autenticación (`auth_mode`). */
  salud: ['salud'] as const,
  /** `GET /auth/session` — la identidad de la sesión actual. */
  sesion: ['sesion'] as const,
  /** `GET /actions` — las últimas acciones con su fuente. */
  acciones: ['acciones'] as const,
  /** `GET /deployment` — generador, identidad propia y SELinux. */
  despliegue: ['despliegue'] as const,
  /** `GET /settings` — Ajustes con su origen. */
  ajustes: ['ajustes'] as const,
}

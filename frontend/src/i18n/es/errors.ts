import type { Texto } from '../tipos'

/** Errores de usuario por código; el mensaje del servidor es respaldo. */
export const errors = {
  'errors.protocol': 'La respuesta del servidor no era la esperada.',
  'errors.network': 'No se pudo contactar con el servidor.',
  'errors.unexpected': 'Ha ocurrido un error inesperado.',
  'errors.code.bad_request': 'La petición no era válida.',
  'errors.code.unauthorized': 'No hay sesión válida.',
  'errors.code.forbidden': 'Esta identidad no está en la lista permitida.',
  'errors.code.reauth_required': 'Hace falta reautenticarse para esta acción delicada.',
  'errors.code.not_found': 'No se encontró lo pedido.',
  'errors.code.unit_not_found': 'La unidad no existe en el modelo descubierto.',
  'errors.code.protected_unit': 'La unidad propia de podpot está protegida.',
  'errors.code.settings_invalid': 'Ajustes inválidos: no se guardó nada.',
  'errors.code.settings_conflict':
    'El archivo de ajustes cambió en disco desde que se leyó: recarga antes de guardar.',
  'errors.code.settings_read_only': 'Ajustes está en solo lectura: falta el montaje de HOME.',
  'errors.code.internal': 'Error interno del servidor.',
  'errors.code.systemd_unavailable': 'El gestor de systemd del usuario no está disponible.',
  'errors.code.generator_unavailable': 'Sin generador alcanzable no se guarda ningún Quadlet.',
  'errors.code.csrf_rejected': 'La petición fue rechazada por la guarda CSRF.',
  'errors.code.origin_not_allowed': 'La petición fue rechazada por su origen.',
  'errors.code.host_not_allowed': 'El host no está en la lista permitida.',
  'errors.code.payload_too_large': 'El cuerpo de la petición se pasa del límite.',
} satisfies Record<string, Texto>

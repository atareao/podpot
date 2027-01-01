import type { Diccionario } from '../tipos'
import type { errors as errorsEs } from '../es/errors'

/** User errors by code; the server message is the fallback. */
export const errors: Diccionario<typeof errorsEs> = {
  'errors.protocol': 'The server response was not the expected one.',
  'errors.network': 'The server could not be reached.',
  'errors.unexpected': 'An unexpected error occurred.',
  'errors.code.bad_request': 'The request was not valid.',
  'errors.code.unauthorized': 'There is no valid session.',
  'errors.code.forbidden': 'This identity is not on the allowlist.',
  'errors.code.reauth_required': 'Re-authentication is required for this sensitive action.',
  'errors.code.not_found': 'What was requested was not found.',
  'errors.code.unit_not_found': 'The unit does not exist in the discovered model.',
  'errors.code.protected_unit': 'The podpot unit itself is protected.',
  'errors.code.settings_invalid': 'Invalid settings: nothing was saved.',
  'errors.code.settings_conflict':
    'The settings file changed on disk since it was read: reload before saving.',
  'errors.code.settings_read_only': 'Settings are read-only: the HOME mount is missing.',
  'errors.code.internal': 'Internal server error.',
  'errors.code.systemd_unavailable': 'The user systemd manager is not available.',
  'errors.code.generator_unavailable': 'Without a reachable generator no Quadlet is saved.',
  'errors.code.csrf_rejected': 'The request was rejected by the CSRF guard.',
  'errors.code.origin_not_allowed': 'The request was rejected because of its origin.',
  'errors.code.host_not_allowed': 'The host is not on the allowlist.',
  'errors.code.payload_too_large': 'The request body exceeds the limit.',
}

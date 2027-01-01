# alertas Specification

## ADDED Requirements

### Requirement: Webhook de disponible una vez por digest
Con el aviso activado en Ajustes y URL efectiva, una comprobación manual o periódica anotada SHALL avisar por webhook una vez por digest nuevo de cada servicio disponible, con claves exactas de evento, tarjeta, servicio, unidad, imagen declarada, digest y hora, sin logs, contenido, secretos ni URL, con plazo y un reintento. La en seco NO SHALL avisar y sin activar NO SHALL salir ninguna llamada.

#### Scenario: Mismo digest otra vez
- **WHEN** la siguiente comprobación encuentra el mismo digest ya avisado
- **THEN** NO SHALL enviarse otro aviso por ese servicio

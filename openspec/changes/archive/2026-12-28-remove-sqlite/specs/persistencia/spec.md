## REMOVED Requirements

### Requirement: Pool de SQLite

**Reason**: SQLite se retira entera por decisión de migración; el estado se deriva de archivos, systemd y Podman.
**Migration**: Retirar `DATABASE_URL` y el volumen de estado del despliegue; los datos viejos pueden archivarse o borrarse a mano, podpot no los toca.

### Requirement: Migraciones embebidas

**Reason**: Sin base de datos no hay esquema ni migraciones.
**Migration**: Ninguna; las migraciones y la tabla de control desaparecen con la base.

### Requirement: Registro de creaciones de quadlets

**Reason**: El registro pasa a eventos estructurados de tracing en el journal de la unidad.
**Migration**: Los registros viejos no se migran; solo eran historial de creaciones.

### Requirement: Registro de ediciones y borrados

**Reason**: El registro pasa a eventos estructurados de tracing en el journal de la unidad.
**Migration**: Los registros viejos no se migran; solo eran historial de operaciones.

### Requirement: Fallo de persistencia tipado y unificado

**Reason**: Sin escritura en base desaparece la clase de error posterior al hecho.
**Migration**: Ninguna; crear, editar y borrar ya no pueden fallar por registro.
